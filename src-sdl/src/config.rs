use anyhow::{bail, Context, Result};
use rusted_xt_core::machine::modules::disk::BiosDisk;
use rusted_xt_core::machine::{BootDrive, MachineConfig, SoundBlasterConfig};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(debug_assertions)]
#[allow(unused)]
use rusted_xt_core::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::Ordering;

const CONFIG_TOML: &str = "../config.toml";

#[derive(Debug, Deserialize)]
struct DiskConfig {
    fd0: Option<String>,
    fd1: Option<String>,
    hd0: Option<String>,
    hd1: Option<String>,
    boot: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AppConfig {
    disk: DiskConfig,
    machine: MachineConfig,
    sdl: SdlConfig,
}

#[derive(Debug, Deserialize, Clone)]
struct SdlConfig {
    #[serde(default = "default_mouse_sensitivity")]
    mouse_sensitivity: f32,
}

fn default_mouse_sensitivity() -> f32 {
    0.55
}

#[derive(Clone)]
pub struct ConfigLoader {
    bios_disk: BiosDisk,
    machine_config: MachineConfig,
    sdl_config: SdlConfig,
}

impl ConfigLoader {
    pub fn load() -> Result<ConfigLoader> {
        let root_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let config_path = root_dir.join(CONFIG_TOML);
        if !config_path.exists() {
            bail!("Config file not found: {}", config_path.display());
        }
        let loader = ConfigLoader::build(&config_path)?;
        Ok(loader)
    }

    pub fn machine_config(&self) -> &MachineConfig {
        &self.machine_config
    }

    pub fn bios_disk(&self) -> &BiosDisk {
        &self.bios_disk
    }

    pub fn mouse_sensitivity(&self) -> f32 {
        self.sdl_config.mouse_sensitivity
    }

    fn build(config_path: &PathBuf) -> Result<ConfigLoader> {
        let base_dir = config_path.parent().unwrap_or_else(|| Path::new(""));
        let toml_str = fs::read_to_string(config_path)
            .with_context(|| format!("Failed to read config: {}", config_path.display()))?;
        let mut app_config: AppConfig = toml::from_str(&toml_str)
            .with_context(|| format!("Failed to parse config: {}", config_path.display()))?;
        Self::validate_sound_blaster(&app_config.machine.sound_blaster)?;

        // Load BIOS/ROM files: check existence and size.
        for mem in &mut app_config.machine.mem_configs {
            if let Some(ref filename) = mem.filename {
                let path = base_dir.join(filename);
                if !path.exists() {
                    bail!("BIOS/ROM file not found: {}", path.display());
                }
                let metadata = fs::metadata(&path)
                    .with_context(|| format!("Failed to read metadata: {}", path.display()))?;
                let file_size = metadata.len() as u32;
                if file_size != mem.size {
                    bail!(
                        "BIOS/ROM size mismatch for {}: expected {} but got {}",
                        path.display(),
                        mem.size,
                        file_size
                    );
                }
                let file_data = fs::read(&path)
                    .with_context(|| format!("Failed to read ROM file: {}", path.display()))?;
                mem.data = Some(file_data);
            }
        }

        let mut bios_disk = BiosDisk::new();

        // Load floppy/HDD images. If any specified file is missing, return Err.
        let disk_entries: [(Option<&String>, usize); 4] = [
            (app_config.disk.fd0.as_ref(), 0),
            (app_config.disk.fd1.as_ref(), 1),
            (app_config.disk.hd0.as_ref(), 2),
            (app_config.disk.hd1.as_ref(), 3),
        ];

        for (opt_filename, drivenum) in &disk_entries {
            if let Some(filename) = opt_filename {
                let path = base_dir.join(filename);
                let disp = path.display();
                if !path.exists() {
                    bail!("Disk image not found: {}", disp);
                }
                let disk_data = fs::read(&path)
                    .with_context(|| format!("Failed to read disk image: {}", disp))?;
                bios_disk
                    .insert(*drivenum, disk_data, Some(path.clone()))
                    .with_context(|| format!("Failed to load disk image: {}", disp))?;
            }
        }

        // Determine boot drive.
        if let Some(boot) = app_config.disk.boot {
            let drive = match boot.as_str() {
                "fd0" => BootDrive::Fd0,
                "fd1" => BootDrive::Fd1,
                "hd0" => BootDrive::Hd0,
                "hd1" => BootDrive::Hd1,
                _ => bail!("Invalid boot drive: {}", boot),
            };
            bios_disk.set_boot(drive);
        } else {
            // Priority: HDD0 -> HDD1 -> FDD0 -> FDD1
            let priority = [
                (app_config.disk.hd0.as_ref(), BootDrive::Hd0),
                (app_config.disk.hd1.as_ref(), BootDrive::Hd1),
                (app_config.disk.fd0.as_ref(), BootDrive::Fd0),
                (app_config.disk.fd1.as_ref(), BootDrive::Fd1),
            ];
            for (opt_filename, drive) in &priority {
                if opt_filename.is_some() {
                    bios_disk.set_boot(*drive);
                    break;
                }
            }
        }

        Ok(ConfigLoader {
            bios_disk,
            machine_config: app_config.machine,
            sdl_config: app_config.sdl,
        })
    }

    fn validate_sound_blaster(cfg: &SoundBlasterConfig) -> Result<()> {
        if cfg.base_port < 0x200 || cfg.base_port > 0x280 || (cfg.base_port & 0x0F) != 0 {
            bail!(
                "Invalid sound_blaster.base_port: {:#04X}. Must be 0x200-0x280 aligned to 0x10.",
                cfg.base_port
            );
        }
        if cfg.mpu_base_port < 0x300 || cfg.mpu_base_port > 0x330 || (cfg.mpu_base_port & 0x0F) != 0
        {
            bail!(
            "Invalid sound_blaster.mpu_base_port: {:#04X}. Must be 0x300-0x330 aligned to 0x10.",
            cfg.mpu_base_port
        );
        }
        if !matches!(cfg.irq, 2 | 5 | 7) {
            bail!(
                "Invalid sound_blaster.irq: {}. Must be 2, 5, or 7. \
                 IRQ >= 8 is unsupported because no slave PIC is emulated.",
                cfg.irq
            );
        }
        if !matches!(cfg.dma, 0 | 1 | 3) {
            bail!(
                "Invalid sound_blaster.dma: {}. Must be 0, 1, or 3.",
                cfg.dma
            );
        }
        if !matches!(cfg.dma16, 5..=7) {
            bail!(
                "Invalid sound_blaster.dma16: {}. Must be 5, 6, or 7.",
                cfg.dma16
            );
        }
        Ok(())
    }
}
