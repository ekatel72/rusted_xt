#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use clap::ValueEnum;
use core::ffi::c_void;
use core::option::Option;
use std::cell::RefCell;
use std::rc::Rc;

pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const MOUSE_NEITHER: u32 = 2;
pub const MOUSE_UNPRESSED: u32 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const SAMPLE_RATE: f64 = 48000.0;
pub const regax: usize = 0;
pub const regcx: usize = 1;
pub const regdx: usize = 2;
pub const regbx: usize = 3;
pub const regsp: usize = 4;
pub const regbp: usize = 5;
pub const regsi: usize = 6;
pub const regdi: usize = 7;
pub const reges: usize = 0;
pub const regcs: usize = 1;
pub const regss: usize = 2;
pub const regds: usize = 3;
pub const regal: usize = 0;
pub const regah: usize = 1;
pub const regcl: usize = 2;
pub const regch: usize = 3;
pub const regdl: usize = 4;
pub const regdh: usize = 5;
pub const regbl: usize = 6;
pub const regbh: usize = 7;

#[derive(Debug, Copy, Clone, ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum VideoType {
    CGA,
    VGA,
}
impl std::fmt::Display for VideoType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self {
            Self::CGA => "cga",
            Self::VGA => "vga",
        };
        write!(f, "{}", s)
    }
}

#[repr(u8)]
#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum BootDrive {
    Fd0 = 0x00,
    Fd1 = 0x01,
    Hd0 = 0x80,
    Hd1 = 0x81,
}

pub type Sint32 = i32;
pub type SDL_Keycode = Sint32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct KEYSTATE_t {
    pub scancode: u8,
    pub isNew: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union _bytewordregs_ {
    pub wordregs: [u16; 8usize],
    pub byteregs: [u8; 8usize],
}

pub struct CPU_t {
    pub regs: _bytewordregs_,
    pub opcode: u8,
    pub segoverride: u8,
    pub reptype: u8,
    pub hltstate: u8,
    pub segregs: [u16; 4usize],
    pub savecs: u16,
    pub saveip: u16,
    pub ip: u16,
    pub useseg: u16,
    pub oldsp: u16,
    pub tempcf: u8,
    pub oldcf: u8,
    pub cf: u8,
    pub pf: u8,
    pub af: u8,
    pub zf: u8,
    pub sf: u8,
    pub tf: u8,
    pub ifl: u8,
    pub df: u8,
    pub of: u8,
    pub mode: u8,
    pub reg: u8,
    pub rm: u8,
    pub oper1: u16,
    pub oper2: u16,
    pub res16: u16,
    pub disp16: u16,
    pub temp16: u16,
    pub dummy: u16,
    pub stacksize: u16,
    pub frametemp: u16,
    pub oper1b: u8,
    pub oper2b: u8,
    pub res8: u8,
    pub disp8: u8,
    pub temp8: u8,
    pub nestlev: u8,
    pub addrbyte: u8,
    pub temp1: u32,
    pub temp2: u32,
    pub temp3: u32,
    pub temp4: u32,
    pub temp5: u32,
    pub temp32: u32,
    pub tempaddr32: u32,
    pub ea: u32,
    pub result: i32,
    pub trap_toggle: u16,
    pub totalexec: u64,
    pub firstip: u16,
    pub int_callback: [Option<Rc<RefCell<dyn FnMut(*mut CPU_t, u8)>>>; 256usize],
}

pub type ReadB = fn(udata: *mut c_void, addr: u32) -> u8;
pub type ReadW = fn(udata: *mut c_void, addr: u32) -> u16;
pub type WriteB = fn(udata: *mut c_void, addr: u32, data: u8);
pub type WriteW = fn(udata: *mut c_void, addr: u32, data: u16);
