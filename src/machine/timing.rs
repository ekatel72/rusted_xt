use std::{cell::RefCell, rc::Rc};

use crate::types::{Timer, TimerCalleeId};

pub struct _Timing {
    pub cur: u64,
    pub freq: u64,
    pub timers: Vec<Timer>,
}

#[derive(Clone)]
pub struct Timing(Rc<RefCell<_Timing>>);
impl Timing {
    pub fn new() -> Timing {
        Timing(Rc::new(RefCell::new(_Timing {
            cur: 0,
            freq: 14_310_000,
            timers: Vec::new(),
        })))
    }

    pub fn update(&mut self, cycles_delta: u64) -> Vec<TimerCalleeId> {
        let mut callees: Vec<TimerCalleeId> = Vec::new();
        {
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.cur += cycles_delta; // Update accumulated cycle count
            let cur = ref_mut.cur;
            for timer in ref_mut.timers.iter_mut() {
                if !timer.enabled {
                    continue;
                }
                while cur >= timer.previous + timer.interval {
                    callees.push(timer.callee_id.clone());
                    timer.previous += timer.interval;
                }
                // Catch up if lagging significantly
                if cur > timer.previous && (cur - timer.previous) >= timer.interval * 100 {
                    timer.previous = cur;
                }
            }
        }
        callees
    }

    pub fn addTimer(&mut self, mut timer: Timer) -> u32 {
        let freq = self.0.borrow().freq as f64;
        let hz = timer.interval as f64;
        let interval = (freq / hz) as u64;
        timer.interval = interval;
        timer.hz = hz as u64;
        let mut ref_mut = self.0.borrow_mut();
        timer.previous = ref_mut.cur;
        ref_mut.timers.push(timer);
        ref_mut.timers.len() as u32 - 1
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        let freq = self.0.borrow().freq;
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.interval = (freq as f64 / frequency) as u64;
            tmr.hz = frequency as u64;
        } else {
            panic!("updateIntervalFreq() failed");
        }
    }

    pub fn updateInterval(&mut self, tnum: u32, interval: u64) {
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.interval = interval;
            tmr.hz = 0;
        } else {
            panic!("updateInterval() failed");
        }
    }

    pub fn timerEnable(&mut self, tnum: u32) {
        let cur = self.0.borrow().cur;
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.enabled = true;
            tmr.previous = cur;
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

    pub fn freq(&self) -> u64 {
        self.0.borrow().freq
    }

    pub fn set_freq(&mut self, freq: u64) {
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.freq = freq;
        for timer in ref_mut.timers.iter_mut() {
            if timer.hz != 0 {
                timer.interval = (freq as f64 / timer.hz as f64) as u64;
            }
        }
    }
}
