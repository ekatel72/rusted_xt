#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::uart::McrCb;
use crate::machine::MACHINE_t;
use crate::timing::{TimerCallBack, TimerRequest};
use core::ffi::c_void;
use core::ptr;
use std::cell::RefCell;
use std::rc::Rc;

pub const MOUSE_BUFFER_LEN: usize = 60;
pub const MOUSE_ACTION_MOVE: u8 = 0;
pub const MOUSE_ACTION_LEFT: u8 = 1;
pub const MOUSE_ACTION_RIGHT: u8 = 2;
pub const MOUSE_PRESSED: u8 = 0;
pub const MOUSE_NEITHER: u32 = 2;
pub const MOUSE_UNPRESSED: u32 = 1;

#[derive(Clone)]
pub struct MOUSE_t {
    left: u8,
    right: u8,
    uart_index: Option<usize>,
    buf: [u8; MOUSE_BUFFER_LEN],
    bufpos: u8,
    lasttoggle: u8,
}

#[derive(Clone)]
pub struct MOUSE(Rc<RefCell<MOUSE_t>>);
impl MOUSE {
    pub fn new() -> MOUSE {
        MOUSE(Rc::new(RefCell::new(MOUSE_t {
            left: 0,
            right: 0,
            uart_index: None,
            buf: [0; MOUSE_BUFFER_LEN], //room for six events
            bufpos: 0,
            lasttoggle: 0,
        })))
    }

    pub fn init(&mut self, uart_index: usize) {
        self.0.borrow_mut().uart_index = Some(uart_index);
    }

    pub fn togglereset(&mut self) -> McrCb {
        let cloned = self.clone();
        let mut cloned2 = self.clone();
        Rc::new(RefCell::new(move |_, value| {
            let mut ref_mut = cloned.0.borrow_mut();
            if (ref_mut.lasttoggle != 0x03) && ((value & 0x03) == 0x03) {
                ref_mut.bufpos = 0;
                cloned2.addbuf('M' as u8);
            }
            ref_mut.lasttoggle = value & 0x03;
        }))
    }

    pub fn rxpoll(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |machine: &mut MACHINE_t| -> Option<TimerRequest> {
                unsafe {
                    let mut ref_mut = cloned.0.borrow_mut();
                    let uidx = ref_mut.uart_index.unwrap();
                    let mut uart = machine.UART[uidx].clone();
                    if uart.rxnew() != 0 {
                        return None;
                    };
                    if ref_mut.bufpos == 0 {
                        return None;
                    };

                    uart.rxdata(machine.i8259.clone(), ref_mut.buf[0]);
                    let dst = ref_mut.buf.as_mut_ptr() as *mut c_void;
                    let src = (ref_mut.buf.as_ptr() as *mut c_void).add(1);
                    ptr::copy(src, dst, MOUSE_BUFFER_LEN - 1);
                    ref_mut.bufpos -= 1;
                    None
                }
            },
        ))
    }

    pub fn action(&mut self, action: u8, state: u8, xrel: i32, yrel: i32) {
        let cloned = self.clone();
        let mut ref_mut = cloned.0.borrow_mut();
        if ref_mut.uart_index.is_none() {
            return;
        }

        match action {
            MOUSE_ACTION_MOVE => {}
            MOUSE_ACTION_LEFT => {
                ref_mut.left = if state == MOUSE_PRESSED { 1 } else { 0 };
            }
            MOUSE_ACTION_RIGHT => {
                ref_mut.right = if state == MOUSE_PRESSED { 1 } else { 0 };
            }
            _ => {}
        }
        let v1 = if ref_mut.left != 0 { 0x20 } else { 0x00 };
        let v2 = if ref_mut.right != 0 { 0x10 } else { 0x00 };
        self.addbuf(0x40 | ((yrel as u8 & 0xC0) >> 4) | ((xrel as u8 & 0xC0) >> 6) | v1 | v2);
        self.addbuf(xrel as u8 & 0x3F);
        self.addbuf(yrel as u8 & 0x3F);
    }

    fn addbuf(&mut self, value: u8) {
        let mut ref_mut = self.0.borrow_mut();
        if ref_mut.bufpos >= MOUSE_BUFFER_LEN as u8 {
            return;
        }

        let pos = ref_mut.bufpos as usize;
        ref_mut.buf[pos] = value;
        ref_mut.bufpos += 1;
    }
}
