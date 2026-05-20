#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::{
    time::{SystemTime, UNIX_EPOCH},
};

pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const SAMPLE_RATE: f64 = 48000.0;

#[derive(Debug, Copy, Clone)]
pub struct KEYSTATE_t {
    pub scancode: u8,
}

impl KEYSTATE_t {
    pub fn new() -> KEYSTATE_t {
        KEYSTATE_t { scancode: 0 }
    }
}

#[derive(Clone)]
pub enum TimerCalleeId {
    I8253,
    I8255,
    Blaster,
    PCSpeaker,
    Mouse,
    SdlAudio,
    SdlConsole,
    VgaBlink,
    VgaHBlink,
    VgaHBlinkEnd,
    VgaDraw,
    SpeedControlOpTimer,
    SpeedControlCpuTimer,
}
pub struct Timer {
    pub interval: u64,
    pub previous: u64,
    pub enabled: bool,
    pub callee_id: TimerCalleeId,
}

#[derive(Clone, Copy)]
pub struct TimerRequest {
    pub enabled: bool,
    pub id: u32,
}

pub fn now_us_from_epoch() -> u64 {
    let now = SystemTime::now();
    let dur = now
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    dur.as_secs() * 1000000 + dur.subsec_micros() as u64
}
