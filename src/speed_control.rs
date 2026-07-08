use crate::machine::Timing;
use crate::types::{Timer, TimerCalleeId};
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

    pub fn set_speed(&mut self, speed: f64) -> bool {
        if speed > 0.0 {
            self.max_cycles_per_sec = (speed * 1_000_000.0) as u64;
            self.cycles_per_loop = self.max_cycles_per_sec / 140;
            println!(
                "[MACHINE] Throttling speed to approximately a {:02} MHz 8088 ({} instructions/sec)\n",
                speed, self.max_cycles_per_sec
            );
            return true;
        }
        false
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
