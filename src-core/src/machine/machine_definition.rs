use super::{cpu::Cpu, data_bus::DataBus};
use crate::{
    machine::{cpu_logger::CpuLogger, modules::disk::BiosDisk},
    speed_control::SpeedControl,
    types::{DEFAULT_SPEED, MACHINE_CONFIG_FILE},
};
use serde::{Deserialize, Serialize};
use std::{cell::OnceCell, path::PathBuf, str::FromStr};

#[allow(unused)]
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

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct MemoryConfig {
    pub memtype: MemoryType,
    pub start: u32,
    pub size: u32,
    pub filename: Option<String>,
    #[serde(skip)]
    pub data: Option<Vec<u8>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct MachineConfig {
    pub speed: f64,
    pub baudrate: u32,
    pub show_mips: bool,
    pub fps_lock: f64,
    pub attributes: Vec<MachineAttribute>,
    #[serde(rename = "memory")]
    pub mem_configs: Vec<MemoryConfig>,
}

pub struct Machine {
    pub databus: DataBus,
    pub spd_ctrl: SpeedControl,
    pub cpu: Cpu,
    pub speed: f64,
    pub config: OnceCell<MachineConfig>,
    pub config_path: PathBuf,
    pub cpu_logger: CpuLogger,
}

unsafe impl Send for Machine {}
impl Machine {
    pub fn new() -> Machine {
        Machine {
            databus: DataBus::new(),
            spd_ctrl: SpeedControl::new(),
            cpu: Cpu::new(),
            speed: 0.0,
            config: OnceCell::new(),
            config_path: PathBuf::from_str(MACHINE_CONFIG_FILE).unwrap(),
            cpu_logger: CpuLogger::new(),
        }
    }

    pub fn init(&mut self, config: MachineConfig, bios_disk: BiosDisk) {
        self.speed = config.speed;
        self.spd_ctrl
            .set_speed(self.speed, self.databus.timing_mut());
        self.set_show_mips(config.show_mips);
        if (300..=115200).contains(&config.baudrate) {
            self.set_baudrate(config.baudrate);
        }
        if (1.0..=144.0).contains(&config.fps_lock) {
            self.databus.vga_set_lock_fps(config.fps_lock);
        }
        self.cpu.reset();
        self.databus.init(&config, bios_disk);
        let _ = self.config.set(config);
    }
}

impl Default for MachineConfig {
    fn default() -> Self {
        let mem_configs = vec![
            MemoryConfig {
                memtype: MemoryType::Ram,
                start: 0x00000,
                size: 0xA0000,
                filename: None,
                data: None,
            },
            MemoryConfig {
                memtype: MemoryType::VideoRam,
                start: 0xA0000,
                size: 0x20000,
                filename: None,
                data: None,
            },
            MemoryConfig {
                memtype: MemoryType::VideoRom,
                start: 0xC0000,
                size: 0x08000,
                filename: Some(String::from_str("roms/video/et4000.bin").unwrap()),
                data: None,
            },
            MemoryConfig {
                memtype: MemoryType::Rom,
                start: 0xD0000,
                size: 0x02000,
                filename: Some(String::from_str("roms/disk/ide_xt.bin").unwrap()),
                data: None,
            },
            MemoryConfig {
                memtype: MemoryType::Rom,
                start: 0xFE000,
                size: 0x02000,
                filename: Some(String::from_str("roms/machine/generic_xt/pcxtbios.bin").unwrap()),
                data: None,
            },
        ];
        MachineConfig {
            speed: DEFAULT_SPEED,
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
