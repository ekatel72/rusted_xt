use crate::machine::Timing;
use crate::types::{Timer, TimerCalleeId};

pub struct SpeedControl {
    ops: u64,
    instructionsperloop: u32,
    cpuLimitTimer: u32,
    showMIPS: bool,
    goCPU: bool,
}

impl SpeedControl {
    pub fn new() -> SpeedControl {
        SpeedControl {
            ops: 0,
            instructionsperloop: 100,
            cpuLimitTimer: 0,
            showMIPS: false,
            goCPU: true,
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
        let timer = Timer {
            interval: 10000,
            previous: 0,
            callee_id: TimerCalleeId::SpeedControlCpuTimer,
            enabled: false,
        };
        let cpuLimitTimer = timing.addTimer(timer);
        self.set_cpuLimitTimer(cpuLimitTimer);
    }

    pub fn optimer(&mut self) {
        self.ops /= 10000;
        let ops = self.ops;
        if self.showMIPS {
            println!("{}.{} MIPS          \n", ops / 10, ops % 10);
        }
        self.ops = 0;
    }

    pub fn cputimer(&mut self) {
        self.goCPU = true;
    }

    pub fn set_speed(&mut self, speed: f64) -> (bool, Option<u32>) {
        if speed > 0.0 {
            self.instructionsperloop = ((speed * 1000000.0) / 140000.0) as u32;
            println!(
                "[MACHINE] Throttling speed to approximately a {:02} MHz 8088 ({} instructions/sec)\n",
                speed,
                self.instructionsperloop * 10000
            );
            let timer = Some(self.cpuLimitTimer);
            return (true, timer);
        }
        (false, None)
    }

    pub fn add_ops(&mut self) {
        let instructionsperloop = self.instructionsperloop;
        self.ops += instructionsperloop as u64;
    }

    pub fn instructionsperloop(&self) -> u32 {
        self.instructionsperloop
    }

    pub fn set_cpuLimitTimer(&mut self, value: u32) {
        self.cpuLimitTimer = value;
    }

    pub fn goCPU(&self) -> bool {
        self.goCPU
    }

    pub fn set_goCPU(&mut self, b: bool) {
        self.goCPU = b;
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.showMIPS = b;
    }
}
