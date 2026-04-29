#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use crate::chipset::{
    i8237::I8237_t, i8253::I8253_t, i8255::I8255_t, i8259::I8259_t, uart::UART_t,
};
use crate::machine::machine_init_generic_xt;
use crate::modules::audio::{
    blaster::BLASTER_t, nukedopl::opl3_chip, opl2::OPL2_t, pcspeaker::PCSPEAKER_t,
};
use crate::modules::disk::fdc::FDC_t;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::types::{CPU_t, KEYSTATE_t, VideoType};
use core::ffi::{c_char, c_double, c_int, c_long, c_uchar, c_uint, c_ulong};
use core::mem::zeroed;
use core::ptr::null_mut;
use std::sync::{Arc, Mutex, OnceLock};

pub const MACHINE_MEM_RAM: c_uchar = 0;
pub const MACHINE_MEM_ROM: c_uchar = 1;
pub const MACHINE_MEM_ENDLIST: c_uchar = 2;
pub const MACHINE_ROM_OPTIONAL: c_uchar = 0;
pub const MACHINE_ROM_REQUIRED: c_uchar = 1;
pub const MACHINE_ROM_ISNOTROM: c_uchar = 2;
pub const MACHINE_HW_OPL: c_ulong = 1;
pub const MACHINE_HW_BLASTER: c_ulong = 2;
pub const MACHINE_HW_UART0_NONE: c_ulong = 4;
pub const MACHINE_HW_UART0_MOUSE: c_ulong = 8;
pub const MACHINE_HW_UART0_TCPMODEM: c_ulong = 16;
pub const MACHINE_HW_UART1_NONE: c_ulong = 32;
pub const MACHINE_HW_UART1_MOUSE: c_ulong = 64;
pub const MACHINE_HW_UART1_TCPMODEM: c_ulong = 128;
pub const MACHINE_HW_RTC: c_ulong = 256;
pub const MACHINE_HW_DISK_HLE: c_ulong = 512;
pub const MACHINE_HW_NE2000: c_ulong = 1024;
pub const MACHINE_HW_SKIP_OPL: c_long = -9223372036854775808;
pub const MACHINE_HW_SKIP_BLASTER: c_ulong = 4611686018427387904;
pub const MACHINE_HW_SKIP_UART0: c_ulong = 2305843009213693952;
pub const MACHINE_HW_SKIP_UART1: c_ulong = 1152921504606846976;
pub const MACHINE_HW_SKIP_DISK: c_ulong = 576460752303423488;
pub const MACHINE_HW_SKIP_RTC: c_ulong = 288230376151711744;
pub const VIDEO_CARD_MDA: u8 = 0;
pub const VIDEO_CARD_CGA: u8 = 1;
pub const VIDEO_CARD_EGA: u8 = 2;
pub const VIDEO_CARD_VGA: u8 = 3;

// const uint8_t mac[6] = { 0xac, 0xde, 0x48, 0x88, 0xbb, 0xab };

