#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::uart::{McrCb, UART};
use core::ffi::c_void;
use core::ptr;
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

pub const MOUSE_BUFFER_LEN: usize = 60;
pub const MOUSE_ACTION_MOVE: u8 = 0;
pub const MOUSE_ACTION_LEFT: u8 = 1;
pub const MOUSE_ACTION_RIGHT: u8 = 2;
pub const MOUSE_PRESSED: u8 = 0;

#[derive(Clone)]
pub struct MOUSE_t {
    pub left: u8,
    pub right: u8,
    pub uart: OnceCell<UART>,
    pub buf: [u8; MOUSE_BUFFER_LEN],
    pub bufpos: u8,
    pub lasttoggle: u8,
}

impl MOUSE_t {
    pub fn new() -> MOUSE_t {
        MOUSE_t {
            left: 0,
            right: 0,
            uart: OnceCell::new(),
            buf: [0; MOUSE_BUFFER_LEN], //room for six events
            bufpos: 0,
            lasttoggle: 0,
        }
    }

    pub fn init(mouse: *mut MOUSE_t, uart: UART) {
        unsafe {
            let _ = (*mouse).uart.set(uart);
        }
    }

    pub fn togglereset(mouse: *mut MOUSE_t) -> McrCb {
        Rc::new(RefCell::new(move |_, value| unsafe {
            if ((*mouse).lasttoggle != 0x03) && ((value & 0x03) == 0x03) {
                (*mouse).bufpos = 0;
                (*mouse).addbuf('M' as u8);
            }
            (*mouse).lasttoggle = value & 0x03;
        }))
    }

    pub fn rxpoll(mouse: *mut MOUSE_t) -> Box<dyn FnMut()> {
        let mut uart = unsafe { (*mouse).uart.clone() };
        Box::new(move || unsafe {
            if (*mouse).uart.get().is_none() {
                return;
            };
            let uart = uart.get_mut().unwrap();
            if uart.rxnew() != 0 {
                return;
            };
            if (*mouse).bufpos == 0 {
                return;
            };

            uart.rxdata((*mouse).buf[0]);
            let dst = (*mouse).buf.as_mut_ptr() as *mut c_void;
            let src = ((*mouse).buf.as_ptr() as *mut c_void).add(1);
            ptr::copy(src, dst, MOUSE_BUFFER_LEN - 1);
            (*mouse).bufpos -= 1;
        })
    }

    pub fn action(mouse: *mut MOUSE_t, action: u8, state: u8, xrel: i32, yrel: i32) {
        unsafe {
            if (*mouse).uart.get().is_none() {
                return;
            }

            match action {
                MOUSE_ACTION_MOVE => {}
                MOUSE_ACTION_LEFT => {
                    (*mouse).left = if state == MOUSE_PRESSED { 1 } else { 0 };
                }
                MOUSE_ACTION_RIGHT => {
                    (*mouse).right = if state == MOUSE_PRESSED { 1 } else { 0 };
                }
                _ => {}
            }
            let v1 = if (*mouse).left != 0 { 0x20 } else { 0x00 };
            let v2 = if (*mouse).right != 0 { 0x10 } else { 0x00 };
            (*mouse)
                .addbuf(0x40 | ((yrel as u8 & 0xC0) >> 4) | ((xrel as u8 & 0xC0) >> 6) | v1 | v2);
            (*mouse).addbuf(xrel as u8 & 0x3F);
            (*mouse).addbuf(yrel as u8 & 0x3F);
        }
    }

    fn addbuf(&mut self, value: u8) {
        if self.bufpos >= MOUSE_BUFFER_LEN as u8 {
            return;
        }

        self.buf[self.bufpos as usize] = value;
        self.bufpos += 1;
    }
}
