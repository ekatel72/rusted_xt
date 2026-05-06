#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use std::time::{SystemTime, UNIX_EPOCH};

pub const TIMING_ENABLED: bool = true;
pub const TIMING_DISABLED: bool = false;

pub struct TIMER {
    pub interval: u64,
    pub previous: u64,
    pub enabled: bool,
    pub callback: Box<dyn FnMut(*mut c_void)>,
    pub data: *mut c_void,
}

pub static mut timing_cur: u64 = 0;
pub static mut timing_freq: u64 = 0;
pub static mut timers: Vec<TIMER> = Vec::new();

pub fn timing_getFreq() -> u64 {
    unsafe { timing_freq }
}

pub fn timing_getCur() -> u64 {
    let now = SystemTime::now();
    let dur = now
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    dur.as_secs() * 1000000 + dur.subsec_micros() as u64
}

pub fn timing_init() {
    unsafe {
        timing_freq = 1000000;
    }
}

pub fn timing_loop() {
    unsafe {
        timing_cur = timing_getCur();
        for tmr in timers.iter_mut() {
            if timing_cur >= (tmr.previous + tmr.interval) {
                if tmr.enabled != TIMING_DISABLED {
                    tmr.callback.as_mut()(tmr.data);
                    tmr.previous += tmr.interval;
                    if timing_cur > tmr.previous
                        && timing_cur.wrapping_sub(tmr.previous) >= (tmr.interval * 100)
                    {
                        tmr.previous = timing_cur;
                    }
                }
            }
        }
    }
}

pub fn timing_addTimer(
    callback: Box<dyn FnMut(*mut c_void)>,
    data: *mut c_void,
    frequency: f64,
    enabled: bool,
) -> u32 {
    unsafe {
        timing_addTimerUsingInterval(
            callback,
            data,
            (timing_freq as f64 / frequency) as u64,
            enabled,
        )
    }
}

pub fn timing_updateIntervalFreq(tnum: u32, frequency: f64) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.interval = (timing_freq as f64 / frequency) as u64;
        }
    }
}

pub fn timing_updateInterval(tnum: u32, interval: u64) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.interval = interval;
        }
    }
}

pub fn timing_timerEnable(tnum: u32) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.enabled = TIMING_ENABLED;
            tmr.previous = timing_getCur();
        }
    }
}

pub fn timing_timerDisable(tnum: u32) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.enabled = TIMING_DISABLED;
        }
    }
}

fn timing_addTimerUsingInterval(
    callback: Box<dyn FnMut(*mut c_void)>,
    data: *mut c_void,
    interval: u64,
    enabled: bool,
) -> u32 {
    unsafe {
        timing_cur = timing_getCur();
        let last = TIMER {
            interval: interval,
            previous: timing_cur,
            enabled,
            callback,
            data,
        };
        timers.push(last);
        timers.len() as u32 - 1
    }
}
