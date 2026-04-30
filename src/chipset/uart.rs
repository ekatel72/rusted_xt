#![allow(non_snake_case)]

use crate::chipset::i8259::{I8259_t, i8259_doirq};
use crate::ports::ports_cbRegister;
use crate::types::{ReadB, WriteB};
use core::ffi::{c_char, c_uchar, c_uint, c_ushort, c_void};
use core::option::Option;
use std::ptr::{null_mut, write_bytes};

const UART_IRQ_TX_ENABLE: c_uchar = 2;
const UART_PENDING_TX: c_uchar = 2;
const UART_IRQ_LSR_ENABLE: c_uchar = 4;
const UART_PENDING_LSR: c_uchar = 8;
const UART_PENDING_RX: c_uchar = 1;
const UART_PENDING_MSR: c_uchar = 4;
const UART_IRQ_RX_ENABLE: c_uchar = 1;

pub type TxCb = unsafe extern "C" fn(arg1: *mut c_void, arg2: c_uchar);
pub type McrCb = unsafe extern "C" fn(arg1: *mut c_void, arg2: c_uchar);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct UART_t {
    pub rx: c_uchar,
    pub tx: c_uchar,
    pub rxnew: c_uchar,
    pub dlab: c_uchar,
    pub ien: c_uchar,
    pub iir: c_uchar,
    pub lcr: c_uchar,
    pub mcr: c_uchar,
    pub lsr: c_uchar,
    pub msr: c_uchar,
    pub lastmsr: c_uchar,
    pub scratch: c_uchar,
    pub divisor: c_ushort,
    pub irq: c_uchar,
    pub pendirq: c_uchar,
    pub udata: *mut c_void,
    pub udata2: *mut c_void,
    pub txCb: Option<TxCb>,
    pub mcrCb: Option<McrCb>,
    pub i8259: *mut I8259_t,
}

