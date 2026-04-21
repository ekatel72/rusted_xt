#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use crate::chipset::{i8237, i8253, i8255, i8259, uart};
use crate::modules::audio::blaster;
use crate::modules::audio::nukedopl;
use crate::modules::audio::opl2;
use crate::modules::audio::pcspeaker;
use crate::modules::disk::fdc;
use crate::utility::utility_sleep;

use core::ffi::{
    CStr, c_char, c_double, c_int, c_long, c_schar, c_short, c_uchar, c_uint, c_ulong, c_ushort,
    c_void,
};
use core::option::Option;

pub const MOUSE_NEITHER: c_uint = 2;
pub const MOUSE_UNPRESSED: c_uint = 1;
pub const PC_SPEAKER_USE_TIMER2: c_uchar = 1;
pub const PC_SPEAKER_USE_DIRECT: c_uchar = 0;
pub const PC_SPEAKER_GATE_DIRECT: c_uchar = 0;
pub const PC_SPEAKER_GATE_TIMER2: c_uchar = 1;
pub const TIMING_ENABLED: c_uchar = 1;
pub const SAMPLE_RATE: c_double = 48000.0;
pub const TIMING_DISABLED: c_uchar = 0;
pub const SEEK_SET: c_int = 0;
pub const SEEK_CUR: c_int = 1;
pub const SEEK_END: c_int = 2;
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

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_marker {
    _unused: [c_uchar; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct __BindgenBitfieldUnit<Storage> {
    storage: Storage,
}

pub type Sint32 = i32;
pub type SDL_Keycode = Sint32;
pub type __off_t = c_long;
pub type _IO_lock_t = c_void;
pub type __off64_t = c_long;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_codecvt {
    _unused: [c_uchar; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_wide_data {
    _unused: [c_uchar; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_FILE {
    pub _flags: c_int,
    pub _IO_read_ptr: *mut c_char,
    pub _IO_read_end: *mut c_char,
    pub _IO_read_base: *mut c_char,
    pub _IO_write_base: *mut c_char,
    pub _IO_write_ptr: *mut c_char,
    pub _IO_write_end: *mut c_char,
    pub _IO_buf_base: *mut c_char,
    pub _IO_buf_end: *mut c_char,
    pub _IO_save_base: *mut c_char,
    pub _IO_backup_base: *mut c_char,
    pub _IO_save_end: *mut c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: c_int,
    pub _bitfield_align_1: [c_uint; 0],
    pub _bitfield_1: __BindgenBitfieldUnit<[c_uchar; 3usize]>,
    pub _short_backupbuf: [c_char; 1usize],
    pub _old_offset: __off_t,
    pub _cur_column: c_ushort,
    pub _vtable_offset: c_schar,
    pub _shortbuf: [c_char; 1usize],
    pub _lock: *mut _IO_lock_t,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut c_void,
    pub _prevchain: *mut *mut _IO_FILE,
    pub _mode: c_int,
    pub _unused2: [c_char; 20usize],
}
pub type FILE = _IO_FILE;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MACHINE_t {
    pub CPU: CPU_t,
    pub i8259: i8259::I8259_t,
    pub i8253: i8253::I8253_t,
    pub i8237: i8237::I8237_t,
    pub i8255: i8255::I8255_t,
    pub UART: [uart::UART_t; 2usize],
    pub OPL2: opl2::OPL2_t,
    pub OPL3: nukedopl::opl3_chip,
    pub mixOPL: c_uchar,
    pub blaster: blaster::BLASTER_t,
    pub mixBlaster: c_uchar,
    pub pcspeaker: pcspeaker::PCSPEAKER_t,
    pub KeyState: KEYSTATE_t,
    pub fdc: fdc::FDC_t,
    pub hwflags: c_ulong,
    pub pcap_if: c_int,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct KEYSTATE_t {
    pub scancode: c_uchar,
    pub isNew: c_uchar,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union _bytewordregs_ {
    pub wordregs: [c_ushort; 8usize],
    pub byteregs: [c_uchar; 8usize],
}

pub type CbFunc = unsafe extern "C" fn(arg1: *mut c_void, arg2: c_uchar);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CPU_t {
    pub regs: _bytewordregs_,
    pub opcode: c_uchar,
    pub segoverride: c_uchar,
    pub reptype: c_uchar,
    pub hltstate: c_uchar,
    pub segregs: [c_ushort; 4usize],
    pub savecs: c_ushort,
    pub saveip: c_ushort,
    pub ip: c_ushort,
    pub useseg: c_ushort,
    pub oldsp: c_ushort,
    pub tempcf: c_uchar,
    pub oldcf: c_uchar,
    pub cf: c_uchar,
    pub pf: c_uchar,
    pub af: c_uchar,
    pub zf: c_uchar,
    pub sf: c_uchar,
    pub tf: c_uchar,
    pub ifl: c_uchar,
    pub df: c_uchar,
    pub of: c_uchar,
    pub mode: c_uchar,
    pub reg: c_uchar,
    pub rm: c_uchar,
    pub oper1: c_ushort,
    pub oper2: c_ushort,
    pub res16: c_ushort,
    pub disp16: c_ushort,
    pub temp16: c_ushort,
    pub dummy: c_ushort,
    pub stacksize: c_ushort,
    pub frametemp: c_ushort,
    pub oper1b: c_uchar,
    pub oper2b: c_uchar,
    pub res8: c_uchar,
    pub disp8: c_uchar,
    pub temp8: c_uchar,
    pub nestlev: c_uchar,
    pub addrbyte: c_uchar,
    pub temp1: c_uint,
    pub temp2: c_uint,
    pub temp3: c_uint,
    pub temp4: c_uint,
    pub temp5: c_uint,
    pub temp32: c_uint,
    pub tempaddr32: c_uint,
    pub ea: c_uint,
    pub result: c_int,
    pub trap_toggle: c_ushort,
    pub totalexec: c_ulong,
    pub int_callback: [Option<CbFunc>; 256usize],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union pthread_attr_t {
    pub __size: [c_char; 64usize],
    pub __align: c_long,
}

pub type __time_t = c_long;
pub type time_t = __time_t;
pub type __syscall_slong_t = c_long;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct tm {
    pub tm_sec: c_int,
    pub tm_min: c_int,
    pub tm_hour: c_int,
    pub tm_mday: c_int,
    pub tm_mon: c_int,
    pub tm_year: c_int,
    pub tm_wday: c_int,
    pub tm_yday: c_int,
    pub tm_isdst: c_int,
    pub tm_gmtoff: c_long,
    pub tm_zone: *const c_char,
}

pub type ReadB = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_uchar;
pub type ReadW = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_ushort;
pub type WriteB = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_uchar);
pub type WriteW = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_ushort);
pub type CpuRegIntCb = unsafe extern "C" fn(arg1: *mut CPU_t, arg2: c_uchar);
pub type pthread_t = c_ulong;
pub type StartRoutine = unsafe extern "C" fn(arg1: *mut c_void) -> *mut c_void;
unsafe extern "C" {
    //global variables
    pub static mut videocard: c_uchar;
    pub static mut running: c_uchar;

    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn timing_timerDisable(tnum: c_uint);
    pub fn timing_timerEnable(tnum: c_uint);
    pub fn blaster_getSample(blaster: *mut blaster::BLASTER_t) -> c_short;
    pub fn timing_updateIntervalFreq(tnum: c_uint, frequency: c_double);
    pub fn timing_updateInterval(tnum: c_uint, interval: c_ulong);

    pub fn ports_cbRegister(
        start: c_uint,
        count: c_uint,
        readb: *mut ReadB,
        readw: *mut ReadW,
        writeb: *mut WriteB,
        writew: *mut WriteW,
        udata: *mut c_void,
    );
    pub fn timing_addTimer(
        callback: *mut c_void,
        data: *mut c_void,
        frequency: c_double,
        enabled: c_uchar,
    ) -> c_uint;

    pub fn cpu_registerIntCallback(cpu: *mut CPU_t, interrupt: c_uchar, cb: *mut CpuRegIntCb);

    pub fn cpu_read(cpu: *mut CPU_t, addr: c_uint) -> c_uchar;
    pub fn cpu_write(cpu: *mut CPU_t, addr32: c_uint, value: c_uchar);

    pub fn fclose(__stream: *mut FILE) -> c_int;
    pub fn fopen(__filename: *const c_char, __modes: *const c_char) -> *mut FILE;
    pub fn fread(__ptr: *mut c_void, __size: c_ulong, __n: c_ulong, __stream: *mut FILE)
    -> c_ulong;
    pub fn fwrite(__ptr: *const c_void, __size: c_ulong, __n: c_ulong, __s: *mut FILE) -> c_ulong;
    pub fn ftell(__stream: *mut FILE) -> c_long;
    pub fn fseek(__stream: *mut FILE, __off: c_long, __whence: c_int) -> c_int;

    pub fn malloc(__size: c_ulong) -> *mut c_void;
    pub fn free(__ptr: *mut c_void);

    pub fn pthread_create(
        __newthread: *mut pthread_t,
        __attr: *const pthread_attr_t,
        __start_routine: *mut StartRoutine,
        __arg: *mut c_void,
    ) -> c_int;

    pub fn pthread_exit(__retval: *mut c_void) -> !;

    pub fn memory_mapCallbackRegister(
        start: c_uint,
        count: c_uint,
        readb: *mut ReadB,
        writeb: *mut WriteB,
        udata: *mut c_void,
    );

    pub fn memory_mapRegister(
        start: c_uint,
        len: c_uint,
        readb: *mut c_uchar,
        writeb: *mut c_uchar,
    );

    pub fn nanosleep(__requested_time: *const timespec, __remaining: *mut timespec) -> c_int;
    pub fn localtime(__timer: *const time_t) -> *mut tm;
    pub fn time(__timer: *mut time_t) -> time_t;

    pub fn printf(__format: *const c_char, ...) -> c_int;
}

pub fn c_println(cs: &CStr) {
    unsafe {
        printf(cs.as_ptr() as *mut c_uchar);
        utility_sleep(5);
    }
}
