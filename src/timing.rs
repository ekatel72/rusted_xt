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

pub type TimerCallBack = Rc<RefCell<dyn FnMut(&mut MACHINE_t) -> Option<TimerRequest>>>;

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
impl Timing {
    pub fn new() -> Timing {
        Timing(Rc::new(RefCell::new(_Timing {
            cur: 0,
            freq: 1000000,
            timers: Vec::new(),
        })))
    }

    pub fn tick(&mut self, machine: &mut MACHINE_t) {
        let cur = Timing::now();
        let mut requests: Vec<TimerRequest> = Vec::new();
        {
            self.0.borrow_mut().cur = cur;
            let tmr_len = self.0.borrow().timers.len();
            for tmr_idx in 0..tmr_len {
                let (previous, interval, enabled) = {
                    let ref_ = self.0.borrow();
                    let previous = ref_.timers.get(tmr_idx).unwrap().previous;
                    let interval = ref_.timers.get(tmr_idx).unwrap().interval;
                    let enabled = ref_.timers.get(tmr_idx).unwrap().enabled;
                    (previous, interval, enabled)
                };
                if cur >= (previous + interval) {
                    if enabled {
                        let cb = self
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

                        let mut ref_mut = self.0.borrow_mut();
                        ref_mut.timers.get_mut(tmr_idx).unwrap().previous = previous + interval;
                        let previous = previous + interval;
                        if cur > previous && cur.wrapping_sub(previous) >= (interval * 100) {
                            ref_mut.timers.get_mut(tmr_idx).unwrap().previous = cur;
                        }
                    }
                }
            }
        }
        for req in requests {
            if req.enabled {
                self.timerEnable(req.id);
            } else {
                self.timerDisable(req.id);
            }
        }
    }

    pub fn addTimer(&mut self, callback: TimerCallBack, frequency: f64, enabled: bool) -> u32 {
        let freq = self.0.borrow().freq;
        self.addTimerUsingInterval(callback, (freq as f64 / frequency) as u64, enabled)
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        let freq = self.0.borrow().freq;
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
            tmr.previous = Timing::now();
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
        let cur = Timing::now();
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
}
