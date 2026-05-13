#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{i8237::I8237, i8253::I8253, i8255::I8255, i8259::I8259, uart::UART};
use crate::cpu::instruction_set::cpu_reset;
use crate::cpu::types::CPU_t;
use crate::memory_map::MemoryMap;
use crate::modules::audio::pcspeaker::PCSPEAKER;
use crate::modules::audio::sdlaudio::SdlAudio;
use crate::modules::disk::biosdisk::{BiosDisk, BootDrive};
use crate::modules::input::mouse::MOUSE;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::modules::{audio::blaster::BLASTER_t, audio::nukedopl::OPL3, video::vga::vga_init};
use crate::rtc::rtc_init;
use crate::speed_control::SpeedControl;
use crate::timing::Timing;
use crate::types::KEYSTATE_t;
use anyhow::Result;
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
struct MACHINEMEM_t<'a> {
    pub memtype: u8,
    pub start: u32,
    pub size: u32,
    pub required: u8,
    pub filename: &'a str,
}

#[derive(Debug, Copy, Clone)]
struct MACHINEDEF_t {
    pub speed: f64,
    pub hwflags: u64,
}

struct MACHINE_t {
    pub mixOPL: u8,
    pub mixBlaster: u8,
    pub hwflags: u64,
    pub baudrate: u32,
    pub speed: f64,
    pub running: Arc<Mutex<bool>>,
    pub memory: Vec<Vec<u8>>,
    pub CPU: CPU_t,
    pub i8259: I8259,
    pub i8253: I8253,
    pub i8237: I8237,
    pub i8255: I8255,
    pub UART: [UART; 2usize],
    pub OPL3: OPL3,
    pub blaster: BLASTER_t,
    pub pcspeaker: PCSPEAKER,
    pub KeyState: KEYSTATE_t,
    pub sdl_audio: SdlAudio,
    pub bios_disk: BiosDisk,
    pub mouse: MOUSE,
    pub timing: Timing,
    pub spd_ctrl: SpeedControl,
}

