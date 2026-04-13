#![allow(non_snake_case)]

use core::ffi::{c_void, c_uchar, c_ushort, c_uint, c_short, c_double};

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

}