//5, 6, 7, or 8 bit words based on bits 1-0 in LCR
const UART_WORDMASK: [c_uchar; 4] = [0x1F, 0x3F, 0x7F, 0xFF];

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uart_writeport(uart: *mut c_void, addr: c_uint, value: c_uchar) {
    unsafe {
        let uart = uart as *mut UART_t;
        match addr & 0x07 {
            0x00 => {
                if (*uart).dlab == 0 {
                    (*uart).tx = value & UART_WORDMASK[((*uart).lcr & 0x03) as usize];
                    if (*uart).mcr & 0x10 != 0 {
                        //loopback mode
                        uart_rxdata(uart, (*uart).tx);
                    } else {
                        if let Some(func) = (*uart).txCb {
                            func((*uart).udata, (*uart).tx);
                            if (*uart).ien & UART_IRQ_TX_ENABLE != 0 {
                                (*uart).pendirq |= UART_PENDING_TX;
                                i8259_doirq((*uart).i8259, (*uart).irq);
                            }
                            if (*uart).ien & UART_IRQ_LSR_ENABLE != 0 {
                                (*uart).pendirq |= UART_PENDING_LSR;
                                i8259_doirq((*uart).i8259, (*uart).irq);
                            }
                        }
                    }
                } else {
                    (*uart).divisor = (*uart).divisor & 0xFF00 | value as c_ushort;
                }
            }
            0x01 => {
                //IEN
                if (*uart).dlab == 0 {
                    (*uart).ien = value;
                } else {
                    (*uart).divisor = (*uart).divisor & 0x00FF | (value as c_ushort) << 8;
                }
            }
            0x03 => {
                //LCR
                (*uart).lcr = value;
                (*uart).dlab = value >> 7;
            }
            0x04 => {
                //MCR
                (*uart).mcr = value;
                if let Some(func) = (*uart).mcrCb {
                    func((*uart).udata2, value);
                }
            }
            0x07 => {
                (*uart).scratch = value;
            }
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uart_readport(uart: *mut c_void, addr: c_uint) -> c_uchar {
    unsafe {
        let mut ret: c_char = 0; // xFF;
        let uart = uart as *mut UART_t;

        match addr & 0x07 {
            0x00 => {
                ret = if (*uart).dlab == 0 {
                    (*uart).rxnew = 0;
                    (*uart).pendirq &= !UART_PENDING_RX;
                    if (*uart).ien & UART_IRQ_LSR_ENABLE != 0 {
                        (*uart).pendirq |= UART_PENDING_LSR;
                        i8259_doirq((*uart).i8259, (*uart).irq);
                    }
                    (*uart).rx
                } else {
                    (*uart).divisor as c_char
                };
            }
            0x01 => {
                //IEN
                ret = if (*uart).dlab == 0 {
                    (*uart).ien
                } else {
                    ((*uart).divisor >> 8) as c_char
                };
            }
            0x02 => {
                //IIR
                ret = if (*uart).pendirq != 0 { 0x00 } else { 0x01 };
                match (*uart).pendirq {
                    v if v & UART_PENDING_LSR != 0 => ret |= 0x06,
                    v if v & UART_PENDING_RX != 0 => ret |= 0x04,
                    v if v & UART_PENDING_TX != 0 => {
                        ret |= 0x02;
                        (*uart).pendirq &= !UART_PENDING_TX;
                    }
                    v if v & UART_PENDING_MSR != 0 => {} //nothing to do
                    _ => {}
                }
                if (*uart).pendirq != 0 {
                    i8259_doirq((*uart).i8259, (*uart).irq);
                }
            }
            0x03 => {
                //LCR
                ret = (*uart).lcr;
            }
            0x04 => {
                //MCR
                ret = (*uart).mcr;
            }
            0x05 => {
                //LSR
                ret = 0x60; //transmit register always report empty in emulator
                ret |= if (*uart).rxnew != 0 { 0x01 } else { 0x00 };
                (*uart).pendirq &= !UART_PENDING_LSR;
            }
            0x06 => {
                //MSR
                ret = (*uart).msr & 0xF0;
                //calculate deltas:
                ret |= if ((*uart).msr & 0x80) != ((*uart).lastmsr & 0x80) {
                    0x08
                } else {
                    0x00
                };
                ret |= if ((*uart).msr & 0x20) != ((*uart).lastmsr & 0x20) {
                    0x02
                } else {
                    0x00
                };
                ret |= if ((*uart).msr & 0x10) != ((*uart).lastmsr & 0x10) {
                    0x01
                } else {
                    0x00
                };
                (*uart).lastmsr = (*uart).msr;
                (*uart).pendirq &= !UART_PENDING_MSR;
            }
            0x07 => {
                ret = 0xFF; // uart->scratch;
            }
            _ => {}
        }
        return ret;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uart_rxdata(uart: *mut UART_t, value: c_uchar) {
    unsafe {
        (*uart).rx = value;
        (*uart).rxnew = 1;
        if (*uart).ien & UART_IRQ_RX_ENABLE != 0 {
            (*uart).pendirq |= UART_PENDING_RX;
            i8259_doirq((*uart).i8259, (*uart).irq);
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uart_init(
    uart: *mut UART_t,
    i8259: *mut I8259_t,
    base: c_ushort,
    irq: c_uchar,
    tx: Option<TxCb>,
    udata: *mut c_void,
    mcr: Option<McrCb>,
    udata2: *mut c_void,
) {
    unsafe {
        write_bytes(uart, 0, 1);
        (*uart).i8259 = i8259;
        (*uart).irq = irq;
        (*uart).udata = udata;
        (*uart).txCb = tx;
        (*uart).udata2 = udata2;
        (*uart).mcrCb = mcr;
        (*uart).msr = 0x30;
        ports_cbRegister(
            base as c_uint,
            8,
            uart_readport as *mut ReadB,
            null_mut(),
            uart_writeport as *mut WriteB,
            null_mut(),
            uart as *mut c_void,
        );
    }
}
