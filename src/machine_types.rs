#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{i8237::I8237, i8253::I8253, i8255::I8255, i8259::I8259, uart::UART};
use crate::cpu::types::CPU_t;
use crate::modules::audio::sdlaudio::SdlAudio;
use crate::modules::audio::{blaster::BLASTER_t, nukedopl::OPL3, pcspeaker::PCSPEAKER};
use crate::modules::disk::biosdisk::BiosDisk;
use crate::modules::input::mouse::MOUSE;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::timing::Timing;
use crate::types::KEYSTATE_t;
use std::sync::{Arc, Mutex, OnceLock};

pub const MACHINE_MEM_RAM: u8 = 0;
pub const MACHINE_MEM_ROM: u8 = 1;
pub const MACHINE_ROM_REQUIRED: u8 = 1;
pub const MACHINE_ROM_ISNOTROM: u8 = 2;
pub const MACHINE_HW_OPL: u64 = 1;
pub const MACHINE_HW_BLASTER: u64 = 2;
pub const MACHINE_HW_UART0_NONE: u64 = 4;
pub const MACHINE_HW_UART0_MOUSE: u64 = 8;
pub const MACHINE_HW_UART1_NONE: u64 = 32;
pub const MACHINE_HW_UART1_MOUSE: u64 = 64;
pub const MACHINE_HW_RTC: u64 = 256;
pub const MACHINE_HW_DISK_HLE: u64 = 512;
pub const MACHINE_HW_SKIP_OPL: u64 = 0x8000000000000000;
pub const MACHINE_HW_SKIP_BLASTER: u64 = 0x4000000000000000;
pub const MACHINE_HW_SKIP_UART0: u64 = 0x2000000000000000;
pub const MACHINE_HW_SKIP_UART1: u64 = 0x1000000000000000;
pub const MACHINE_HW_SKIP_RTC: u64 = 0x0400000000000000;

pub struct MACHINE_t {
    pub mixOPL: u8,
    pub mixBlaster: u8,
    pub hwflags: u64,
    pub pcap_if: i32,
    pub baudrate: u32,
    pub speed: f64,
    pub running: Arc<Mutex<bool>>,
    pub memory: Vec<Vec<u8>>,
    pub CPU: CPU_t,
    pub i8259: I8259,
    pub i8253: I8253,
    pub i8237: I8237,
    pub i8255: I8255,
    pub UART: [UART; 2usize],
    pub OPL3: OPL3,
    pub blaster: BLASTER_t,
    pub pcspeaker: PCSPEAKER,
    pub KeyState: KEYSTATE_t,
    pub sdl_audio: SdlAudio,
    pub console: OnceLock<Arc<Mutex<SdlConsole>>>,
    pub bios_disk: BiosDisk,
    pub mouse: MOUSE,
    pub timing: Timing,
}
impl MACHINE_t {
    pub fn new() -> MACHINE_t {
        MACHINE_t {
            mixOPL: 0,
            mixBlaster: 0,
            hwflags: 0,
            pcap_if: 0,
            baudrate: 0,
            speed: 0.0,
            running: Arc::new(Mutex::new(true)),
            memory: Vec::new(),
            CPU: CPU_t::new(),
            i8259: I8259::new(),
            i8253: I8253::new(),
            i8237: I8237::new(),
            i8255: I8255::new(),
            UART: [UART::new(), UART::new()],
            OPL3: OPL3::new(),
            blaster: BLASTER_t::new(),
            pcspeaker: PCSPEAKER::new(),
            KeyState: KEYSTATE_t::new(),
            sdl_audio: SdlAudio::new(),
            console: OnceLock::new(),
            bios_disk: BiosDisk::build(),
            mouse: MOUSE::new(),
            timing: Timing::new(),
        }
    }

    pub fn update_sample_timing(&mut self) {
        let ptr = (&mut self.sdl_audio) as *mut SdlAudio;
        SdlAudio::updateSampleTiming(ptr);
    }
}

#[derive(Debug, Clone)]
pub struct MACHINEMEM_t<'a> {
    pub memtype: u8,
    pub start: u32,
    pub size: u32,
    pub required: u8,
    pub filename: &'a str,
}

#[derive(Debug, Copy, Clone)]
pub struct MACHINEDEF_t {
    pub speed: f64,
    pub hwflags: u64,
}
