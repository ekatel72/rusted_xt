#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::{
    cell::RefCell,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::machine::MACHINE_t;

#[derive(Clone, Copy)]
pub struct TimerRequest {
    pub enabled: bool,
    pub id: u32,
}

pub type TimerCallBack = Box<dyn FnMut(&mut MACHINE_t) -> Option<TimerRequest>>;

pub struct TIMER {
    pub interval: u64,
    pub previous: u64,
    pub enabled: bool,
    pub callback: TimerCallBack,
}

pub struct _Timing {
    pub cur: u64,
    pub freq: u64,
    pub timers: Vec<TIMER>,
}

#[derive(Clone)]
pub struct Timing(Rc<RefCell<_Timing>>);
unsafe impl Send for Timing {}
impl Timing {
    pub fn new() -> Timing {
        Timing(Rc::new(RefCell::new(_Timing {
            cur: 0,
            freq: 1000000,
            timers: Vec::new(),
        })))
    }

    pub fn tick(&mut self, machine: &mut MACHINE_t) {
        let mut cloned = self.clone();
        let cur = Timing::getCur();
        let mut requests: Vec<TimerRequest> = Vec::new();
        {
            let mut ref_mut = cloned.0.borrow_mut();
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
        Timing::addTimerUsingInterval(self, callback, (freq as f64 / frequency) as u64, enabled)
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        let freq = self.getFreq();
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.interval = (freq as f64 / frequency) as u64;
        } else {
            panic!("updateIntervalFreq() failed");
        }
    }

    pub fn updateInterval(&mut self, tnum: u32, interval: u64) {
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.interval = interval;
        } else {
            panic!("updateInterval() failed");
        }
    }

    pub fn timerEnable(&mut self, tnum: u32) {
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.enabled = true;
            tmr.previous = Timing::getCur();
        } else {
            panic!("timerEnable() failed");
        }
    }

    pub fn timerDisable(&mut self, tnum: u32) {
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.enabled = false;
        } else {
            panic!("timerDisable() failed");
        }
    }

    pub fn getFreq(&self) -> u64 {
        self.0.borrow().freq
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
        let cur = Timing::getCur();
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.cur = Timing::getCur();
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
