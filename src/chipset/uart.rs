#![allow(non_snake_case)]

use crate::chipset::i8259::I8259;
use crate::ports::ports_cbRegister;
use crate::types::{ReadB, WriteB};
use core::ffi::c_void;
use core::option::Option;
use std::cell::OnceCell;
use std::collections::VecDeque;
use std::ptr::{null_mut, write_bytes};

const UART_IRQ_TX_ENABLE: u8 = 2;
const UART_PENDING_TX: u8 = 2;
const UART_IRQ_LSR_ENABLE: u8 = 4;
const UART_PENDING_LSR: u8 = 8;
const UART_PENDING_RX: u8 = 1;
const UART_PENDING_MSR: u8 = 4;
const UART_IRQ_RX_ENABLE: u8 = 1;
const UART_WORDMASK: [u8; 4] = [0x1F, 0x3F, 0x7F, 0xFF];
const NUM_PORTS: usize = 8;

pub type TxCb = fn(arg1: *mut c_void, arg2: u8);
pub type McrCb = Box<dyn FnMut(*mut c_void, u8)>;

pub struct UART_t {
    pub rx: u8,
    pub tx: u8,
    pub rxnew: u8,
    pub dlab: u8,
    pub ien: u8,
    pub lcr: u8,
    pub mcr: u8,
    pub msr: u8,
    pub lastmsr: u8,
    pub scratch: u8,
    pub divisor: u16,
    pub irq: u8,
    pub pendirq: u8,
    pub udata: *mut c_void,
    pub udata2: *mut c_void,
    pub txCb: Option<TxCb>,
    pub mcrCb: Option<McrCb>,
    pub i8259: OnceCell<I8259>,
}

impl UART_t {
    pub fn new() -> UART_t {
        UART_t {
            rx: 0,
            tx: 0,
            rxnew: 0,
            dlab: 0,
            ien: 0,
            lcr: 0,
            mcr: 0,
            msr: 0,
            lastmsr: 0,
            scratch: 0,
            divisor: 0,
            irq: 0,
            pendirq: 0,
            udata: null_mut(),
            udata2: null_mut(),
            txCb: None,
            mcrCb: None,
            i8259: OnceCell::new(),
        }
    }

    pub fn init(
        uart: *mut UART_t,
        i8259: I8259,
        base: u16,
        irq: u8,
        tx: Option<TxCb>,
        udata: *mut c_void,
        mcr: Option<McrCb>,
        udata2: *mut c_void,
    ) {
        unsafe {
            write_bytes(uart, 0, 1);
            let _ = (*uart).i8259.set(i8259);
            (*uart).irq = irq;
            (*uart).udata = udata;
            (*uart).txCb = tx;
            (*uart).udata2 = udata2;
            (*uart).mcrCb = mcr;
            (*uart).msr = 0x30;
            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(Self::readport(uart)));
                read_ws.push_back(None);
                write_bs.push_back(Some(Self::writeport(uart)));
                write_ws.push_back(None);
            }
            ports_cbRegister(base as u32, read_bs, read_ws, write_bs, write_ws);
        }
    }

    //5, 6, 7, or 8 bit words based on bits 1-0 in LCR
    pub fn rxdata(uart: *mut UART_t, value: u8) {
        unsafe {
            (*uart).rx = value;
            (*uart).rxnew = 1;
            if (*uart).ien & UART_IRQ_RX_ENABLE != 0 {
                (*uart).pendirq |= UART_PENDING_RX;
                (*uart).i8259.get_mut().unwrap().doirq((*uart).irq);
            }
        }
    }

    fn writeport(uart: *mut UART_t) -> WriteB {
        Box::new(move |addr, value| unsafe {
            match addr & 0x07 {
                0x00 => {
                    if (*uart).dlab == 0 {
                        (*uart).tx = value & UART_WORDMASK[((*uart).lcr & 0x03) as usize];
                        if (*uart).mcr & 0x10 != 0 {
                            //loopback mode
                            Self::rxdata(uart, (*uart).tx);
                        } else {
                            if let Some(func) = (*uart).txCb {
                                func((*uart).udata, (*uart).tx);
                                if (*uart).ien & UART_IRQ_TX_ENABLE != 0 {
                                    (*uart).pendirq |= UART_PENDING_TX;
                                    (*uart).i8259.get_mut().unwrap().doirq((*uart).irq);
                                }
                                if (*uart).ien & UART_IRQ_LSR_ENABLE != 0 {
                                    (*uart).pendirq |= UART_PENDING_LSR;
                                    (*uart).i8259.get_mut().unwrap().doirq((*uart).irq);
                                }
                            }
                        }
                    } else {
                        (*uart).divisor = (*uart).divisor & 0xFF00 | value as u16;
                    }
                }
                0x01 => {
                    //IEN
                    if (*uart).dlab == 0 {
                        (*uart).ien = value;
                    } else {
                        (*uart).divisor = (*uart).divisor & 0x00FF | (value as u16) << 8;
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
                    if let Some(func) = (*uart).mcrCb.as_mut() {
                        func((*uart).udata2, value);
                    }
                }
                0x07 => {
                    (*uart).scratch = value;
                }
                _ => {}
            }
        })
    }

    fn readport(uart: *mut UART_t) -> ReadB {
        Box::new(move |addr| unsafe {
            let mut ret: u8 = 0; // xFF;

            match addr & 0x07 {
                0x00 => {
                    ret = if (*uart).dlab == 0 {
                        (*uart).rxnew = 0;
                        (*uart).pendirq &= !UART_PENDING_RX;
                        if (*uart).ien & UART_IRQ_LSR_ENABLE != 0 {
                            (*uart).pendirq |= UART_PENDING_LSR;
                            (*uart).i8259.get_mut().unwrap().doirq((*uart).irq);
                        }
                        (*uart).rx
                    } else {
                        (*uart).divisor as u8
                    };
                }
                0x01 => {
                    //IEN
                    ret = if (*uart).dlab == 0 {
                        (*uart).ien
                    } else {
                        ((*uart).divisor >> 8) as u8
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
                        (*uart).i8259.get_mut().unwrap().doirq((*uart).irq);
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
            ret
        })
    }
}
