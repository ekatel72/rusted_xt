#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::args::MachineId;
use crate::chipset::uart::UART_t;
use crate::chipset::{
    i8237::I8237_t, i8237::i8237_init, i8253::I8253_t, i8253::i8253_init, i8255::I8255_t,
    i8255::i8255_init, i8259::I8259_t, i8259::i8259_init, uart::uart_init,
};
use crate::machine_defines::*;
use crate::memory::memory_mapRegister;
use crate::modules::disk::biosdisk::biosdisk_init;
use crate::modules::{
    audio::blaster::{BLASTER_t, blaster_init},
    audio::nukedopl::{OPL3_init, opl3_chip},
    audio::pcspeaker::{PCSPEAKER_t, pcspeaker_init},
    input::mouse::{mouse_init, mouse_rxpoll, mouse_togglereset},
    video::cga::cga_init,
    video::vga::vga_init,
};
use crate::rtc::rtc_init;
use crate::timing::{TIMING_ENABLED, timing_addTimer};
use crate::types::{CPU_t, KEYSTATE_t, STR_TITLE, VideoType, cpu_reset, malloc, printf};
use crate::utility::utility_loadFile;

use core::ffi::{c_double, c_int, c_uchar, c_ulong, c_void};
use core::mem::transmute;
use core::ptr::null_mut;
use std::ffi::CStr;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn machine_init_generic_xt(machine: *mut MACHINE_t) -> c_int {
    unsafe {
        if machine.is_null() {
            return -1;
        }

        let i8259 = (&mut (*machine).i8259) as *mut I8259_t;
        let i8253 = (&mut (*machine).i8253) as *mut I8253_t;
        let i8255 = (&mut (*machine).i8255) as *mut I8255_t;
        let i8237 = (&mut (*machine).i8237) as *mut I8237_t;
        let pcspeaker = (&mut (*machine).pcspeaker) as *mut PCSPEAKER_t;
        let CPU = (&mut (*machine).CPU) as *mut CPU_t;
        let KeyState = (&mut (*machine).KeyState) as *mut KEYSTATE_t;
        let blaster = (&mut (*machine).blaster) as *mut BLASTER_t;
        let OPL3 = (&mut (*machine).OPL3) as *mut opl3_chip;
        let uart0 = (&mut (*machine).UART[0]) as *mut UART_t;
        let uart1 = (&mut (*machine).UART[1]) as *mut UART_t;
        let hwflags = (*machine).hwflags;
        i8259_init(i8259);
        i8253_init(i8253, i8259, pcspeaker);
        i8237_init(i8237, CPU);
        i8255_init(i8255, &(*machine).videocard.unwrap(), KeyState, pcspeaker);
        pcspeaker_init(pcspeaker);

        //check machine HW flags and init devices accordingly
        if ((*machine).hwflags & MACHINE_HW_BLASTER) != 0
            && ((*machine).hwflags & MACHINE_HW_SKIP_BLASTER) == 0
        {
            blaster_init(blaster, i8237, i8259, 0x220, 1, 5);
            OPL3_init(OPL3);
            (*machine).mixBlaster = 1;
            (*machine).mixOPL = 1;
        } else if (hwflags & MACHINE_HW_OPL) != 0 && (hwflags & MACHINE_HW_SKIP_OPL as c_ulong) == 0
        {
            //else if because some games won't detect an SB without seeing the OPL, so if SB enabled then OPL already is
            //opl2_init(&(*machine).OPL2);
            OPL3_init(OPL3);
            (*machine).mixOPL = 1;
        }
        if (hwflags & MACHINE_HW_RTC) != 0 && (hwflags & MACHINE_HW_SKIP_RTC) == 0 {
            rtc_init();
        }

        if (hwflags & MACHINE_HW_UART0_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0 {
            uart_init(uart0, i8259, 0x3F8, 4, None, null_mut(), None, null_mut());
        } else if (hwflags & MACHINE_HW_UART0_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0
        {
            uart_init(
                uart0,
                i8259,
                0x3F8,
                4,
                None,
                null_mut(),
                Some(mouse_togglereset),
                null_mut(),
            );
            mouse_init(uart0);
            timing_addTimer(
                mouse_rxpoll as *mut c_void,
                null_mut(),
                ((*machine).baudrate / 9) as c_double,
                TIMING_ENABLED,
            );
        }

        if (hwflags & MACHINE_HW_UART1_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0 {
            uart_init(uart1, i8259, 0x2F8, 3, None, null_mut(), None, null_mut());
        } else if (hwflags & MACHINE_HW_UART1_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0
        {
            uart_init(
                uart1,
                i8259,
                0x2F8,
                3,
                None,
                null_mut(),
                Some(mouse_togglereset),
                null_mut(),
            );
            mouse_init(uart1);
            timing_addTimer(
                mouse_rxpoll as *mut c_void,
                null_mut(),
                ((*machine).baudrate / 9) as c_double,
                TIMING_ENABLED,
            );
        }

        cpu_reset(CPU);
        biosdisk_init(CPU);

        match &(*machine).videocard.unwrap() {
            VideoType::CGA => {
                if !cga_init((*machine).console.get_mut().unwrap().clone()) {
                    return -1;
                };
            }
            VideoType::VGA => {
                if !vga_init((*machine).console.get_mut().unwrap().clone()) {
                    return -1;
                };
            }
        }
        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn machine_init(machine: *mut MACHINE_t, id: &MachineId) -> c_int {
    unsafe {
        let mut arr: Option<&[MACHINEMEM_t; 5]> = None;
        let mut def: Option<&MACHINEDEF_t> = None;
        let mut ret: c_int = 0;
        let id = id.to_string();

        for (i, md) in machine_defs.iter().enumerate() {
            if md.id.is_null() {
                return -1;
            }
            let md_id = CStr::from_ptr(md.id);
            let md_id = md_id.to_str().unwrap();
            if md_id == id {
                arr = Some(machine_mem.get(i).unwrap());
                def = Some(md);
                ret = i as c_int;
                break;
            }
        }
        //Initialize machine memory map
        let arr = arr.unwrap_unchecked();
        let def = def.unwrap_unchecked();
        for mem in arr.iter() {
            if mem.memtype == MACHINE_MEM_ENDLIST {
                break;
            }
            let temp = malloc(mem.size as c_ulong);
            if temp.is_null()
                && (mem.required == MACHINE_ROM_REQUIRED || mem.required == MACHINE_ROM_ISNOTROM)
            {
                return -1;
            }
            if mem.memtype == MACHINE_MEM_RAM {
                memory_mapRegister(
                    mem.start,
                    mem.size,
                    temp as *mut c_uchar,
                    temp as *mut c_uchar,
                );
            } else if mem.memtype == MACHINE_MEM_ROM {
                let ret = utility_loadFile(temp as *mut c_uchar, mem.size as usize, mem.filename);
                if (mem.required == MACHINE_ROM_REQUIRED) && ret != 0 {
                    return -1;
                }
                memory_mapRegister(mem.start, mem.size, temp as *mut c_uchar, null_mut());
            }
        }

        (*machine).hwflags |= def.hwflags;
        if (*machine).videocard.is_none() {
            (*machine).videocard = Some(def.video);
        }

        if (*machine).speed == 0.0 {
            (*machine).speed = def.speed;
        } else if (*machine).speed < 0.0 {
            (*machine).speed = -1.0;
        }

        let init: MachInit = transmute(def.init);
        if init(machine) != 0 {
            //call machine-specific init routine
            return -1;
        }
        ret
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn machine_list() {
    unsafe {
        printf(
            c"Valid ".as_ptr() as *mut c_uchar,
            STR_TITLE,
            c" machines:\n".as_ptr() as *mut c_uchar,
        );

        for mach in machine_defs {
            if !mach.id.is_null() {
                printf(
                    c"%s: \"%s\"\r\n".as_ptr() as *mut c_uchar,
                    mach.id,
                    mach.description,
                );
            }
        }
    }
}
