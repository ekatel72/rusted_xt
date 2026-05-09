#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::time::{SystemTime, UNIX_EPOCH};

pub struct TIMER {
    interval: u64,
    previous: u64,
    enabled: bool,
    callback: Box<dyn FnMut()>,
}

pub struct Timing {
    cur: u64,
    freq: u64,
    timers: Vec<TIMER>,
}

impl Timing {
    pub fn new() -> Timing {
        Timing {
            cur: 0,
            freq: 0,
            timers: Vec::new(),
        }
    }

    pub fn init(&mut self) {
        self.freq = 1000000;
    }

    pub fn tick(&mut self) {
        self.cur = Timing::getCur();
        for tmr in self.timers.iter_mut() {
            if self.cur >= (tmr.previous + tmr.interval) {
                if tmr.enabled {
                    tmr.callback.as_mut()();
                    tmr.previous += tmr.interval;
                    if self.cur > tmr.previous
                        && self.cur.wrapping_sub(tmr.previous) >= (tmr.interval * 100)
                    {
                        tmr.previous = self.cur;
                    }
                }
            }
        }
    }

    pub fn addTimer(&mut self, callback: Box<dyn FnMut()>, frequency: f64, enabled: bool) -> u32 {
        Timing::addTimerUsingInterval(
            self,
            callback,
            (self.freq as f64 / frequency) as u64,
            enabled,
        )
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        if let Some(tmr) = (&mut self.timers).get_mut(tnum as usize) {
            tmr.interval = (self.freq as f64 / frequency) as u64;
        } else {
            panic!("updateIntervalFreq() failed");
        }
    }

    pub fn updateInterval(&mut self, tnum: u32, interval: u64) {
        if let Some(tmr) = (&mut self.timers).get_mut(tnum as usize) {
            tmr.interval = interval;
        } else {
            panic!("updateInterval() failed");
        }
    }

    pub fn timerEnable(&mut self, tnum: u32) {
        if let Some(tmr) = (&mut self.timers).get_mut(tnum as usize) {
            tmr.enabled = true;
            tmr.previous = Timing::getCur();
        } else {
            panic!("timerEnable() failed");
        }
    }

    pub fn timerDisable(&mut self, tnum: u32) {
        if let Some(tmr) = (&mut self.timers).get_mut(tnum as usize) {
            tmr.enabled = false;
        } else {
            panic!("timerDisable() failed");
        }
    }

    pub fn getFreq(&self) -> u64 {
        self.freq
    }

    pub fn getCur() -> u64 {
        let now = SystemTime::now();
        let dur = now
            .duration_since(UNIX_EPOCH)
            .expect("SystemTime before UNIX EPOCH!");

        dur.as_secs() * 1000000 + dur.subsec_micros() as u64
    }

    fn addTimerUsingInterval(
        &mut self,
        callback: Box<dyn FnMut()>,
        interval: u64,
        enabled: bool,
    ) -> u32 {
        self.cur = Timing::getCur();
        let last = TIMER {
            interval: interval,
            previous: self.cur,
            enabled,
            callback,
        };
        self.timers.push(last);
        self.timers.len() as u32 - 1
    }
}
