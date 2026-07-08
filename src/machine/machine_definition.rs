use super::{cpu::Cpu, data_bus::DataBus};
use crate::{speed_control::SpeedControl, types::MACHINE_CONFIG_FILE};
use serde::{Deserialize, Serialize};
use std::{
    cell::OnceCell,
    fs::{self},
    path::PathBuf,
    str::FromStr,
    sync::{Arc, Mutex},
};
use toml;

#[cfg(debug_assertions)]
use crate::{
    LOGGING_ENABLED,
    cpu_logger::{MachineState, ms_create_machine_state},
};
#[cfg(debug_assertions)]
use std::sync::atomic::Ordering;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConfigurationError {
    FileReadFailed,
    TomlParsingFailed,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MachineAttribute {
    HasOpl,
    HasBlaster,
    HasMouseUart0,
    HasMouseUart1,
    HasRtc,
    HasDiskHle,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MemoryType {
    Ram,
    Rom,
    VideoRam,
    VideoRom,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct MemoryConfig {
    pub memtype: MemoryType,
    pub start: u32,
    pub size: u32,
    pub filename: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct MachineConfig {
    pub speed: f64,
    pub baudrate: u32,
    pub show_mips: bool,
    pub fps_lock: f64,
    pub attributes: Vec<MachineAttribute>,
    pub mem_configs: Vec<MemoryConfig>,
}


pub struct _Machine {
    pub databus: DataBus,
    pub spd_ctrl: SpeedControl,
    pub cpu: Cpu,
    pub speed: f64,
    pub config: OnceCell<MachineConfig>,
    pub config_path: PathBuf,

    #[cfg(debug_assertions)]
    pub state: MachineState,
}

#[derive(Clone)]
pub struct Machine(pub(crate) Arc<Mutex<_Machine>>);
unsafe impl Send for Machine {}
impl Machine {
    pub fn new() -> Machine {
        #[cfg(debug_assertions)]
        let state = unsafe {
            use crate::cpu_logger::MS_HAS_8259;

            ms_create_machine_state(MS_HAS_8259)
        };

        Machine(Arc::new(Mutex::new(_Machine {
            databus: DataBus::new(),
            spd_ctrl: SpeedControl::new(),
            cpu: Cpu::new(),
            speed: 0.0,
            config: OnceCell::new(),
            config_path: PathBuf::from_str(MACHINE_CONFIG_FILE).unwrap(),

            #[cfg(debug_assertions)]
            state,
        })))
    }

    pub fn init(&mut self) {
        //description: "Generic XT clone with VGA, speed unlimited",
        let config = if let Ok(cfg) = self.read_config_toml() {
            cfg
        } else {
            Self::default_config()
        };
        let mut ref_mut = self.0.lock().unwrap();
        if config.speed == 0.0 {
            ref_mut.speed = config.speed;
        } else if config.speed < 0.0 {
            ref_mut.speed = -1.0;
        }
        ref_mut.set_showMIPS(config.show_mips);
        if (300..=115200).contains(&config.baudrate) {
            ref_mut.set_baudrate(config.baudrate);
        }
        if (1.0..=144.0).contains(&config.fps_lock) {
            ref_mut.databus.vga_set_lock_fps(config.fps_lock);
        }
        ref_mut.cpu.reset();
        ref_mut.databus.init(&config);
        let _ = ref_mut.config.set(config);
    }

    pub fn read_config_toml(&mut self) -> Result<MachineConfig, ConfigurationError> {
        let path = &self.0.lock().unwrap().config_path;
        if let Ok(toml_str) = fs::read_to_string(path) {
            if let Ok(config) = toml::from_str(&toml_str) {
                return Ok(config);
            } else {
                return Err(ConfigurationError::TomlParsingFailed);
            }
        }
        Err(ConfigurationError::FileReadFailed)
    }

    #[allow(unused)]
    pub fn write_config_toml(&mut self, dest_path: &str) {
        let config = Self::default_config();
        let toml = toml::to_string(&config).unwrap();
        let mut modified = String::new();
        for line in toml.lines() {
            if line.contains("start = ") {
                let trimed = line.trim_end();
                let v = u32::from_str(&trimed[8..trimed.len()]);
                modified += format!("start = {:#X}\n", v.unwrap()).as_str();
            } else if line.contains("size = ") {
                let trimed = line.trim_end();
                let v = u32::from_str(&trimed[7..trimed.len()]);
                modified += format!("size = {:#X}\n", v.unwrap()).as_str();
            } else {
                modified += format!("{}\n", line).as_str();
            }
        }
        if let Err(_) = fs::write(dest_path, modified) {
            #[cfg(debug_assertions)]
            if LOGGING_ENABLED.load(Ordering::Relaxed) {
                log::warn!("Cannot open {}", dest_path);
            }
        }
    }

    fn default_config() -> MachineConfig {
        let mem_configs = vec![
            MemoryConfig {
                memtype: MemoryType::Ram,
                start: 0x00000,
                size: 0xA0000,
                filename: None,
            },
            MemoryConfig {
                memtype: MemoryType::VideoRam,
                start: 0xA0000,
                size: 0x20000,
                filename: None,
            },
            MemoryConfig {
                memtype: MemoryType::VideoRom,
                start: 0xC0000,
                size: 0x08000,
                filename: Some(String::from_str("roms/video/et4000.bin").unwrap()),
            },
            MemoryConfig {
                memtype: MemoryType::Rom,
                start: 0xD0000,
                size: 0x02000,
                filename: Some(String::from_str("roms/disk/ide_xt.bin").unwrap()),
            },
            MemoryConfig {
                memtype: MemoryType::Rom,
                start: 0xFE000,
                size: 0x02000,
                filename: Some(String::from_str("roms/machine/generic_xt/pcxtbios.bin").unwrap()),
            },
        ];
        MachineConfig {
            speed: -1.0,
            baudrate: 115200,
            show_mips: false,
            fps_lock: 0.0,
            mem_configs,
            attributes: vec![
                MachineAttribute::HasBlaster,
                MachineAttribute::HasMouseUart1,
                MachineAttribute::HasRtc,
                MachineAttribute::HasDiskHle,
            ],
        }
    }
}
