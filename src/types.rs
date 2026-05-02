#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use clap::ValueEnum;
use core::ffi::c_void;
use core::option::Option;

pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const MOUSE_NEITHER: u32 = 2;
pub const MOUSE_UNPRESSED: u32 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const SAMPLE_RATE: f64 = 48000.0;
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;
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

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_marker {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct __BindgenBitfieldUnit<Storage> {
    storage: Storage,
}

pub type Sint32 = i32;
pub type SDL_Keycode = Sint32;
pub type __off_t = i64;
pub type _IO_lock_t = c_void;
pub type __off64_t = i64;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_codecvt {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_wide_data {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_FILE {
    pub _flags: i32,
    pub _IO_read_ptr: *mut i8,
    pub _IO_read_end: *mut i8,
    pub _IO_read_base: *mut i8,
    pub _IO_write_base: *mut i8,
    pub _IO_write_ptr: *mut i8,
    pub _IO_write_end: *mut i8,
    pub _IO_buf_base: *mut i8,
    pub _IO_buf_end: *mut i8,
    pub _IO_save_base: *mut i8,
    pub _IO_backup_base: *mut i8,
    pub _IO_save_end: *mut i8,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: i32,
    pub _bitfield_align_1: [u32; 0],
    pub _bitfield_1: __BindgenBitfieldUnit<[u8; 3usize]>,
    pub _short_backupbuf: [i8; 1usize],
    pub _old_offset: __off_t,
    pub _cur_column: u16,
    pub _vtable_offset: i8,
    pub _shortbuf: [i8; 1usize],
    pub _lock: *mut _IO_lock_t,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut c_void,
    pub _prevchain: *mut *mut _IO_FILE,
    pub _mode: i32,
    pub _unused2: [i8; 20usize],
}
pub type FILE = _IO_FILE;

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

#[repr(C)]
#[derive(Copy, Clone)]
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
    pub int_callback: [Option<CpuRegIntCb>; 256usize],
}

pub type ReadB = unsafe extern "C" fn(udata: *mut c_void, addr: u32) -> u8;
pub type ReadW = unsafe extern "C" fn(udata: *mut c_void, addr: u32) -> u16;
pub type WriteB = unsafe extern "C" fn(udata: *mut c_void, addr: u32, data: u8);
pub type WriteW = unsafe extern "C" fn(udata: *mut c_void, addr: u32, data: u16);

pub type CpuRegIntCb = unsafe extern "C" fn(arg1: *mut c_void, arg2: u8);
unsafe extern "C" {
    pub fn fclose(__stream: *mut FILE) -> i32;
    pub fn fopen(__filename: *const i8, __modes: *const i8) -> *mut FILE;
    pub fn fread(__ptr: *mut c_void, __size: u64, __n: u64, __stream: *mut FILE) -> u64;
    pub fn fwrite(__ptr: *const c_void, __size: u64, __n: u64, __s: *mut FILE) -> u64;
    pub fn ftell(__stream: *mut FILE) -> i64;
    pub fn fseek(__stream: *mut FILE, __off: i64, __whence: i32) -> i32;

    pub fn free(__ptr: *mut c_void);
}
