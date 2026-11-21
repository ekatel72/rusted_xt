use super::{cpu::Cpu, data_bus::DataBus};
use crate::{
    machine::{modules::disk::BiosDisk},
    speed_control::SpeedControl,
    types::{DEFAULT_SPEED, MACHINE_CONFIG_FILE, MOUSE_BAUDRATE},
};
use serde::{Deserialize, Serialize};
use std::{cell::OnceCell, path::PathBuf, str::FromStr};

#[cfg(debug_assertions)]
use crate::machine::cpu_logger::CpuLogger; 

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
pub struct SoundBlasterConfig {
    pub base_port: u16,
    pub mpu_base_port: u16,
    pub irq: u8,
    pub dma: u8,
    pub dma16: u8,
}

impl Default for SoundBlasterConfig {
    fn default() -> Self {
        SoundBlasterConfig {
            base_port: 0x220,
            mpu_base_port: 0x330,
            irq: 5,
            dma: 1,
            dma16: 5,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct MachineConfig {
    pub speed: f64,
    pub baudrate: u32,
    pub show_mips: bool,
    pub attributes: Vec<MachineAttribute>,
    #[serde(rename = "memory")]
    pub mem_configs: Vec<MemoryConfig>,
    #[serde(rename = "sound_blaster")]
    pub sound_blaster: SoundBlasterConfig,
}

pub struct Machine {
    pub data_bus: DataBus,
    pub spd_ctrl: SpeedControl,
    pub cpu: Cpu,
    pub speed: f64,
    pub config: OnceCell<MachineConfig>,
    pub config_path: PathBuf,
    #[cfg(debug_assertions)]
    pub cpu_logger: CpuLogger,
}

unsafe impl Send for Machine {}
impl Machine {
    pub fn new() -> Machine {
        Machine {
            data_bus: DataBus::new(),
            spd_ctrl: SpeedControl::new(),
            cpu: Cpu::new(),
            speed: 0.0,
            config: OnceCell::new(),
            config_path: PathBuf::from_str(MACHINE_CONFIG_FILE).unwrap(),
            #[cfg(debug_assertions)]
            cpu_logger: CpuLogger::new(),
        }
    }

    pub fn init(&mut self, config: MachineConfig, bios_disk: BiosDisk) {
        self.speed = config.speed;
        self.spd_ctrl
            .set_speed(self.speed, self.data_bus.timing_mut());
        self.set_show_mips(config.show_mips);
        if (300..=115200).contains(&config.baudrate) {
            self.set_baudrate(config.baudrate);
        }
        self.cpu.reset();
        self.data_bus.init(&config, bios_disk);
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
            baudrate: MOUSE_BAUDRATE,
            show_mips: false,
            mem_configs,
            attributes: vec![
                MachineAttribute::HasBlaster,
                MachineAttribute::HasMouseUart1,
                MachineAttribute::HasRtc,
                MachineAttribute::HasDiskHle,
            ],
            sound_blaster: SoundBlasterConfig::default(),
        }
    }
}
