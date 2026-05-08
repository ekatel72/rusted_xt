#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{
    i8237::I8237_t, i8253::I8253_t, i8255::I8255_t, i8259::I8259_t, uart::UART_t,
};
use crate::cpu::types::CPU_t;
use crate::modules::audio::sdlaudio::SdlAudio;
use crate::modules::audio::{blaster::BLASTER_t, nukedopl::OPL3, pcspeaker::PCSPEAKER_t};
use crate::modules::disk::biosdisk::BiosDisk;
use crate::modules::input::mouse::MOUSE_t;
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

// #[derive(Clone)]
pub struct MACHINE_t {
    pub CPU: CPU_t,
    pub i8259: I8259_t,
    pub i8253: I8253_t,
    pub i8237: I8237_t,
    pub i8255: I8255_t,
    pub UART: [UART_t; 2usize],
    pub OPL3: OPL3,
    pub mixOPL: u8,
    pub blaster: BLASTER_t,
    pub mixBlaster: u8,
    pub pcspeaker: PCSPEAKER_t,
    pub KeyState: KEYSTATE_t,
    pub sdl_audio: SdlAudio,
    pub hwflags: u64,
    pub pcap_if: i32,
    pub baudrate: u32,
    pub speed: f64,
    pub console: OnceLock<Arc<Mutex<SdlConsole>>>,
    pub memory: Vec<Vec<u8>>,
    pub bios_disk: BiosDisk,
    pub mouse: MOUSE_t,
    pub timing: Timing,
}
impl MACHINE_t {
    pub fn new() -> MACHINE_t {
        MACHINE_t {
            CPU: CPU_t::new(),
            i8259: I8259_t::new(),
            i8253: I8253_t::new(),
            i8237: I8237_t::new(),
            i8255: I8255_t::new(),
            UART: [UART_t::new(), UART_t::new()],
            OPL3: OPL3::new(),
            mixOPL: 0,
            blaster: BLASTER_t::new(),
            mixBlaster: 0,
            pcspeaker: PCSPEAKER_t::new(),
            KeyState: KEYSTATE_t::new(),
            sdl_audio: SdlAudio::new(),
            hwflags: 0,
            pcap_if: 0,
            baudrate: 0,
            speed: 0.0,
            console: OnceLock::new(),
            memory: Vec::new(),
            bios_disk: BiosDisk::build(),
            mouse: MOUSE_t::new(),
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
