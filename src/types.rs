#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use clap::ValueEnum;

pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const MOUSE_NEITHER: u32 = 2;
pub const MOUSE_UNPRESSED: u32 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const SAMPLE_RATE: f64 = 48000.0;

#[repr(u8)]
#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum BootDrive {
    Fd0 = 0x00,
    Fd1 = 0x01,
    Hd0 = 0x80,
    Hd1 = 0x81,
}

pub type Sint32 = i32;
pub type SDL_Keycode = Sint32;

#[derive(Debug, Copy, Clone)]
pub struct KEYSTATE_t {
    pub scancode: u8,
    pub isNew: u8,
}

impl KEYSTATE_t {
    pub fn new() -> KEYSTATE_t {
        KEYSTATE_t {
            scancode: 0,
            isNew: 0,
        }
    }
}

pub type ReadB = Box<dyn FnMut(u32) -> u8>;
pub type ReadW = Box<dyn FnMut(u32) -> u16>;
pub type WriteB = Box<dyn FnMut(u32, u8)>;
pub type WriteW = Box<dyn FnMut(u32, u16)>;
