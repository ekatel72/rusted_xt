#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{
    i8237::I8237A, i8255::I8255, pic8259::Pic8259A, pit8253::Pit8253, uart::Uart,
};
use crate::cpu::instruction_set::cpu_reset;
use crate::cpu::types::CPU_t;
use crate::modules::audio::pcspeaker::PcSpeaker;
use crate::modules::disk::biosdisk::BiosDisk;
use crate::modules::input::mouse::MOUSE;
use crate::modules::{audio::blaster::Blaster, audio::nukedopl::Opl3, video::vga::Vga};
use crate::rtc::rtc_init;
use crate::speed_control::SpeedControl;
use crate::timing::Timing;
use crate::types::{KEYSTATE_t, Timer, TimerCalleeId};
use core::ptr::null_mut;
use std::fs;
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
pub struct MACHINEMEM_t<'a> {
    pub memtype: u8,
    pub start: u32,
    pub size: u32,
    pub required: u8,
    pub filename: &'a str,
}

#[derive(Debug, Copy, Clone)]
pub struct MACHINEDEF_t {
    pub speed: f64,
    pub hwflags: u64,
}

pub struct MACHINE_t {
    pub mixOPL: u8,
    pub mixBlaster: u8,
    pub hwflags: u64,
    pub baudrate: u32,
    pub speed: f64,
    pub memory: Vec<Vec<u8>>,
    pub CPU: CPU_t,
    pub pic8259: Pic8259A,
    pub pit8253: Pit8253,
    pub i8237: I8237A,
    pub i8255: I8255,
    pub uart: [Uart; 2usize],
    pub OPL3: Opl3,
    pub blaster: Blaster,
    pub pcspeaker: PcSpeaker,
    pub KeyState: KEYSTATE_t,
    pub bios_disk: BiosDisk,
    pub mouse: MOUSE,
    pub timing: Timing,
    pub spd_ctrl: SpeedControl,
    pub vga: Vga,
}

#[derive(Clone)]
pub struct Machine(pub(crate) Arc<Mutex<MACHINE_t>>);
unsafe impl Send for Machine {}
impl Machine {
    pub fn new() -> Machine {
        Machine(Arc::new(Mutex::new(MACHINE_t {
            mixOPL: 0,
            mixBlaster: 0,
            hwflags: 0,
            baudrate: 0,
            speed: 0.0,
            memory: Vec::new(),
            CPU: CPU_t::new(),
            pic8259: Pic8259A::new(),
            pit8253: Pit8253::new(),
            i8237: I8237A::new(),
            i8255: I8255::new(),
            uart: [Uart::new(), Uart::new()],
            OPL3: Opl3::new(),
            blaster: Blaster::new(),
            pcspeaker: PcSpeaker::new(),
            KeyState: KEYSTATE_t::new(),
            bios_disk: BiosDisk::new(),
            mouse: MOUSE::new(),
            timing: Timing::new(),
            spd_ctrl: SpeedControl::new(),
            vga: Vga::new(),
        })))
    }

    pub fn init(&mut self) {
        //description: "Generic XT clone with VGA, speed unlimited",
        let def = MACHINEDEF_t {
            speed: -1.0,
            hwflags: MACHINE_HW_BLASTER
                | MACHINE_HW_UART1_MOUSE
                | MACHINE_HW_DISK_HLE
                | MACHINE_HW_RTC,
        };
        let arr = [
            MACHINEMEM_t {
                memtype: MACHINE_MEM_RAM,
                start: 0x00000,
                size: 0xA0000,
                required: MACHINE_ROM_ISNOTROM,
                filename: "",
            },
            MACHINEMEM_t {
                memtype: MACHINE_MEM_ROM,
                start: 0xD0000,
                size: 0x02000,
                required: MACHINE_ROM_REQUIRED,
                filename: "roms/disk/ide_xt.bin",
            },
            MACHINEMEM_t {
                memtype: MACHINE_MEM_ROM,
                start: 0xFE000,
                size: 0x02000,
                required: MACHINE_ROM_REQUIRED,
                filename: "roms/machine/generic_xt/pcxtbios.bin",
            },
        ];
        //Initialize machine memory map
        for mem in arr.iter() {
            let mut temp: Vec<u8> = vec![0; mem.size as usize];
            if mem.memtype == MACHINE_MEM_RAM {
                self.0.lock().unwrap().CPU.memmap.register_memories(
                    mem.start,
                    mem.size,
                    temp.as_mut_ptr(),
                    temp.as_mut_ptr(),
                );
            } else if mem.memtype == MACHINE_MEM_ROM {
                if let Ok(buf) = fs::read(mem.filename) {
                    if buf.len() != mem.size as usize {
                        panic!("Mismatch! readed size:{} memsize: {}", buf.len(), mem.size);
                    }
                    temp = buf;
                } else if mem.required == MACHINE_ROM_REQUIRED {
                    panic!("Reading ROM failed");
                }
                self.0.lock().unwrap().CPU.memmap.register_memories(
                    mem.start,
                    mem.size,
                    temp.as_mut_ptr(),
                    null_mut(),
                );
            }
            self.0.lock().unwrap().memory.push(temp);
        }

        self.0.lock().unwrap().set_hwflags_or(def.hwflags);

        let speed = self.0.lock().unwrap().speed();
        if speed == 0.0 {
            self.0.lock().unwrap().set_speed(def.speed);
        } else if speed < 0.0 {
            self.0.lock().unwrap().set_speed(-1.0);
        }
        self.init_generic_xt();
    }

