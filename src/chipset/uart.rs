use crate::cpu::ports::{PortsCalleeId, PortsPair};
use crate::cpu::types::CPU_t;
use core::ffi::c_void;
use core::option::Option;
use std::cell::RefCell;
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

pub struct Ins8250 {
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
}

pub type Uart = Ins8250;
impl Ins8250 {
    pub fn new() -> Uart {
        Uart {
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
        }
    }

    pub fn init(
        &mut self,
        cpu: *mut CPU_t,
        base: u16,
        irq: u8,
        tx: Option<TxCb>,
        udata: *mut c_void,
        mcr: Option<McrCb>,
        udata2: *mut c_void,
    ) {
        unsafe {
            self.irq = irq;
            self.udata = udata;
            self.txCb = tx;
            self.udata2 = udata2;
            self.mcrCb = mcr;
            self.msr = 0x30;

            let start: u16 = base;
            let range = start..(start + NUM_PORTS as u16);
            let read8_pair: PortsPair = (range.clone(), PortsCalleeId::UartReadPort);
            let write8_pair: PortsPair = (range, PortsCalleeId::UartWritePort);
            (*cpu).reqister_ranges(read8_pair, Some(write8_pair));
        }
    }

    //5, 6, 7, or 8 bit words based on bits 1-0 in LCR
    pub fn rxdata(&mut self, value: u8) -> Option<u8> {
        self.rx = value;
        self.rxnew = 1;
        let mut result: Option<u8> = None;
        if self.ien & UART_IRQ_RX_ENABLE != 0 {
            self.pendirq |= UART_PENDING_RX;
            let irq = self.irq;
            result = Some(irq);
        }
        result
    }

    pub fn rxnew(&self) -> u8 {
        self.rxnew
    }

    pub fn writeport(&mut self, portnum: u16, value: u8) -> Option<u8> {
        let mut i8259_irq: Option<u8> = None;
        match portnum & 0x07 {
            0x00 => {
                if self.dlab == 0 {
                    self.tx = value & UART_WORDMASK[(self.lcr & 0x03) as usize];
                    if self.mcr & 0x10 != 0 {
                        //loopback mode
                        let tx = self.tx;
                        if let Some(irq) = self.rxdata(tx) {
                            i8259_irq = Some(irq);
                        }
                    } else {
                        if let Some(func) = self.txCb {
                            func(self.udata, self.tx);
                            if self.ien & UART_IRQ_TX_ENABLE != 0 {
                                self.pendirq |= UART_PENDING_TX;
                                let irq = self.irq;
                                i8259_irq = Some(irq);
                            }
                            if self.ien & UART_IRQ_LSR_ENABLE != 0 {
                                self.pendirq |= UART_PENDING_LSR;
                                let irq = self.irq;
                                i8259_irq = Some(irq);
                            }
                        }
                    }
                } else {
                    self.divisor = self.divisor & 0xFF00 | value as u16;
                }
            }
            0x01 => {
                //IEN
                if self.dlab == 0 {
                    self.ien = value;
                } else {
                    self.divisor = self.divisor & 0x00FF | (value as u16) << 8;
                }
            }
            0x03 => {
                //LCR
                self.lcr = value;
                self.dlab = value >> 7;
            }
            0x04 => {
                //MCR
                self.mcr = value;
                let udata2 = self.udata2;
                if let Some(mcrCb) = self.mcrCb.as_mut() {
                    mcrCb.borrow_mut()(udata2, value);
                }
            }
            0x07 => {
                self.scratch = value;
            }
            _ => {}
        }
        i8259_irq
    }

    pub fn readport(&mut self, portnum: u16) -> (u8, Option<u8>) {
        let mut ret: (u8, Option<u8>) = (0, None);

        match portnum & 0x07 {
            0x00 => {
                ret.0 = if self.dlab == 0 {
                    self.rxnew = 0;
                    self.pendirq &= !UART_PENDING_RX;
                    if self.ien & UART_IRQ_LSR_ENABLE != 0 {
                        self.pendirq |= UART_PENDING_LSR;
                        let irq = self.irq;
                        ret.1 = Some(irq);
                    }
                    self.rx
                } else {
                    self.divisor as u8
                };
            }
            0x01 => {
                //IEN
                ret.0 = if self.dlab == 0 {
                    self.ien
                } else {
                    (self.divisor >> 8) as u8
                };
            }
            0x02 => {
                //IIR
                ret.0 = if self.pendirq != 0 { 0x00 } else { 0x01 };
                match self.pendirq {
                    v if v & UART_PENDING_LSR != 0 => ret.0 |= 0x06,
                    v if v & UART_PENDING_RX != 0 => ret.0 |= 0x04,
                    v if v & UART_PENDING_TX != 0 => {
                        ret.0 |= 0x02;
                        self.pendirq &= !UART_PENDING_TX;
                    }
                    v if v & UART_PENDING_MSR != 0 => {} //nothing to do
                    _ => {}
                }
                if self.pendirq != 0 {
                    let irq = self.irq;
                    ret.1 = Some(irq);
                }
            }
            0x03 => {
                //LCR
                ret.0 = self.lcr;
            }
            0x04 => {
                //MCR
                ret.0 = self.mcr;
            }
            0x05 => {
                //LSR
                ret.0 = 0x60; //transmit register always report empty in emulator
                ret.0 |= if self.rxnew != 0 { 0x01 } else { 0x00 };
                self.pendirq &= !UART_PENDING_LSR;
            }
            0x06 => {
                //MSR
                ret.0 = self.msr & 0xF0;
                //calculate deltas:
                ret.0 |= if (self.msr & 0x80) != (self.lastmsr & 0x80) {
                    0x08
                } else {
                    0x00
                };
                ret.0 |= if (self.msr & 0x20) != (self.lastmsr & 0x20) {
                    0x02
                } else {
                    0x00
                };
                ret.0 |= if (self.msr & 0x10) != (self.lastmsr & 0x10) {
                    0x01
                } else {
                    0x00
                };
                self.lastmsr = self.msr;
                self.pendirq &= !UART_PENDING_MSR;
            }
            0x07 => {
                ret.0 = 0xFF; // uart->scratch;
            }
            _ => {}
        }
        ret
    }
}