#[repr(C)]
#[derive(Clone)]
pub struct MACHINE_t {
    pub CPU: CPU_t,
    pub i8259: I8259_t,
    pub i8253: I8253_t,
    pub i8237: I8237_t,
    pub i8255: I8255_t,
    pub UART: [UART_t; 2usize],
    pub OPL2: OPL2_t,
    pub OPL3: opl3_chip,
    pub mixOPL: c_uchar,
    pub blaster: BLASTER_t,
    pub mixBlaster: c_uchar,
    pub pcspeaker: PCSPEAKER_t,
    pub KeyState: KEYSTATE_t,
    pub fdc: FDC_t,
    pub hwflags: c_ulong,
    pub pcap_if: c_int,
    pub baudrate: u32,
    pub speed: f64,
    pub videocard: Option<VideoType>,
    pub console: OnceLock<Arc<Mutex<SdlConsole>>>,
}
impl MACHINE_t {
    pub fn new() -> MACHINE_t {
        unsafe {
            MACHINE_t {
                CPU: zeroed::<CPU_t>(),
                i8259: zeroed::<I8259_t>(),
                i8253: zeroed::<I8253_t>(),
                i8237: zeroed::<I8237_t>(),
                i8255: zeroed::<I8255_t>(),
                UART: zeroed::<[UART_t; 2usize]>(),
                OPL2: zeroed::<OPL2_t>(),
                OPL3: zeroed::<opl3_chip>(),
                mixOPL: 0,
                blaster: zeroed::<BLASTER_t>(),
                mixBlaster: 0,
                pcspeaker: zeroed::<PCSPEAKER_t>(),
                KeyState: zeroed::<KEYSTATE_t>(),
                fdc: zeroed::<FDC_t>(),
                hwflags: 0,
                pcap_if: 0,
                baudrate: 0,
                speed: 0.0,
                videocard: None,
                console: OnceLock::new(),
            }
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MACHINEMEM_t {
    pub memtype: c_uchar,
    pub start: c_uint,
    pub size: c_uint,
    pub required: c_uchar,
    pub filename: *mut c_char,
}

pub type MachInit = unsafe extern "C" fn(machine: *mut MACHINE_t) -> c_int;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MACHINEDEF_t {
    pub id: *mut c_char,
    pub description: *mut c_char,
    pub init: *mut MachInit,
    pub video: VideoType,
    pub speed: c_double,
    pub hwflags: c_ulong,
}

pub const mac: [c_uchar; 6] = [0xac, 0xde, 0x48, 0x88, 0xbb, 0xab];

#[unsafe(no_mangle)]
pub static mut machine_defs: [MACHINEDEF_t; 8] = [
    MACHINEDEF_t {
        id: c"generic_xt".as_ptr() as *mut c_char,
        description: c"Generic XT clone with VGA, speed unlimited".as_ptr() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::VGA,
        speed: -1.0,
        hwflags: MACHINE_HW_BLASTER | MACHINE_HW_UART1_MOUSE | MACHINE_HW_DISK_HLE | MACHINE_HW_RTC,
    },
    MACHINEDEF_t {
        id: c"ibm_xt".as_ptr() as *mut c_char,
        description: c"IBM XT".as_ptr() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::CGA,
        speed: 4.77,
        hwflags: MACHINE_HW_UART1_MOUSE | MACHINE_HW_RTC,
    },
    MACHINEDEF_t {
        id: c"ami_xt".as_ptr() as *mut c_char,
        description: c"AMI XT clone".as_ptr() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::CGA,
        speed: 4.77,
        hwflags: MACHINE_HW_UART1_MOUSE | MACHINE_HW_RTC,
    },
    MACHINEDEF_t {
        id: c"phoenix_xt".as_ptr() as *mut c_char,
        description: c"Pheonix XT clone".as_ptr() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::CGA,
        speed: 4.77,
        hwflags: MACHINE_HW_UART1_MOUSE | MACHINE_HW_RTC,
    },
    MACHINEDEF_t {
        id: c"xi8088".as_ptr() as *mut c_char,
        description: c"Xi 8088".as_ptr() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::CGA,
        speed: 4.77,
        hwflags: MACHINE_HW_UART1_MOUSE | MACHINE_HW_RTC,
    },
    MACHINEDEF_t {
        id: c"zenithss".as_ptr() as *mut c_char,
        description: c"Zenith SuperSport 8088".as_ptr() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::CGA,
        speed: 4.77,
        hwflags: MACHINE_HW_UART1_MOUSE | MACHINE_HW_RTC,
    },
    MACHINEDEF_t {
        id: c"landmark".as_ptr() as *mut c_char,
        description: c"Supersoft/Landmark diagnostic ROM".as_ptr() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::CGA,
        speed: 4.77,
        hwflags: MACHINE_HW_UART1_MOUSE | MACHINE_HW_RTC,
    },
    MACHINEDEF_t {
        id: null_mut() as *mut c_char,
        description: null_mut() as *mut c_char,
        init: machine_init_generic_xt as *mut MachInit,
        video: VideoType::VGA,
        speed: 0.0,
        hwflags: MACHINE_HW_DISK_HLE | MACHINE_HW_RTC,
    },
];

#[unsafe(no_mangle)]
pub static mut machine_mem: [[MACHINEMEM_t; 5]; 7] = [
    [
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0x00000,
            size: 0xA0000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xD0000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/disk/ide_xt.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xFE000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/generic_xt/pcxtbios.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
    ],
    [
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0x00000,
            size: 0xA0000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xD0000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/disk/ide_xt.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xF0000,
            size: 0x08000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/ibm_xt/5000027.u19".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xF8000,
            size: 0x08000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/ibm_xt/1501512.u18".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
    ],
    [
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0x00000,
            size: 0xA0000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xD0000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/disk/ide_xt.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xFE000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/ami_xt/ami_8088_bios_31jan89.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
    ],
    [
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0x00000,
            size: 0xA0000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xD0000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/disk/ide_xt.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xFE000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/phoenix_xt/000p001.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
    ],
    [
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0x00000,
            size: 0xA0000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xD0000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/disk/ide_xt.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xF0000,
            size: 0x10000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/xi8088/bios128k-2.0.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
    ],
    [
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0x00000,
            size: 0xA0000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xD0000,
            size: 0x02000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/disk/ide_xt.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0xF0000,
            size: 0x04000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xF8000,
            size: 0x08000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/zenithss/z184m v3.1d.10d".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
    ],
    [
        MACHINEMEM_t {
            memtype: MACHINE_MEM_RAM,
            start: 0x00000,
            size: 0xA0000,
            required: MACHINE_ROM_ISNOTROM,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ROM,
            start: 0xF8000,
            size: 0x08000,
            required: MACHINE_ROM_REQUIRED,
            filename: c"roms/machine/landmark/landmark.bin".as_ptr() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
        MACHINEMEM_t {
            memtype: MACHINE_MEM_ENDLIST,
            start: 0,
            size: 0,
            required: 0,
            filename: null_mut() as *mut c_char,
        },
    ],
];