    fn init_generic_xt(&mut self) {
        let cpu: *mut CPU_t = self.0.lock().unwrap().cpu_ptr();
        let hwflags = self.0.lock().unwrap().hwflags;
        let mut timing = self.timing_clone();
        let mut vga = self.0.lock().unwrap().vga.clone();
        cpu_reset(cpu);
        self.0.lock().unwrap().pic8259.init(cpu);
        self.0.lock().unwrap().pit8253.init(cpu, timing.clone());
        self.0.lock().unwrap().i8237.init(cpu);
        self.0.lock().unwrap().i8255.init(cpu, timing.clone());
        self.0.lock().unwrap().pcspeaker.init(timing.clone());

        //check machine HW flags and init devices accordingly
        if (hwflags & MACHINE_HW_BLASTER) != 0 && (hwflags & MACHINE_HW_SKIP_BLASTER) == 0 {
            self.0
                .lock()
                .unwrap()
                .blaster
                .init(cpu, timing.clone(), 0x220, 1, 5);
            self.0.lock().unwrap().OPL3.init(cpu);
            self.0.lock().unwrap().mixBlaster = 1;
            self.0.lock().unwrap().mixOPL = 1;
        } else if (hwflags & MACHINE_HW_OPL) != 0 && (hwflags & MACHINE_HW_SKIP_OPL) == 0 {
            //else if because some games won't detect an SB without seeing the OPL, so if SB enabled then OPL already is
            self.0.lock().unwrap().OPL3.init(cpu);
            self.0.lock().unwrap().mixOPL = 1;
        }
        if (hwflags & MACHINE_HW_RTC) != 0 && (hwflags & MACHINE_HW_SKIP_RTC) == 0 {
            rtc_init(cpu);
        }

        let mut mouse = self.mouse_clone();
        if (hwflags & MACHINE_HW_UART0_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0 {
            self.0.lock().unwrap().uart[0].init(cpu, 0x3F8, 4, None, null_mut(), None, null_mut());
        } else if (hwflags & MACHINE_HW_UART0_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0
        {
            self.0.lock().unwrap().uart[0].init(
                cpu,
                0x3F8,
                4,
                None,
                null_mut(),
                Some(mouse.togglereset()),
                null_mut(),
            );
            mouse.init(0);
            let baudrate = self.0.lock().unwrap().baudrate;
            let timer = Timer {
                interval: (baudrate as f64 / 9.0) as u64,
                previous: 0,
                callee_id: TimerCalleeId::Mouse,
                enabled: true,
            };
            timing.addTimer(timer);
        }

        if (hwflags & MACHINE_HW_UART1_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0 {
            self.0.lock().unwrap().uart[1].init(cpu, 0x2F8, 3, None, null_mut(), None, null_mut());
        } else if (hwflags & MACHINE_HW_UART1_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0
        {
            self.0.lock().unwrap().uart[1].init(
                cpu,
                0x2F8,
                3,
                None,
                null_mut(),
                Some(mouse.togglereset()),
                null_mut(),
            );
            mouse.init(1);
            let baudrate = self.0.lock().unwrap().baudrate;
            let timer = Timer {
                interval: (baudrate as f64 / 9.0) as u64,
                previous: 0,
                callee_id: TimerCalleeId::Mouse,
                enabled: true,
            };
            timing.addTimer(timer);
        }

        let mut bios_disk = self.0.lock().unwrap().bios_disk.clone();
        bios_disk.init(self);

        vga.init(self);
    }
}
