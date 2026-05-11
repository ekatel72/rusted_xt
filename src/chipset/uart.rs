#![allow(non_snake_case)]

use crate::chipset::i8259::I8259;
use crate::cpu::types::CPU_t;
use crate::types::{ReadB, WriteB};
use core::ffi::c_void;
use core::option::Option;
use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::ptr::null_mut;
use std::rc::Rc;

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
pub type McrCb = Rc<RefCell<dyn FnMut(*mut c_void, u8)>>;

#[derive(Clone)]
pub struct UART_t {
    rx: u8,
    tx: u8,
    rxnew: u8,
    dlab: u8,
    ien: u8,
    lcr: u8,
    mcr: u8,
    msr: u8,
    lastmsr: u8,
    scratch: u8,
    divisor: u16,
    irq: u8,
    pendirq: u8,
    udata: *mut c_void,
    udata2: *mut c_void,
    txCb: Option<TxCb>,
    mcrCb: Option<McrCb>,
    i8259: OnceCell<I8259>,
}

#[derive(Clone)]
pub struct UART(Rc<RefCell<UART_t>>);
impl UART {
    pub fn new() -> UART {
        UART(Rc::new(RefCell::new(UART_t {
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
        })))
    }

    pub fn init(
        &mut self,
        cpu: *mut CPU_t,
        i8259: I8259,
        base: u16,
        irq: u8,
        tx: Option<TxCb>,
        udata: *mut c_void,
        mcr: Option<McrCb>,
        udata2: *mut c_void,
    ) {
        unsafe {
            let cloned = self.clone();
            let mut ref_mut = cloned.0.borrow_mut();
            let _ = ref_mut.i8259.set(i8259);
            ref_mut.irq = irq;
            ref_mut.udata = udata;
            ref_mut.txCb = tx;
            ref_mut.udata2 = udata2;
            ref_mut.mcrCb = mcr;
            ref_mut.msr = 0x30;
            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.readport()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.writeport()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(base as u32, read_bs, read_ws, write_bs, write_ws);
        }
    }

    //5, 6, 7, or 8 bit words based on bits 1-0 in LCR
    pub fn rxdata(&mut self, value: u8) {
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.rx = value;
        ref_mut.rxnew = 1;
        if ref_mut.ien & UART_IRQ_RX_ENABLE != 0 {
            ref_mut.pendirq |= UART_PENDING_RX;
            let irq = ref_mut.irq;
            ref_mut.i8259.get_mut().unwrap().doirq(irq);
        }
    }

    pub fn rxnew(&self) -> u8 {
        self.0.borrow().rxnew
    }

    fn writeport(&mut self) -> WriteB {
        let cloned = self.clone();
        let mut cloned2 = self.clone();
        Rc::new(RefCell::new(move |addr, value| {
            let mut ref_mut = cloned.0.borrow_mut();
            match addr & 0x07 {
                0x00 => {
                    if ref_mut.dlab == 0 {
                        ref_mut.tx = value & UART_WORDMASK[(ref_mut.lcr & 0x03) as usize];
                        if ref_mut.mcr & 0x10 != 0 {
                            //loopback mode
                            cloned2.rxdata(ref_mut.tx);
                        } else {
                            if let Some(func) = ref_mut.txCb {
                                func(ref_mut.udata, ref_mut.tx);
                                if ref_mut.ien & UART_IRQ_TX_ENABLE != 0 {
                                    ref_mut.pendirq |= UART_PENDING_TX;
                                    let irq = ref_mut.irq;
                                    ref_mut.i8259.get_mut().unwrap().doirq(irq);
                                }
                                if ref_mut.ien & UART_IRQ_LSR_ENABLE != 0 {
                                    ref_mut.pendirq |= UART_PENDING_LSR;
                                    let irq = ref_mut.irq;
                                    ref_mut.i8259.get_mut().unwrap().doirq(irq);
                                }
                            }
                        }
                    } else {
                        ref_mut.divisor = ref_mut.divisor & 0xFF00 | value as u16;
                    }
                }
                0x01 => {
                    //IEN
                    if ref_mut.dlab == 0 {
                        ref_mut.ien = value;
                    } else {
                        ref_mut.divisor = ref_mut.divisor & 0x00FF | (value as u16) << 8;
                    }
                }
                0x03 => {
                    //LCR
                    ref_mut.lcr = value;
                    ref_mut.dlab = value >> 7;
                }
                0x04 => {
                    //MCR
                    ref_mut.mcr = value;
                    let udata2 = ref_mut.udata2;
                    if let Some(mcrCb) = ref_mut.mcrCb.as_mut() {
                        mcrCb.borrow_mut()(udata2, value);
                    }
                }
                0x07 => {
                    ref_mut.scratch = value;
                }
                _ => {}
            }
        }))
    }

