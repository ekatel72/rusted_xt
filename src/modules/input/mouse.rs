#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

use crate::chipset::uart;
use crate::types::memmove;
use core::ffi::{c_int, c_uchar, c_void};
use core::ptr::null_mut;

pub const MOUSE_BUFFER_LEN: usize = 60;
pub const MOUSE_ACTION_MOVE: c_uchar = 0;
pub const MOUSE_ACTION_LEFT: c_uchar = 1;
pub const MOUSE_ACTION_RIGHT: c_uchar = 2;
pub const MOUSE_PRESSED: c_uchar = 0;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MOUSE_t {
    pub left: c_uchar,
    pub right: c_uchar,
}

static mut mouse_state: MOUSE_t = MOUSE_t { left: 0, right: 0 };
static mut mouse_uart: *mut uart::UART_t = null_mut();
static mut mouse_buf: [c_uchar; MOUSE_BUFFER_LEN] = [0; MOUSE_BUFFER_LEN]; //room for six events
static mut mouse_bufpos: c_uchar = 0;
static mut mouse_lasttoggle: c_uchar = 0;

#[unsafe(no_mangle)]
unsafe extern "C" fn mouse_addbuf(value: c_uchar) {
    unsafe {
        if mouse_bufpos >= MOUSE_BUFFER_LEN as c_uchar {
            return;
        }

        mouse_buf[mouse_bufpos as usize] = value;
        mouse_bufpos += 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouse_togglereset(_: *mut c_void, value: c_uchar) {
    unsafe {
        if (mouse_lasttoggle != 0x03) && ((value & 0x03) == 0x03) {
            mouse_bufpos = 0;
            mouse_addbuf('M' as c_uchar);
        }
        mouse_lasttoggle = value & 0x03;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouse_action(action: c_uchar, state: c_uchar, xrel: c_int, yrel: c_int) {
    unsafe {
        if mouse_uart == null_mut() {
            return;
        }

        match action {
            MOUSE_ACTION_MOVE => {}
            MOUSE_ACTION_LEFT => {
                mouse_state.left = if state == MOUSE_PRESSED { 1 } else { 0 };
            }
            MOUSE_ACTION_RIGHT => {
                mouse_state.right = if state == MOUSE_PRESSED { 1 } else { 0 };
            }
            _ => {}
        }
        let v1 = if mouse_state.left != 0 { 0x20 } else { 0x00 };
        let v2 = if mouse_state.right != 0 { 0x10 } else { 0x00 };
        mouse_addbuf(
            0x40 | ((yrel as c_uchar & 0xC0) >> 4) | ((xrel as c_uchar & 0xC0) >> 6) | v1 | v2,
        );
        mouse_addbuf(xrel as c_uchar & 0x3F);
        mouse_addbuf(yrel as c_uchar & 0x3F);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouse_rxpoll(_: *mut c_void) {
    unsafe {
        if mouse_uart == null_mut() {
            return;
        };
        if (*mouse_uart).rxnew != 0 {
            return;
        };
        if mouse_bufpos == 0 {
            return;
        };

        uart::uart_rxdata(mouse_uart, mouse_buf[0]);
        let dst = mouse_buf.as_mut_ptr() as *mut c_void;
        let src = (mouse_buf.as_ptr() as *mut c_void).add(1);
        memmove(dst, src, MOUSE_BUFFER_LEN - 1);
        mouse_bufpos -= 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouse_init(uart: *mut uart::UART_t) {
    unsafe {
        mouse_uart = uart;
    }
}
