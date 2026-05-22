#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::{cell::RefCell, rc::Rc};

use crate::{
    machine::MACHINE_t,
    modules::{audio::sdlaudio::SdlAudio, video::sdlconsole::SdlConsole},
    rtc::now_us_from_epoch,
    types::{Timer, TimerCalleeId, TimerRequest},
};

pub struct _SdlTiming {
    pub cur: u64,
    pub freq: u64,
    pub timers: Vec<Timer>,
}

#[derive(Clone)]
pub struct SdlTiming(Rc<RefCell<_SdlTiming>>);
impl SdlTiming {
    pub fn new() -> SdlTiming {
        SdlTiming(Rc::new(RefCell::new(_SdlTiming {
            cur: 0,
            freq: 1000000,
            timers: Vec::new(),
        })))
    }

    pub fn update(&mut self) -> Vec<TimerCalleeId> {
        let cur = now_us_from_epoch();
        let mut callees: Vec<TimerCalleeId> = Vec::new();
        self.0.borrow_mut().cur = cur;
        let tmr_len = self.0.borrow().timers.len();
        for tmr_idx in 0..tmr_len {
            let (previous, interval, enabled, callee_id) = {
                let ref_ = self.0.borrow();
                let previous = ref_.timers.get(tmr_idx).unwrap().previous;
                let interval = ref_.timers.get(tmr_idx).unwrap().interval;
                let enabled = ref_.timers.get(tmr_idx).unwrap().enabled;
                let callee_id = ref_.timers.get(tmr_idx).unwrap().callee_id.clone();
                (previous, interval, enabled, callee_id)
            };
            if cur >= (previous + interval) {
                if enabled {
                    let mut ref_mut = self.0.borrow_mut();
                    callees.push(callee_id);
                    ref_mut.timers.get_mut(tmr_idx).unwrap().previous = previous + interval;
                    let previous = previous + interval;
                    if cur > previous && cur.wrapping_sub(previous) >= (interval * 100) {
                        ref_mut.timers.get_mut(tmr_idx).unwrap().previous = cur;
                    }
                }
            }
        }
        callees
    }

    pub fn addTimer(&mut self, mut timer: Timer) -> u32 {
        let freq = self.0.borrow().freq as f64;
        let interval = (freq / timer.interval as f64) as u64;
        timer.interval = interval;
        let cur = now_us_from_epoch();
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.cur = cur;
        timer.previous = cur;
        ref_mut.timers.push(timer);
        ref_mut.timers.len() as u32 - 1
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        let freq = self.0.borrow().freq;
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.interval = (freq as f64 / frequency) as u64;
        } else {
            panic!("updateIntervalFreq() failed");
        }
    }

    pub fn tick(
        &mut self,
        callees: Vec<TimerCalleeId>,
        machine: &mut MACHINE_t,
        console: &mut SdlConsole,
        audio: &mut SdlAudio,
    ) {
        if callees.is_empty() {
            return;
        }
        for callee in callees {
            let req: Option<TimerRequest> = match callee {
                TimerCalleeId::SdlConsole => {
                    console.tick();
                    None
                }
                TimerCalleeId::SdlAudio => {
                    audio.tick(machine);
                    None
                }
                _ => None,
            };
            if let Some(req) = req {
                if req.enabled {
                    self.timerEnable(req.id);
                } else {
                    self.timerDisable(req.id);
                }
            }
        }
    }

    pub fn timerEnable(&mut self, tnum: u32) {
        if let Some(tmr) = self.0.borrow_mut().timers.get_mut(tnum as usize) {
            tmr.enabled = true;
            tmr.previous = now_us_from_epoch();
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
}
