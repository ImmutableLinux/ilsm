mod assemble;
mod assemble_config;

use std::path::PathBuf;

use crate::assemble::assemble;
use clap::{Parser, Subcommand};

//INCLUDE SCRIPTS
pub static BOOTC_ROOTFS: &str = include_str!("../scripts/shared/bootc-rootfs.sh");
pub static BOOTUPD_GENERATOR: &str = include_str!("../scripts/shared/bootupd-generator.sh");
pub static INITRAMFS: &str = include_str!("../scripts/shared/initramfs.sh");

#[derive(Parser)]
#[command(name = "ilsm")]
#[command(version, about = "Immutable Linux System Manager")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Assemble server-side image
    Assemble {
        /// Path to assembly folder
        #[arg(short, long, default_value = ".")]
        config_path: PathBuf,

        /// Image name
        #[arg(short, long, default_value = "ilsm_image:latest")]
        image_name: String,
    },
}
fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Assemble {
            config_path,
            image_name,
        } => {
            println!("Assembling image...");
            assemble(&config_path, image_name)?;
        }
    }
    Ok(())
}
