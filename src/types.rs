#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::{cell::RefCell, rc::Rc, time::{SystemTime, UNIX_EPOCH}};

use crate::machine::{MACHINE_t};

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

pub type ReadB = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32) -> u8>>;
pub type ReadW = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32) -> u16>>;
pub type WriteB = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32, u8)>>;
pub type WriteW = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32, u16)>>;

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

pub trait TimerCallee {
    fn tick(&mut self, machine: &mut MACHINE_t, id: TimerCalleeId) -> Option<TimerRequest>;
}

pub fn now_us_from_epoch() -> u64 {
    let now = SystemTime::now();
    let dur = now
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    dur.as_secs() * 1000000 + dur.subsec_micros() as u64
}
