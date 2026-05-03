#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use crate::chipset::{
    i8237::I8237_t, i8253::I8253_t, i8255::I8255_t, i8259::I8259_t, uart::UART_t,
};
use crate::modules::audio::{blaster::BLASTER_t, nukedopl::opl3_chip, pcspeaker::PCSPEAKER_t};
use crate::modules::disk::biosdisk::BiosDisk;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::types::{CPU_t, KEYSTATE_t};
use core::mem::zeroed;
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
pub const MACHINE_HW_SKIP_OPL: i64 = -9223372036854775808;
pub const MACHINE_HW_SKIP_BLASTER: u64 = 4611686018427387904;
pub const MACHINE_HW_SKIP_UART0: u64 = 2305843009213693952;
pub const MACHINE_HW_SKIP_UART1: u64 = 1152921504606846976;
pub const MACHINE_HW_SKIP_RTC: u64 = 288230376151711744;

// #[derive(Clone)]
pub struct MACHINE_t {
    pub CPU: CPU_t,
    pub i8259: I8259_t,
    pub i8253: I8253_t,
    pub i8237: I8237_t,
    pub i8255: I8255_t,
    pub UART: [UART_t; 2usize],
    pub OPL3: opl3_chip,
    pub mixOPL: u8,
    pub blaster: BLASTER_t,
    pub mixBlaster: u8,
    pub pcspeaker: PCSPEAKER_t,
    pub KeyState: KEYSTATE_t,
    pub hwflags: u64,
    pub pcap_if: i32,
    pub baudrate: u32,
    pub speed: f64,
    pub console: OnceLock<Arc<Mutex<SdlConsole>>>,
    pub memory: Vec<Vec<u8>>,
    pub bios_disk: BiosDisk,
}
impl MACHINE_t {
    pub fn new() -> MACHINE_t {
        unsafe {
            MACHINE_t {
                CPU: zeroed::<CPU_t>(),
                i8259: zeroed::<I8259_t>(),
                i8253: zeroed::<I8253_t>(),
                i8237: zeroed::<I8237_t>(),
                i8255: zeroed::<I8255_t>(),
                UART: zeroed::<[UART_t; 2usize]>(),
                OPL3: zeroed::<opl3_chip>(),
                mixOPL: 0,
                blaster: zeroed::<BLASTER_t>(),
                mixBlaster: 0,
                pcspeaker: zeroed::<PCSPEAKER_t>(),
                KeyState: zeroed::<KEYSTATE_t>(),
                hwflags: 0,
                pcap_if: 0,
                baudrate: 0,
                speed: 0.0,
                console: OnceLock::new(),
                memory: Vec::new(),
                bios_disk: BiosDisk::build(),
            }
        }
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
