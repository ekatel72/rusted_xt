use super::{cpu::Cpu, data_bus::DataBus};
use crate::speed_control::SpeedControl;
use std::sync::{Arc, Mutex};

pub const MACHINE_MEM_RAM: u8 = 0;
pub const MACHINE_MEM_ROM: u8 = 1;
pub const MACHINE_ROM_REQUIRED: u8 = 1;
pub const MACHINE_ROM_ISNOTROM: u8 = 2;
pub const MACHINE_HW_OPL: u64 = 1;
pub const MACHINE_HW_BLASTER: u64 = 2;
pub const MACHINE_HW_UART0_NONE: u64 = 4;
pub const MACHINE_HW_UART0_MOUSE: u64 = 8;
pub const MACHINE_HW_UART1_NONE: u64 = 32;
pub const MACHINE_HW_UART1_MOUSE: u64 = 64;
pub const MACHINE_HW_RTC: u64 = 256;
pub const MACHINE_HW_DISK_HLE: u64 = 512;
pub const MACHINE_HW_SKIP_OPL: u64 = 0x8000000000000000;
pub const MACHINE_HW_SKIP_BLASTER: u64 = 0x4000000000000000;
pub const MACHINE_HW_SKIP_UART0: u64 = 0x2000000000000000;
pub const MACHINE_HW_SKIP_UART1: u64 = 0x1000000000000000;
pub const MACHINE_HW_SKIP_RTC: u64 = 0x0400000000000000;

#[derive(Debug, Clone)]
pub(crate) struct MACHINEMEM_t<'a> {
    pub memtype: u8,
    pub start: u32,
    pub size: u32,
    pub required: u8,
    pub filename: &'a str,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct MACHINEDEF_t {
    pub speed: f64,
    pub hwflags: u64,
}

pub struct _Machine {
    pub databus: DataBus,
    pub spd_ctrl: SpeedControl,
    pub cpu: Cpu,
    pub hwflags: u64,
    pub speed: f64,
}

#[derive(Clone)]
pub struct Machine(pub(crate) Arc<Mutex<_Machine>>);
unsafe impl Send for Machine {}
impl Machine {
    pub fn new() -> Machine {
        Machine(Arc::new(Mutex::new(_Machine {
            databus: DataBus::new(),
            spd_ctrl: SpeedControl::new(),
            cpu: Cpu::new(),
            hwflags: 0,
            speed: 0.0,
        })))
    }

    pub fn init(&mut self) {
        let mut ref_mut = self.0.lock().unwrap();
        //description: "Generic XT clone with VGA, speed unlimited",
        let def = MACHINEDEF_t {
            speed: -1.0,
            hwflags: MACHINE_HW_BLASTER
                | MACHINE_HW_UART1_MOUSE
                | MACHINE_HW_DISK_HLE
                | MACHINE_HW_RTC,
        };
        ref_mut.set_hwflags_or(def.hwflags);

        let speed = ref_mut.speed();
        if speed == 0.0 {
            ref_mut.set_speed(def.speed);
        } else if speed < 0.0 {
            ref_mut.set_speed(-1.0);
        }
        ref_mut.cpu.reset();
        let hwflags = ref_mut.hwflags;
        ref_mut.databus.init(hwflags);
    }
}
