#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{i8237::I8237_t, i8253::I8253_t, uart::UART_t};
use crate::cpu::instruction_set::cpu_reset;
use crate::cpu::types::CPU_t;
use crate::machine_types::*;
use crate::memory::memory_mapRegister;
use crate::modules::audio::sdlaudio::SdlAudio;
use crate::modules::{
    audio::blaster::BLASTER_t, audio::nukedopl::OPL3, audio::pcspeaker::PCSPEAKER_t,
    input::mouse::MOUSE_t, video::vga::vga_init,
};
use crate::rtc::rtc_init;
use crate::timing::Timing;
use crate::types::KEYSTATE_t;
use core::ptr::null_mut;
use std::fs;

pub fn machine_init_generic_xt(machine: *mut MACHINE_t) {
    unsafe {
        if machine.is_null() {
            panic!("*macheine is null");
        }
        let mut i8259 = (*machine).i8259.clone();
        let i8253 = (&mut (*machine).i8253) as *mut I8253_t;
        let mut i8255 = (*machine).i8255.clone();
        let i8237 = (&mut (*machine).i8237) as *mut I8237_t;
        let pcspeaker = (&mut (*machine).pcspeaker) as *mut PCSPEAKER_t;
        let CPU = (&mut (*machine).CPU) as *mut CPU_t;
        let KeyState = (&mut (*machine).KeyState) as *mut KEYSTATE_t;
        let sdl_audio = (&mut (*machine).sdl_audio) as *mut SdlAudio;
        let blaster = (&mut (*machine).blaster) as *mut BLASTER_t;
        let OPL3 = (&mut (*machine).OPL3) as *mut OPL3;
        let uart0 = (&mut (*machine).UART[0]) as *mut UART_t;
        let uart1 = (&mut (*machine).UART[1]) as *mut UART_t;
        let hwflags = (*machine).hwflags;
        let timing: *mut Timing = &mut (*machine).timing;
        (*timing).init();
        i8259.init();
        I8253_t::init(timing, i8253, i8259.clone(), pcspeaker);
        I8237_t::init(i8237, CPU);
        i8255.init(timing, KeyState, pcspeaker);
        PCSPEAKER_t::init(timing, pcspeaker);
        SdlAudio::init(sdl_audio, machine);

        //check machine HW flags and init devices accordingly
        if ((*machine).hwflags & MACHINE_HW_BLASTER) != 0
            && ((*machine).hwflags & MACHINE_HW_SKIP_BLASTER) == 0
        {
            BLASTER_t::init(blaster, i8237, i8259.clone(), timing, 0x220, 1, 5);
            OPL3::init(OPL3);
            (*machine).mixBlaster = 1;
            (*machine).mixOPL = 1;
        } else if (hwflags & MACHINE_HW_OPL) != 0 && (hwflags & MACHINE_HW_SKIP_OPL) == 0 {
            //else if because some games won't detect an SB without seeing the OPL, so if SB enabled then OPL already is
            OPL3::init(OPL3);
            (*machine).mixOPL = 1;
        }
        if (hwflags & MACHINE_HW_RTC) != 0 && (hwflags & MACHINE_HW_SKIP_RTC) == 0 {
            rtc_init();
        }

        let mouse: *mut MOUSE_t = &mut (*machine).mouse;
        if (hwflags & MACHINE_HW_UART0_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0 {
            UART_t::init(
                uart0,
                i8259.clone(),
                0x3F8,
                4,
                None,
                null_mut(),
                None,
                null_mut(),
            );
        } else if (hwflags & MACHINE_HW_UART0_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0
        {
            UART_t::init(
                uart0,
                i8259.clone(),
                0x3F8,
                4,
                None,
                null_mut(),
                Some(MOUSE_t::togglereset(mouse)),
                null_mut(),
            );
            MOUSE_t::init(mouse, uart0);
            (*timing).addTimer(
                MOUSE_t::rxpoll(mouse),
                ((*machine).baudrate / 9) as f64,
                true,
            );
        }

        if (hwflags & MACHINE_HW_UART1_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0 {
            UART_t::init(
                uart1,
                i8259.clone(),
                0x2F8,
                3,
                None,
                null_mut(),
                None,
                null_mut(),
            );
        } else if (hwflags & MACHINE_HW_UART1_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0
        {
            UART_t::init(
                uart1,
                i8259.clone(),
                0x2F8,
                3,
                None,
                null_mut(),
                Some(MOUSE_t::togglereset(mouse)),
                null_mut(),
            );
            MOUSE_t::init(&mut (*machine).mouse, uart1);
            (*timing).addTimer(
                MOUSE_t::rxpoll(mouse),
                ((*machine).baudrate / 9) as f64,
                true,
            );
        }

        cpu_reset(CPU);
        (*machine).bios_disk.init(CPU);

        vga_init(timing, (*machine).console.get_mut().unwrap().clone());
    }
}

pub fn machine_init(machine: *mut MACHINE_t) {
    unsafe {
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
                memory_mapRegister(mem.start, mem.size, temp.as_mut_ptr(), temp.as_mut_ptr());
            } else if mem.memtype == MACHINE_MEM_ROM {
                if let Ok(buf) = fs::read(mem.filename) {
                    if buf.len() != mem.size as usize {
                        panic!("Mismatch! readed size:{} memsize: {}", buf.len(), mem.size);
                    }
                    temp = buf;
                } else if mem.required == MACHINE_ROM_REQUIRED {
                    panic!("Reading ROM failed");
                }
                memory_mapRegister(mem.start, mem.size, temp.as_mut_ptr(), null_mut());
            }
            (*machine).memory.push(temp);
        }

        (*machine).hwflags |= def.hwflags;

        if (*machine).speed == 0.0 {
            (*machine).speed = def.speed;
        } else if (*machine).speed < 0.0 {
            (*machine).speed = -1.0;
        }
        machine_init_generic_xt(machine);
    }
}
