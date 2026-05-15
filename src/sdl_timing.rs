#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::{
    cell::RefCell,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::machine::MACHINE_t;
use crate::timing::{TIMER, TimerCallBack, TimerRequest};

pub struct _SdlTiming {
    pub cur: u64,
    pub freq: u64,
    pub timers: Vec<TIMER>,
    pub next_job_ids: Vec<usize>,
}

#[derive(Clone)]
pub struct SdlTiming(Rc<RefCell<_SdlTiming>>);
impl SdlTiming {
    pub fn new() -> SdlTiming {
        SdlTiming(Rc::new(RefCell::new(_SdlTiming {
            cur: 0,
            freq: 1000000,
            timers: Vec::new(),
            next_job_ids: Vec::new(),
        })))
    }

    pub fn update(&mut self) -> bool {
        let mut cloned = self.clone();
        let cur = SdlTiming::now();
        {
            cloned.set_cur(cur);
            let tmr_len = cloned.0.borrow_mut().timers.len();
            for tmr_idx in 0..tmr_len {
                let previous = cloned.previous(tmr_idx);
                let interval = cloned.interval(tmr_idx);
                let enabled = cloned.enabled(tmr_idx);
                if cur >= (previous + interval) {
                    if enabled {
                        self.0.borrow_mut().next_job_ids.push(tmr_idx);
                        cloned.set_previous(tmr_idx, previous + interval);
                        let previous = previous + interval;
                        if cur > previous && cur.wrapping_sub(previous) >= (interval * 100) {
                            cloned.set_previous(tmr_idx, cur);
                        }
                    }
                }
            }
        }
        self.0.borrow().next_job_ids.len() > 0
    }

    pub fn run_callbacks(&mut self, machine: &mut MACHINE_t) {
        let mut cloned = self.clone();
        let mut requests: Vec<TimerRequest> = Vec::new();
        {
            let job_ids = self.0.borrow().next_job_ids.clone();
            for tmr_idx in job_ids {
                let cb = cloned
                    .0
                    .borrow_mut()
                    .timers
                    .get_mut(tmr_idx)
                    .unwrap()
                    .callback
                    .clone();
                if let Some(res) = cb.borrow_mut()(machine) {
                    requests.push(res);
                }
            }
        }
        self.0.borrow_mut().next_job_ids.clear();
        for req in requests {
            if req.enabled {
                cloned.timerEnable(req.id);
            } else {
                cloned.timerDisable(req.id);
            }
        }
    }

    pub fn addTimer(&mut self, callback: TimerCallBack, frequency: f64, enabled: bool) -> u32 {
        let freq = self.freq();
        SdlTiming::addTimerUsingInterval(self, callback, (freq as f64 / frequency) as u64, enabled)
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        let freq = self.freq();
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.interval = (freq as f64 / frequency) as u64;
        } else {
            panic!("updateIntervalFreq() failed");
        }
    }

    pub fn timerEnable(&mut self, tnum: u32) {
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.enabled = true;
            tmr.previous = SdlTiming::now();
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

    pub fn now() -> u64 {
        let now = SystemTime::now();
        let dur = now
            .duration_since(UNIX_EPOCH)
            .expect("SystemTime before UNIX EPOCH!");

        dur.as_secs() * 1000000 + dur.subsec_micros() as u64
    }

    pub fn freq(&self) -> u64 {
        self.0.borrow().freq
    }

    fn addTimerUsingInterval(
        &mut self,
        callback: TimerCallBack,
        interval: u64,
        enabled: bool,
    ) -> u32 {
        let cur = SdlTiming::now();
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.cur = cur;
        let last = TIMER {
            interval: interval,
            previous: cur,
            enabled,
            callback,
        };
        ref_mut.timers.push(last);
        ref_mut.timers.len() as u32 - 1
    }

    fn enabled(&self, idx: usize) -> bool {
        self.0.borrow().timers.get(idx).unwrap().enabled
    }
    fn previous(&self, idx: usize) -> u64 {
        self.0.borrow().timers.get(idx).unwrap().previous
    }
    fn interval(&self, idx: usize) -> u64 {
        self.0.borrow().timers.get(idx).unwrap().interval
    }
    fn set_cur(&mut self, val: u64) {
        self.0.borrow_mut().cur = val;
    }
    fn set_previous(&mut self, idx: usize, val: u64) {
        self.0.borrow_mut().timers.get_mut(idx).unwrap().previous = val;
    }
}
