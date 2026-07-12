use crate::types::{Timer, TimerCalleeId};

pub struct Timing {
    pub cur: u64,
    pub freq: u64,
    pub timers: Vec<Timer>,
}

impl Timing {
    pub fn new() -> Timing {
        Timing{
            cur: 0,
            freq: 14_310_000,
            timers: Vec::new(),
        }
    }

    pub fn update(&mut self, cycles_delta: u64) -> Vec<TimerCalleeId> {
        let mut callees: Vec<TimerCalleeId> = Vec::new();
        {
            self.cur += cycles_delta; // Update accumulated cycle count
            let cur = self.cur;
            for timer in self.timers.iter_mut() {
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
        let freq = self.freq as f64;
        let hz = timer.interval as f64;
        let interval = (freq / hz) as u64;
        timer.interval = interval;
        timer.hz = hz as u64;
        timer.previous = self.cur;
        self.timers.push(timer);
        self.timers.len() as u32 - 1
    }

    pub fn updateIntervalFreq(&mut self, tnum: u32, frequency: f64) {
        let freq = self.freq;
        if let Some(tmr) = self.timers.get_mut(tnum as usize) {
            tmr.interval = (freq as f64 / frequency) as u64;
            tmr.hz = frequency as u64;
        } else {
            panic!("updateIntervalFreq() failed");
        }
    }

    pub fn updateInterval(&mut self, tnum: u32, interval: u64) {
        if let Some(tmr) = self.timers.get_mut(tnum as usize) {
            tmr.interval = interval;
            tmr.hz = 0;
        } else {
            panic!("updateInterval() failed");
        }
    }

    pub fn timerEnable(&mut self, tnum: u32) {
        let cur = self.cur;
        if let Some(tmr) = self.timers.get_mut(tnum as usize) {
            tmr.enabled = true;
            tmr.previous = cur;
        } else {
            panic!("timerEnable() failed");
        }
    }

    pub fn timerDisable(&mut self, tnum: u32) {
        if let Some(tmr) = self.timers.get_mut(tnum as usize) {
            tmr.enabled = false;
        } else {
            panic!("timerDisable() failed");
        }
    }

    pub fn freq(&self) -> u64 {
        self.freq
    }

    pub fn set_freq(&mut self, freq: u64) {
        self.freq = freq;
        for timer in self.timers.iter_mut() {
            if timer.hz != 0 {
                timer.interval = (freq as f64 / timer.hz as f64) as u64;
            }
        }
    }
}
