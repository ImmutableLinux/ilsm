mod assemble;
mod assemble_config;

use std::path::Path;

use crate::assemble::assemble;

//INCLUDE SCRIPTS
pub static BOOTC_ROOTFS: &str = include_str!("../scripts/shared/bootc-rootfs.sh");
pub static BOOTUPD_GENERATOR: &str = include_str!("../scripts/shared/bootupd-generator.sh");
pub static INITRAMFS: &str = include_str!("../scripts/shared/initramfs.sh");

fn main() -> anyhow::Result<()> {
    assemble(Path::new("."))?;
    Ok(())
}
