use anyhow::Result;
use chrono::Local;
use reqwest;
use std::fs;
use std::fs::File;
use std::io::prelude::*;
use std::path::{Path, PathBuf};

use crate::assemble_config::load_config;

const TEMPLATE_URL: &str = "https://raw.githubusercontent.com/ImmutableLinux/ilsm-containerfiles/refs/heads/main/base.ilsm";

struct AssembleFolder {
    folder: PathBuf,
    rootfs_exists: bool,
    pre_scripts_exists: bool,
    post_scripts_exists: bool,
}

fn prepare_folder() -> Result<AssembleFolder> {
    let date = Local::now().format("%Y%m%d%H%S");
    let temp_foler_path = PathBuf::from(format!("/tmp/ilsm_assemble-{}", date));
    fs::create_dir_all(&temp_foler_path)?;

    let mut assemblefolder = AssembleFolder {
        folder: temp_foler_path,
        rootfs_exists: false,
        pre_scripts_exists: false,
        post_scripts_exists: false,
    };

    //Check if the rootfs folder exists
    if Path::new("rootfs").exists() {
        assemblefolder.rootfs_exists = true;
        dircpy::copy_dir("rootfs", &assemblefolder.folder)?;
    }

    let shared_folder_path = assemblefolder.folder.join("shared");
    fs::create_dir_all(&shared_folder_path)?;

    //Check if the pre-scripts folder exists
    if Path::new("pre-scripts").exists() {
        assemblefolder.pre_scripts_exists = true;
        dircpy::copy_dir("pre-scripts", &shared_folder_path)?;
    }

    //Check if the post-scripts folder exists
    if Path::new("post-scripts").exists() {
        assemblefolder.post_scripts_exists = true;
        dircpy::copy_dir("post-scripts", &shared_folder_path)?;
    }

    //Write scripts to shared
    let mut bootc_rootfs_sh = File::create(&shared_folder_path.join("bootc-rootfs.sh"))?;
    bootc_rootfs_sh.write_all(crate::BOOTC_ROOTFS.as_bytes())?;

    let mut initramfs = File::create(&shared_folder_path.join("initramfs.sh"))?;
    initramfs.write_all(crate::INITRAMFS.as_bytes())?;

    let mut bootupd_generator = File::create(&shared_folder_path.join("bootupd-generator.sh"))?;
    bootupd_generator.write_all(crate::BOOTUPD_GENERATOR.as_bytes())?;
    Ok(assemblefolder)
}

async fn download_container_template(base: String) -> Result<String> {
    let url = TEMPLATE_URL.replace("base", &base);
    let req = reqwest::get(url).await?;
    let output = req.text().await?;
    Ok(output)
}

fn modify_container_template(
    config_foler: &AssembleFolder,
    packages: Vec<String>,
    containerfile: String,
) -> Result<()> {
    //1. Replace packages with actual packages
    let packages_line = packages.join(" ");
    let containerfile = containerfile.replace("[PACKAGES]", &packages_line);

    //1. Replace #ROOTFS-HERE with actual rootfs
    if config_foler.rootfs_exists {
        let docker_cmd = "COPY ./rootfs/ /";
        let containerfile = containerfile.replace("#ROOTFS-HERE", docker_cmd);
    }

    //2. Replace #PRE-SCRIPTS-HERE, and #POST-SCRIPTS-HERE, with actual pre-scripts and post-scripts if exists
    if config_foler.pre_scripts_exists {
        let docker_cmd = r#"RUN --mount=type=bind,from=ctx,source=/,target=/ctx \
        for f in /ctx/shared/pre-scripts/*.sh; do [ -e "$f" ] && sh "$f"; done"#;

        let containerfile = containerfile.replace("#PRE-SCRIPTS-HERE", docker_cmd);
    }

    if config_foler.post_scripts_exists {
        let docker_cmd = r#"RUN --mount=type=bind,from=ctx,source=/,target=/ctx \
        for f in /ctx/shared/post-scripts/*.sh; do [ -e "$f" ] && sh "$f"; done"#;

        let containerfile = containerfile.replace("#POST-SCRIPTS-HERE", docker_cmd);
    }

    let mut final_file = File::create(&config_foler.folder.join("Containerfile"))?;
    final_file.write_all(containerfile.as_bytes())?;
    Ok(())
}

fn build_image(folder: &PathBuf) -> anyhow::Result<()> {
    std::process::Command::new("podman")
        .arg("build")
        .arg("-t")
        .arg("localhost/bootc-image:latest")
        .arg("-f")
        .arg("Containerfile")
        .arg(".")
        .current_dir(folder)
        .status()?;
    Ok(())
}

pub fn assemble(config_path: &Path) -> Result<()> {
    //First we load the config
    let config = load_config(config_path).unwrap();
    //Then we prepare temporary folder
    let folder = prepare_folder()?;

    let tokio = tokio::runtime::Runtime::new().unwrap();
    //Download Container temolate
    let mut container_text = String::from("");
    tokio.block_on(async {
        container_text = download_container_template(config.distro_base)
            .await
            .unwrap();
    });
    //Modify container template
    let _ = modify_container_template(&folder, config.packages, container_text);

    let _ = build_image(&folder.folder);

    let _ = fs::remove_dir_all(&folder.folder);

    Ok(())
}