pub struct Machine(&'static mut MACHINE_t);
unsafe impl Send for Machine {}
impl Machine {
    pub fn new() -> Machine {
        Machine(Box::leak(Box::new(MACHINE_t {
            mixOPL: 0,
            mixBlaster: 0,
            hwflags: 0,
            baudrate: 0,
            speed: 0.0,
            running: Arc::new(Mutex::new(true)),
            memory: Vec::new(),
            CPU: CPU_t::new(),
            i8259: I8259::new(),
            i8253: I8253::new(),
            i8237: I8237::new(),
            i8255: I8255::new(),
            UART: [UART::new(), UART::new()],
            OPL3: OPL3::new(),
            blaster: BLASTER_t::new(),
            pcspeaker: PCSPEAKER::new(),
            KeyState: KEYSTATE_t::new(),
            sdl_audio: SdlAudio::new(),
            bios_disk: BiosDisk::new(),
            mouse: MOUSE::new(),
            timing: Timing::new(),
            spd_ctrl: SpeedControl::new(),
        })))
    }

    pub fn init(&mut self, console: SdlConsole) {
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
        let mut memmap = self.0.CPU.memmap.clone();
        for mem in arr.iter() {
            let mut temp: Vec<u8> = vec![0; mem.size as usize];
            if mem.memtype == MACHINE_MEM_RAM {
                memmap.register_memories(mem.start, mem.size, temp.as_mut_ptr(), temp.as_mut_ptr());
            } else if mem.memtype == MACHINE_MEM_ROM {
                if let Ok(buf) = fs::read(mem.filename) {
                    if buf.len() != mem.size as usize {
                        panic!("Mismatch! readed size:{} memsize: {}", buf.len(), mem.size);
                    }
                    temp = buf;
                } else if mem.required == MACHINE_ROM_REQUIRED {
                    panic!("Reading ROM failed");
                }
                memmap.register_memories(mem.start, mem.size, temp.as_mut_ptr(), null_mut());
            }
            self.0.memory.push(temp);
        }

        self.0.hwflags |= def.hwflags;

        if self.0.speed == 0.0 {
            self.0.speed = def.speed;
        } else if self.0.speed < 0.0 {
            self.0.speed = -1.0;
        }
        self.init_generic_xt(console);
    }

    pub fn update_sample_timing(&mut self) {
        let ptr = (&mut self.0.sdl_audio) as *mut SdlAudio;
        SdlAudio::updateSampleTiming(ptr);
    }

    pub fn insert_disk(&mut self, drivenum: usize, filename: &str) -> Result<()> {
        let mut bios_disk = self.0.bios_disk.clone();
        bios_disk.insert(self, drivenum, filename)
    }

    pub fn instructionsperloop(&mut self) -> u32 {
        self.0.spd_ctrl.instructionsperloop()
    }

    pub fn speed(&mut self) -> f64 {
        self.0.speed
    }

    pub fn speaker_sample(&self) -> i16 {
        self.0.pcspeaker.getSample()
    }

    pub fn mixBlaster(&self) -> u8 {
        self.0.mixBlaster
    }

    pub fn blaster_sample(&mut self) -> i16 {
        BLASTER_t::getSample(&mut self.0.blaster)
    }

    pub fn mixOPL(&self) -> u8 {
        self.0.mixOPL
    }

    pub fn scancode(&self) -> u8 {
        self.0.KeyState.scancode
    }

    pub fn timing_clone(&mut self) -> Timing {
        self.0.timing.clone()
    }

    pub fn i8259_clone(&mut self) -> I8259 {
        self.0.i8259.clone()
    }

    pub fn i8237_clone(&mut self) -> I8237 {
        self.0.i8237.clone()
    }

    pub fn mouse_clone(&mut self) -> MOUSE {
        self.0.mouse.clone()
    }

    pub fn uart_clone(&mut self, index: usize) -> UART {
        self.0.UART.get_mut(index).unwrap().clone()
    }

    pub fn running_clone(&mut self) -> Arc<Mutex<bool>> {
        self.0.running.clone()
    }

    pub fn pcspeaker_clone(&mut self) -> PCSPEAKER {
        self.0.pcspeaker.clone()
    }

    pub fn spd_ctrl_clone(&mut self) -> SpeedControl {
        self.0.spd_ctrl.clone()
    }

    pub fn memmap_clone(&mut self) -> MemoryMap {
        self.0.CPU.memmap.clone()
    }

    pub fn cpu_ptr(&mut self) -> *mut CPU_t {
        &mut self.0.CPU as *mut CPU_t
    }

    pub fn opl3_ptr(&mut self) -> *mut OPL3 {
        &mut self.0.OPL3 as *mut OPL3
    }

    pub fn set_hwflags_or(&mut self, v: u64) {
        self.0.hwflags |= v;
    }

    pub fn set_baudrate(&mut self, rate: u32) {
        self.0.baudrate = rate;
    }

    pub fn set_bootdrive(&mut self, drive: BootDrive) {
        self.0.bios_disk.set_boot(drive);
    }

    pub fn set_scancode(&mut self, code: u8) {
        self.0.KeyState.scancode = code;
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.0.spd_ctrl.set_showMIPS(b);
    }

    fn init_generic_xt(&mut self, console: SdlConsole) {
        let mut i8259 = self.0.i8259.clone();
        let mut i8253 = self.0.i8253.clone();
        let mut i8255 = self.0.i8255.clone();
        let mut i8237 = self.0.i8237.clone();
        let mut pcspeaker = self.0.pcspeaker.clone();
        let cpu: *mut CPU_t = &mut self.0.CPU;
        let sdl_audio = (&mut self.0.sdl_audio) as *mut SdlAudio;
        let blaster = (&mut self.0.blaster) as *mut BLASTER_t;
        let OPL3 = (&mut self.0.OPL3) as *mut OPL3;
        let mut uart0 = self.0.UART[0].clone();
        let mut uart1 = self.0.UART[1].clone();
        let hwflags = self.0.hwflags;
        let mut timing = self.0.timing.clone();
        cpu_reset(cpu);
        i8259.init(cpu);
        i8253.init(cpu, timing.clone());
        i8237.init(cpu);
        i8255.init(cpu, timing.clone());
        pcspeaker.init(timing.clone());
        SdlAudio::init(sdl_audio, self);

        //check machine HW flags and init devices accordingly
        if (self.0.hwflags & MACHINE_HW_BLASTER) != 0
            && (self.0.hwflags & MACHINE_HW_SKIP_BLASTER) == 0
        {
            BLASTER_t::init(cpu, blaster, timing.clone(), 0x220, 1, 5);
            OPL3::init(OPL3, cpu);
            self.0.mixBlaster = 1;
            self.0.mixOPL = 1;
        } else if (hwflags & MACHINE_HW_OPL) != 0 && (hwflags & MACHINE_HW_SKIP_OPL) == 0 {
            //else if because some games won't detect an SB without seeing the OPL, so if SB enabled then OPL already is
            OPL3::init(OPL3, cpu);
            self.0.mixOPL = 1;
        }
        if (hwflags & MACHINE_HW_RTC) != 0 && (hwflags & MACHINE_HW_SKIP_RTC) == 0 {
            rtc_init(cpu);
        }

        let mut mouse = self.0.mouse.clone();
        if (hwflags & MACHINE_HW_UART0_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0 {
            uart0.init(cpu, 0x3F8, 4, None, null_mut(), None, null_mut());
        } else if (hwflags & MACHINE_HW_UART0_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0
        {
            uart0.init(
                cpu,
                0x3F8,
                4,
                None,
                null_mut(),
                Some(mouse.togglereset()),
                null_mut(),
            );
            mouse.init(0);
            timing.addTimer(mouse.rxpoll(), (self.0.baudrate / 9) as f64, true);
        }

        if (hwflags & MACHINE_HW_UART1_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0 {
            uart1.init(cpu, 0x2F8, 3, None, null_mut(), None, null_mut());
        } else if (hwflags & MACHINE_HW_UART1_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0
        {
            uart1.init(
                cpu,
                0x2F8,
                3,
                None,
                null_mut(),
                Some(mouse.togglereset()),
                null_mut(),
            );
            mouse.init(1);
            timing.addTimer(mouse.rxpoll(), (self.0.baudrate / 9) as f64, true);
        }

        let mut bios_disk = self.0.bios_disk.clone();
        bios_disk.init(self);

        vga_init(self, console);
    }
}
