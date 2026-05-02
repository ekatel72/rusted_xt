#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use core::mem::transmute;
use std::time::{SystemTime, UNIX_EPOCH};

pub const TIMING_ENABLED: u8 = 1;
pub const TIMING_DISABLED: u8 = 0;

pub type TimerCb = unsafe extern "C" fn(arg1: *mut c_void);
#[derive(Debug, Copy, Clone)]
pub struct TIMER_s {
    pub interval: u64,
    pub previous: u64,
    pub enabled: u8,
    pub callback: *mut TimerCb,
    pub data: *mut c_void,
}
pub type TIMER = TIMER_s;

pub static mut timing_cur: u64 = 0;
pub static mut timing_freq: u64 = 0;
pub static mut timers: Vec<TIMER> = Vec::new();

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_getFreq() -> u64 {
    unsafe { timing_freq }
}

pub fn timing_getCur() -> u64 {
    let now = SystemTime::now();
    let dur = now
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    dur.as_secs() * 1000000 + dur.subsec_micros() as u64
}

pub fn timing_init() -> i32 {
    unsafe {
        timing_freq = 1000000;
        0
    }
}

pub fn timing_loop() {
    unsafe {
        timing_cur = timing_getCur();
        for tmr in timers.iter_mut() {
            if timing_cur >= (tmr.previous + tmr.interval) {
                if tmr.enabled != TIMING_DISABLED {
                    if !tmr.callback.is_null() {
                        let func: TimerCb = transmute(tmr.callback);
                        func(tmr.data);
                    }
                    tmr.previous += tmr.interval;
                    if timing_cur > tmr.previous
                        && (timing_cur - tmr.previous) >= (tmr.interval * 100)
                    {
                        tmr.previous = timing_cur;
                    }
                }
            }
        }
    }
}

pub fn timing_addTimer(
    callback: *mut c_void,
    data: *mut c_void,
    frequency: f64,
    enabled: u8,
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
    callback: *mut c_void,
    data: *mut c_void,
    interval: u64,
    enabled: u8,
) -> u32 {
    unsafe {
        timing_cur = timing_getCur();
        let last = TIMER_s {
            interval: interval,
            previous: timing_cur,
            enabled,
            callback: callback as *mut TimerCb,
            data,
        };
        timers.push(last);
        timers.len() as u32 - 1
    }
}
