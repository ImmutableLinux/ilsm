use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
// NOTE: pre_scripts, rootfs, and post-scripts will be checked later.

#[derive(Debug)]
pub struct AssembleConfig {
    /// Base Distribution Name
    pub distro_base: String,
    /// Packages to install
    pub packages: Vec<String>,
}

pub fn load_config(config_path: &Path) -> io::Result<AssembleConfig> {
    
    let distro_base_config = config_path.join("distro_base.ilsmconf");
    let distro_base_file = File::open(&distro_base_config)?;
    let distro_base_reader = BufReader::new(distro_base_file);

    let mut distro_base = None;

    for line_result in distro_base_reader.lines() {
        let line = line_result?;
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }

        if let Some(value) = trimmed.strip_prefix("base=") {
            let clean_value = value.trim().trim_matches('"');
            if !clean_value.is_empty() {
                distro_base = Some(clean_value.to_string());
                break;
            }
        }
    }

    let distro_base = distro_base.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid definition 'base=' in distro_base.ilsmconf",
        )
    })?;

    let packages_config = config_path.join("packages.ilsmconf");
    let packages_file = File::open(&packages_config)?;
    let packages_reader = BufReader::new(packages_file);

    let mut packages = Vec::new();

    for line_result in packages_reader.lines() {
        let line = line_result?;
        let trimmed = line.trim();

        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }

        packages.push(trimmed.to_string());
    }

    Ok(AssembleConfig {
        distro_base,
        packages,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

use super::*;

    #[test]
    fn test_assemble_config_int() {
        let distro_base_file = "distro_base.ilsmconf";
        fs::write(distro_base_file, "base=arch").unwrap();

        let packages_file = "packages.ilsmconf";
        fs::write(packages_file, "base\nlinux\nsystemd").unwrap();

        let config = load_config(Path::new(".")).unwrap();

        assert_eq!(config.distro_base, "arch");
        assert_eq!(config.packages, vec!["base", "linux", "systemd"]);
        fs::remove_file(distro_base_file).unwrap();
        fs::remove_file(packages_file).unwrap();
    }
}
