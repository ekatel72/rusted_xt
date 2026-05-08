#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::time::{SystemTime, UNIX_EPOCH};

pub const TIMING_ENABLED: bool = true;
pub const TIMING_DISABLED: bool = false;

pub struct TIMER {
    pub interval: u64,
    pub previous: u64,
    pub enabled: bool,
    pub callback: Box<dyn FnMut()>,
}

pub struct Timing {
    pub cur: u64,
    pub freq: u64,
    pub timers: Vec<TIMER>,
}

impl Timing {
    pub fn new() -> Timing {
        Timing {
            cur: 0,
            freq: 0,
            timers: Vec::new(),
        }
    }

    pub fn init(timing: *mut Timing) {
        unsafe {
            (*timing).freq = 1000000;
        }
    }

    pub fn tick(timing: *mut Timing) {
        unsafe {
            (*timing).cur = Timing::getCur();
            for tmr in (*timing).timers.iter_mut() {
                if (*timing).cur >= (tmr.previous + tmr.interval) {
                    if tmr.enabled != TIMING_DISABLED {
                        tmr.callback.as_mut()();
                        tmr.previous += tmr.interval;
                        if (*timing).cur > tmr.previous
                            && (*timing).cur.wrapping_sub(tmr.previous) >= (tmr.interval * 100)
                        {
                            tmr.previous = (*timing).cur;
                        }
                    }
                }
            }
        }
    }

    pub fn addTimer(
        timing: *mut Timing,
        callback: Box<dyn FnMut()>,
        frequency: f64,
        enabled: bool,
    ) -> u32 {
        unsafe {
            Timing::addTimerUsingInterval(
                timing,
                callback,
                ((*timing).freq as f64 / frequency) as u64,
                enabled,
            )
        }
    }

    pub fn updateIntervalFreq(timing: *mut Timing, tnum: u32, frequency: f64) {
        unsafe {
            if let Some(tmr) = (&mut (*timing).timers).get_mut(tnum as usize) {
                tmr.interval = ((*timing).freq as f64 / frequency) as u64;
            } else {
                panic!("updateIntervalFreq() failed");
            }
        }
    }

    pub fn updateInterval(timing: *mut Timing, tnum: u32, interval: u64) {
        unsafe {
            if let Some(tmr) = (&mut (*timing).timers).get_mut(tnum as usize) {
                tmr.interval = interval;
            } else {
                panic!("updateInterval() failed");
            }
        }
    }

    pub fn timerEnable(timing: *mut Timing, tnum: u32) {
        unsafe {
            if let Some(tmr) = (&mut (*timing).timers).get_mut(tnum as usize) {
                tmr.enabled = TIMING_ENABLED;
                tmr.previous = Timing::getCur();
            } else {
                panic!("timerEnable() failed");
            }
        }
    }

    pub fn timerDisable(timing: *mut Timing, tnum: u32) {
        unsafe {
            if let Some(tmr) = (&mut (*timing).timers).get_mut(tnum as usize) {
                tmr.enabled = TIMING_DISABLED;
            } else {
                panic!("timerDisable() failed");
            }
        }
    }

    pub fn getFreq(timing: *mut Timing) -> u64 {
        unsafe { (*timing).freq }
    }

    pub fn getCur() -> u64 {
        let now = SystemTime::now();
        let dur = now
            .duration_since(UNIX_EPOCH)
            .expect("SystemTime before UNIX EPOCH!");

        dur.as_secs() * 1000000 + dur.subsec_micros() as u64
    }

    fn addTimerUsingInterval(
        timing: *mut Timing,
        callback: Box<dyn FnMut()>,
        interval: u64,
        enabled: bool,
    ) -> u32 {
        unsafe {
            (*timing).cur = Timing::getCur();
            let last = TIMER {
                interval: interval,
                previous: (*timing).cur,
                enabled,
                callback,
            };
            (*timing).timers.push(last);
            (*timing).timers.len() as u32 - 1
        }
    }
}