    fn readport(&mut self) -> ReadB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |addr| {
            let mut ref_mut = cloned.0.borrow_mut();
            let mut ret: u8 = 0; // xFF;

            match addr & 0x07 {
                0x00 => {
                    ret = if ref_mut.dlab == 0 {
                        ref_mut.rxnew = 0;
                        ref_mut.pendirq &= !UART_PENDING_RX;
                        if ref_mut.ien & UART_IRQ_LSR_ENABLE != 0 {
                            ref_mut.pendirq |= UART_PENDING_LSR;
                            let irq = ref_mut.irq;
                            ref_mut.i8259.get_mut().unwrap().doirq(irq);
                        }
                        ref_mut.rx
                    } else {
                        ref_mut.divisor as u8
                    };
                }
                0x01 => {
                    //IEN
                    ret = if ref_mut.dlab == 0 {
                        ref_mut.ien
                    } else {
                        (ref_mut.divisor >> 8) as u8
                    };
                }
                0x02 => {
                    //IIR
                    ret = if ref_mut.pendirq != 0 { 0x00 } else { 0x01 };
                    match ref_mut.pendirq {
                        v if v & UART_PENDING_LSR != 0 => ret |= 0x06,
                        v if v & UART_PENDING_RX != 0 => ret |= 0x04,
                        v if v & UART_PENDING_TX != 0 => {
                            ret |= 0x02;
                            ref_mut.pendirq &= !UART_PENDING_TX;
                        }
                        v if v & UART_PENDING_MSR != 0 => {} //nothing to do
                        _ => {}
                    }
                    if ref_mut.pendirq != 0 {
                        let irq = ref_mut.irq;
                        ref_mut.i8259.get_mut().unwrap().doirq(irq);
                    }
                }
                0x03 => {
                    //LCR
                    ret = ref_mut.lcr;
                }
                0x04 => {
                    //MCR
                    ret = ref_mut.mcr;
                }
                0x05 => {
                    //LSR
                    ret = 0x60; //transmit register always report empty in emulator
                    ret |= if ref_mut.rxnew != 0 { 0x01 } else { 0x00 };
                    ref_mut.pendirq &= !UART_PENDING_LSR;
                }
                0x06 => {
                    //MSR
                    ret = ref_mut.msr & 0xF0;
                    //calculate deltas:
                    ret |= if (ref_mut.msr & 0x80) != (ref_mut.lastmsr & 0x80) {
                        0x08
                    } else {
                        0x00
                    };
                    ret |= if (ref_mut.msr & 0x20) != (ref_mut.lastmsr & 0x20) {
                        0x02
                    } else {
                        0x00
                    };
                    ret |= if (ref_mut.msr & 0x10) != (ref_mut.lastmsr & 0x10) {
                        0x01
                    } else {
                        0x00
                    };
                    ref_mut.lastmsr = ref_mut.msr;
                    ref_mut.pendirq &= !UART_PENDING_MSR;
                }
                0x07 => {
                    ret = 0xFF; // uart->scratch;
                }
                _ => {}
            }
            ret
        }))
    }
}
