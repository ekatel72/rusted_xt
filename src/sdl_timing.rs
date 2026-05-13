#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::{
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::machine::Machine;
use crate::timing::{_Timing, TIMER, TimerCallBack, TimerRequest};

#[derive(Clone)]
pub struct SdlTiming(Arc<Mutex<_Timing>>);
impl SdlTiming {
    pub fn new() -> SdlTiming {
        SdlTiming(Arc::new(Mutex::new(_Timing {
            cur: 0,
            freq: 1000000,
            timers: Vec::new(),
        })))
    }

    pub fn tick(&mut self, machine: &mut Machine) {
        let mut cloned = self.clone();
        let cur = SdlTiming::getCur();
        let mut requests: Vec<TimerRequest> = Vec::new();
        {
            let mut ref_mut = cloned.0.lock().unwrap();
            ref_mut.cur = cur;
            for tmr in ref_mut.timers.iter_mut() {
                if cur >= (tmr.previous + tmr.interval) {
                    if tmr.enabled {
                        if let Some(res) = tmr.callback.as_mut()(machine) {
                            requests.push(res);
                        }
                        tmr.previous += tmr.interval;
                        if cur > tmr.previous
                            && cur.wrapping_sub(tmr.previous) >= (tmr.interval * 100)
                        {
                            tmr.previous = cur;
                        }
                    }
                }
            }
        }
        for req in requests {
            if req.enabled {
                cloned.timerEnable(req.id);
            } else {
                cloned.timerDisable(req.id);
            }
        }
    }

    pub fn addTimer(&mut self, callback: TimerCallBack, frequency: f64, enabled: bool) -> u32 {
        let freq = self.getFreq();
        SdlTiming::addTimerUsingInterval(self, callback, (freq as f64 / frequency) as u64, enabled)
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        let freq = self.getFreq();
        if let Some(tmr) = self.0.lock().unwrap().timers.get_mut(tnum as usize) {
            tmr.interval = (freq as f64 / frequency) as u64;
        } else {
            panic!("updateIntervalFreq() failed");
        }
    }

    pub fn timerEnable(&mut self, tnum: u32) {
        if let Some(tmr) = self.0.lock().unwrap().timers.get_mut(tnum as usize) {
            tmr.enabled = true;
            tmr.previous = SdlTiming::getCur();
        } else {
            panic!("timerEnable() failed");
        }
    }

    pub fn timerDisable(&mut self, tnum: u32) {
        if let Some(tmr) = self.0.lock().unwrap().timers.get_mut(tnum as usize) {
            tmr.enabled = false;
        } else {
            panic!("timerDisable() failed");
        }
    }

    pub fn getFreq(&self) -> u64 {
        self.0.lock().unwrap().freq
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
        callback: TimerCallBack,
        interval: u64,
        enabled: bool,
    ) -> u32 {
        let cur = SdlTiming::getCur();
        let mut ref_mut = self.0.lock().unwrap();
        ref_mut.cur = SdlTiming::getCur();
        let last = TIMER {
            interval: interval,
            previous: cur,
            enabled,
            callback,
        };
        ref_mut.timers.push(last);
        ref_mut.timers.len() as u32 - 1
    }
}
