use crate::machine::MACHINE_t;
use crate::timing::{TimerCallBack, TimerRequest};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
pub struct _SpeedControl {
    ops: u64,
    instructionsperloop: u32,
    cpuLimitTimer: u32,
    showMIPS: bool,
    goCPU: bool,
}

#[derive(Clone)]
pub struct SpeedControl(Rc<RefCell<_SpeedControl>>);
impl SpeedControl {
    pub fn new() -> SpeedControl {
        SpeedControl(Rc::new(RefCell::new(_SpeedControl {
            ops: 0,
            instructionsperloop: 100,
            cpuLimitTimer: 0,
            showMIPS: false,
            goCPU: true,
        })))
    }

    pub fn optimer(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                let mut ref_mut = cloned.0.borrow_mut();
                ref_mut.ops /= 10000;
                let ops = ref_mut.ops;
                if ref_mut.showMIPS {
                    println!("{}.{} MIPS          \n", ops / 10, ops % 10);
                }
                ref_mut.ops = 0;
                None
            },
        ))
    }

    pub fn cputimer(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                cloned.0.borrow_mut().goCPU = true;
                None
            },
        ))
    }

    pub fn set_speed(&mut self, machine: &mut MACHINE_t) -> bool {
        let mut ref_mut = self.0.borrow_mut();
        let spd = machine.speed();
        if spd > 0.0 {
            ref_mut.instructionsperloop = ((spd * 1000000.0) / 140000.0) as u32;
            println!(
                "[MACHINE] Throttling speed to approximately a {:02} MHz 8088 ({} instructions/sec)\n",
                spd,
                ref_mut.instructionsperloop * 10000
            );
            machine.timing.timerEnable(ref_mut.cpuLimitTimer);
            return true;
        }
        false
    }

    pub fn add_ops(&mut self) {
        let instructionsperloop = self.0.borrow().instructionsperloop;
        self.0.borrow_mut().ops += instructionsperloop as u64;
    }

    pub fn instructionsperloop(&self) -> u32 {
        self.0.borrow().instructionsperloop
    }

    pub fn set_cpuLimitTimer(&mut self, value: u32) {
        self.0.borrow_mut().cpuLimitTimer = value;
    }

    pub fn goCPU(&self) -> bool {
        self.0.borrow().goCPU
    }

    pub fn set_goCPU(&mut self, b: bool) {
        self.0.borrow_mut().goCPU = b;
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.0.borrow_mut().showMIPS = b;
    }
}
