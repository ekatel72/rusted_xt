#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const SAMPLE_RATE: f64 = 48000.0;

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
