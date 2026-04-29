#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::types::{gettimeofday, timeval};

use core::ffi::{c_double, c_int, c_uchar, c_uint, c_ulong, c_void};
use core::mem::{transmute, zeroed};
use core::ptr::null_mut;

pub const TIMING_ENABLED: c_uchar = 1;
pub const TIMING_DISABLED: c_uchar = 0;

pub type TimerCb = unsafe extern "C" fn(arg1: *mut c_void);
#[derive(Debug, Copy, Clone)]
pub struct TIMER_s {
    pub interval: c_ulong,
    pub previous: c_ulong,
    pub enabled: c_uchar,
    pub callback: *mut TimerCb,
    pub data: *mut c_void,
}
pub type TIMER = TIMER_s;

pub static mut timing_cur: c_ulong = 0;
pub static mut timing_freq: c_ulong = 0;
pub static mut timers: Vec<TIMER> = Vec::new();

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_getFreq() -> c_ulong {
    unsafe { timing_freq }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_getCur() -> c_ulong {
    unsafe {
        let mut tv: timeval = zeroed::<timeval>();
        gettimeofday(&mut tv, null_mut());
        timing_cur = tv.tv_sec as c_ulong * 1000000 + tv.tv_usec as c_ulong;

        timing_cur
    }
}

pub fn timing_init() -> c_int {
    unsafe {
        timing_freq = 1000000;
        0
    }
}

pub fn timing_loop() {
    unsafe {
        let mut tv: timeval = zeroed::<timeval>();
        gettimeofday(&mut tv, null_mut());
        timing_cur = tv.tv_sec as c_ulong * 1000000 + tv.tv_usec as c_ulong;
        for tmr in timers.iter_mut() {
            if timing_cur >= (tmr.previous + tmr.interval) {
                if tmr.enabled != TIMING_DISABLED {
                    if !tmr.callback.is_null() {
                        let func: TimerCb = transmute(tmr.callback);
                        func(tmr.data);
                    }
                    tmr.previous += tmr.interval;
                    if (timing_cur - tmr.previous) >= (tmr.interval * 100) {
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
    frequency: c_double,
    enabled: c_uchar,
) -> c_uint {
    unsafe {
        timing_addTimerUsingInterval(
            callback,
            data,
            (timing_freq as c_double / frequency) as c_ulong,
            enabled,
        )
    }
}

pub fn timing_updateIntervalFreq(tnum: c_uint, frequency: c_double) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.interval = (timing_freq as c_double / frequency) as c_ulong;
        }
    }
}

pub fn timing_updateInterval(tnum: c_uint, interval: c_ulong) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.interval = interval;
        }
    }
}

pub fn timing_timerEnable(tnum: c_uint) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.enabled = TIMING_ENABLED;
            tmr.previous = timing_getCur();
        }
    }
}

pub fn timing_timerDisable(tnum: c_uint) {
    unsafe {
        if let Some(tmr) = timers.get_mut(tnum as usize) {
            tmr.enabled = TIMING_DISABLED;
        }
    }
}

fn timing_addTimerUsingInterval(
    callback: *mut c_void,
    data: *mut c_void,
    interval: c_ulong,
    enabled: c_uchar,
) -> c_uint {
    unsafe {
        let mut tv: timeval = zeroed::<timeval>();
        gettimeofday(&mut tv, null_mut());
        timing_cur = tv.tv_sec as c_ulong * 1000000 + tv.tv_usec as c_ulong;
        let last = TIMER_s {
            interval: interval,
            previous: timing_cur,
            enabled,
            callback: callback as *mut TimerCb,
            data,
        };
        timers.push(last);
        timers.len() as c_uint - 1
    }
}
