use std::fs::File;
use std::path::{PathBuf, Path};
use std::{default, fs};
use std::io::prelude::*;
use anyhow::Result;
use chrono::{DateTime, Local};
use reqwest;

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

    let mut assembleFolder = AssembleFolder {
        folder: temp_foler_path,
        rootfs_exists: false,
        pre_scripts_exists: false,
        post_scripts_exists: false,
    };

    //Check if the rootfs folder exists
    if Path::new("rootfs").exists() {
        assembleFolder.rootfs_exists = true;
        dircpy::copy_dir("rootfs", &assembleFolder.folder);
    }

    let shared_folder_path = assembleFolder.folder.join("shared");
    fs::create_dir_all(&shared_folder_path);

    //Check if the pre-scripts folder exists
    if Path::new("pre-scripts").exists() {
        assembleFolder.pre_scripts_exists = true;
        dircpy::copy_dir("pre-scripts", &shared_folder_path);
    }

    //Check if the post-scripts folder exists
    if Path::new("post-scripts").exists() {
        assembleFolder.post_scripts_exists = true;
        dircpy::copy_dir("post-scripts", &shared_folder_path);
    }
    Ok(assembleFolder)
}

async fn download_container_template(base: String) -> Result<String> {
    let url = TEMPLATE_URL.replace("base", &base);
    let req = reqwest::get(url).await?;
    let output = req.text().await?;
    Ok(output)
}

fn modify_container_template(config_foler: &AssembleFolder, packages: Vec<String>, containerfile: String) -> Result<()> {
    //1. Replace packages with actual packages
    let packages_line = packages.join(" ");
    containerfile.replace("[PACKAGES]", &packages_line);

    //1. Replace #ROOTFS-HERE with actual rootfs
    if config_foler.rootfs_exists {
        let docker_cmd = "COPY ./rootfs/ /";
        containerfile.replace("#ROOTFS-HERE", docker_cmd);
    }

    //2. Replace #PRE-SCRIPTS-HERE, and #POST-SCRIPTS-HERE, with actual pre-scripts and post-scripts if exists
    if config_foler.pre_scripts_exists {
        let docker_cmd = r#"RUN --mount=type=bind,from=ctx,source=/,target=/ctx \
        for f in /ctx/shared/pre-scripts/*.sh; do [ -e "$f" ] && sh "$f"; done"#;

        containerfile.replace("#PRE-SCRIPTS-HERE", docker_cmd);
    }


    if config_foler.post_scripts_exists {
        let docker_cmd = r#"RUN --mount=type=bind,from=ctx,source=/,target=/ctx \
        for f in /ctx/shared/post-scripts/*.sh; do [ -e "$f" ] && sh "$f"; done"#;

        containerfile.replace("#PRE-SCRIPTS-HERE", docker_cmd);
    }

    let mut final_file = File::create(&config_foler.folder)?;
    final_file.write_all(containerfile.as_bytes())?;
    Ok(())
}

fn build_image() {
    //TODO: Build actual container image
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
        container_text = download_container_template(config.distro_base).await.unwrap();
    });
    //Modify container template
    modify_container_template(&folder, config.packages, container_text);

    build_image();

    fs::remove_dir(&folder.folder);

    Ok(())
}