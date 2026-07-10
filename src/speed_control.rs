use crate::machine::Timing;
use crate::types::{DEFAULT_SPEED, Timer, TimerCalleeId};
use std::u64;

pub struct SpeedControl {
    ops: u64,
    cycles_per_loop: u64,
    max_cycles_per_sec: u64,
    showMIPS: bool,
}

impl SpeedControl {
    pub fn new() -> SpeedControl {
        SpeedControl {
            ops: 0,
            cycles_per_loop: u64::MAX,
            max_cycles_per_sec: 0,
            showMIPS: false,
        }
    }

    pub fn init(&mut self, timing: &mut Timing) {
        let timer = Timer {
            interval: 10,
            previous: 0,
            callee_id: TimerCalleeId::SpeedControlOpTimer,
            enabled: true,
            hz: 0,
        };
        timing.addTimer(timer);
    }

    pub fn optimer(&mut self) {
        self.ops /= 10000;
        let ops = self.ops;
        if self.showMIPS {
            println!("{}.{} MIPS          \n", ops / 10, ops % 10);
        }
        self.ops = 0;
    }

    pub fn set_speed(&mut self, speed: f64, timing: &mut Timing) {
        let speed = if speed < 4.0 || speed > 100.0 {
            log::warn!("Invalid speed feeded: {}", speed);
            DEFAULT_SPEED
        } else {
            speed
        };
        self.max_cycles_per_sec = (speed * 1_000_000.0) as u64;
        self.cycles_per_loop = self.max_cycles_per_sec / 140;
        timing.set_freq(self.max_cycles_per_sec);
        println!(
            "[MACHINE] Throttling speed to approximately a {:02} MHz 8088 ({} instructions/sec)\n",
            speed, self.max_cycles_per_sec
        );
    }

    pub fn add_ops(&mut self, instructions: u64) {
        self.ops += instructions;
    }

    pub fn cycles_per_loop(&self) -> u64 {
        if self.max_cycles_per_sec == 0 {
            u64::MAX
        } else {
            self.cycles_per_loop
        }
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.showMIPS = b;
    }
}
