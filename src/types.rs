#![allow(non_snake_case)]

use core::ffi::{c_void, c_uchar, c_ushort, c_uint,  c_ulong,
                c_int, c_short, c_double};
use core::option::Option;

pub const PC_SPEAKER_USE_TIMER2: c_uchar = 1;
pub const PC_SPEAKER_USE_DIRECT: c_uchar = 0;
pub const PC_SPEAKER_GATE_DIRECT: c_uchar = 0;
pub const VIDEO_CARD_CGA: c_uchar = 1;
pub const VIDEO_CARD_VGA: c_uchar = 3;
pub const TIMING_ENABLED: c_uchar = 1;
pub const UART_IRQ_TX_ENABLE: c_uchar = 2;
pub const UART_PENDING_TX: c_uchar = 2;
pub const UART_IRQ_LSR_ENABLE: c_uchar = 4;
pub const UART_PENDING_LSR: c_uchar = 8;
pub const UART_PENDING_RX: c_uchar = 1;
pub const UART_PENDING_MSR: c_uchar = 4;
pub const UART_IRQ_RX_ENABLE: c_uchar = 1;
pub const PC_SPEAKER_GATE_TIMER2: c_uchar = 1;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct PCSPEAKER_t {
    pub pcspeaker_gateSelect: c_uchar,
    pub pcspeaker_gate: [c_uchar; 2usize],
    pub pcspeaker_amplitude: c_short,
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

pub type ReadB  = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_uchar;
pub type ReadW  = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_ushort;
pub type WriteB = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_uchar);
pub type WriteW = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_ushort);
unsafe extern "C" {
    pub static mut videocard: c_uchar;

    pub fn memset(dest: *mut c_void, c: i32, n: usize) -> *mut c_void;

    pub fn ports_cbRegister(
        start: c_uint,
        count: c_uint,
        readb: Option<ReadB>,
        readw: Option<ReadW>,
        writeb: Option<WriteB>,
        writew: Option<WriteW>,
        udata: *mut c_void,
    );
    pub fn timing_addTimer(
        callback: *mut c_void,
        data: *mut c_void,
        frequency: c_double,
        enabled: c_uchar,
    ) -> c_uint;

    pub fn pcspeaker_setGateState(spk: *mut PCSPEAKER_t, gate: c_uchar, value: c_uchar);
    pub fn pcspeaker_selectGate(spk: *mut PCSPEAKER_t, value: c_uchar);
    pub fn cpu_read(cpu: *mut CPU_t, addr: c_uint) -> c_uchar;
    pub fn cpu_write(cpu: *mut CPU_t, addr32: c_uint, value: c_uchar);
}

