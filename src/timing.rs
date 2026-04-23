#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::types::{gettimeofday, realloc, timeval};

use core::ffi::{c_double, c_int, c_uchar, c_uint, c_ulong, c_void};
use core::mem::{size_of, transmute, zeroed};
use core::ptr::null_mut;
use core::slice::from_raw_parts_mut;

pub const TIMING_ENABLED: c_uchar = 1;
pub const TIMING_DISABLED: c_uchar = 0;
pub const TIMING_ERROR: c_uint = 4294967295;

pub type TimerCb = unsafe extern "C" fn(arg1: *mut c_void);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct TIMER_s {
    pub interval: c_ulong,
    pub previous: c_ulong,
    pub enabled: c_uchar,
    pub callback: *mut TimerCb,
    pub data: *mut c_void,
}
pub type TIMER = TIMER_s;

#[unsafe(no_mangle)]
pub static mut timing_cur: c_ulong = 0;
#[unsafe(no_mangle)]
pub static mut timing_freq: c_ulong = 0;
#[unsafe(no_mangle)]
pub static mut timers: *mut TIMER = null_mut();
#[unsafe(no_mangle)]
pub static mut timers_count: c_uint = 0;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_init() -> c_int {
    unsafe {
        timing_freq = 1000000;
        0
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn timing_addTimerUsingInterval(
    callback: *mut c_void,
    data: *mut c_void,
    interval: c_ulong,
    enabled: c_uchar,
) -> c_uint {
    unsafe {
        let mut tv: timeval = zeroed::<timeval>();
        gettimeofday(&mut tv, null_mut());
        timing_cur = tv.tv_sec as c_ulong * 1000000 + tv.tv_usec as c_ulong;
        let size = size_of::<TIMER>() as c_ulong * (timers_count as c_ulong + 1);
        let temp = realloc(timers as *mut c_void, size) as *mut TIMER_s;
        if temp.is_null() {
            return TIMING_ERROR; //NULL;
        }
        timers = temp;
        let tmrs: &mut [TIMER] = from_raw_parts_mut(timers, timers_count as usize + 1);
        let last = tmrs.iter_mut().last().unwrap();
        last.previous = timing_cur;
        last.interval = interval;
        last.callback = callback as *mut TimerCb;
        last.data = data;
        last.enabled = enabled;

        let ret = timers_count;
        timers_count += 1;

        return ret;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_loop() {
    unsafe {
        let mut tv: timeval = zeroed::<timeval>();
        gettimeofday(&mut tv, null_mut());
        timing_cur = tv.tv_sec as c_ulong * 1000000 + tv.tv_usec as c_ulong;
        let tmrs: &mut [TIMER_s] = from_raw_parts_mut(timers, timers_count as usize);
        for tmr in tmrs.into_iter() {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_addTimer(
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_updateIntervalFreq(tnum: c_uint, frequency: c_double) {
    unsafe {
        if tnum >= timers_count {
            return;
        }
        let tmrs: &mut [TIMER] = from_raw_parts_mut(timers, timers_count as usize);
        let tmr = tmrs.get_mut(tnum as usize).unwrap();
        tmr.interval = (timing_freq as c_double / frequency) as c_ulong;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_updateInterval(tnum: c_uint, interval: c_ulong) {
    unsafe {
        if tnum >= timers_count {
            return;
        }
        let tmrs: &mut [TIMER] = from_raw_parts_mut(timers, timers_count as usize);
        let tmr = tmrs.get_mut(tnum as usize).unwrap();
        tmr.interval = interval;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_speedTest() {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_timerEnable(tnum: c_uint) {
    unsafe {
        if tnum >= timers_count {
            return;
        }
        let tmrs: &mut [TIMER] = from_raw_parts_mut(timers, timers_count as usize);
        let tmr = tmrs.get_mut(tnum as usize).unwrap();
        tmr.enabled = TIMING_ENABLED;
        tmr.previous = timing_getCur();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timing_timerDisable(tnum: c_uint) {
    unsafe {
        if tnum >= timers_count {
            return;
        }
        let tmrs: &mut [TIMER] = from_raw_parts_mut(timers, timers_count as usize);
        let tmr = tmrs.get_mut(tnum as usize).unwrap();
        tmr.enabled = TIMING_DISABLED;
    }
}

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
