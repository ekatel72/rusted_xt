use crate::chipset::uart::Uart;
use crate::modules::video::sdlconsole::{ConsoleEvent, ConsoleEventType};
use core::ffi::c_void;
use core::ptr;

pub const MOUSE_BUFFER_LEN: usize = 60;

pub struct MouseResponse {
    pub rxdata_uart_index: Option<usize>,
    pub rxdata_value: u8,
}

pub struct Mouse {
    left_pressed: bool,
    right_pressed: bool,
    uart_index: Option<usize>,
    buf: [u8; MOUSE_BUFFER_LEN],
    bufpos: u8,
    lasttoggle: u8,
}

impl Mouse {
    pub fn new() -> Mouse {
        Mouse {
            left_pressed: false,
            right_pressed: false,
            uart_index: None,
            buf: [0; MOUSE_BUFFER_LEN], //room for six events
            bufpos: 0,
            lasttoggle: 0,
        }
    }

    pub fn init(&mut self, uart_index: usize) {
        self.uart_index = Some(uart_index);
    }

    pub fn toggle_reset(&mut self, value: u8) {
        if (self.lasttoggle != 0x03) && ((value & 0x03) == 0x03) {
            self.bufpos = 0;
            self.addbuf('M' as u8);
        }
        self.lasttoggle = value & 0x03;
    }

    pub fn action(&mut self, con_evt: ConsoleEvent) {
        if self.uart_index.is_none() {
            return;
        }
        match con_evt.type_ {
            ConsoleEventType::MouseLeft => {
                self.left_pressed = con_evt.btn_pressed;
            }
            ConsoleEventType::MouseRight => {
                self.right_pressed = con_evt.btn_pressed;
            }
            _ => {}
        }
        let v1 = if self.left_pressed { 0x20 } else { 0x00 };
        let v2 = if self.right_pressed { 0x10 } else { 0x00 };
        self.addbuf(
            0x40 | ((con_evt.y_rel as u8 & 0xC0) >> 4)
                | ((con_evt.x_rel as u8 & 0xC0) >> 6)
                | v1
                | v2,
        );
        self.addbuf(con_evt.x_rel as u8 & 0x3F);
        self.addbuf(con_evt.y_rel as u8 & 0x3F);
    }

    pub fn tick(&mut self, uart: &[Uart; 2usize]) -> MouseResponse {
        unsafe {
            let mut response = MouseResponse {
                rxdata_uart_index: None,
                rxdata_value: 0,
            };
            let uidx = self.uart_index.unwrap();
            if uart[uidx].rxnew() != 0 {
                return response;
            };
            if self.bufpos == 0 {
                return response;
            };

            response.rxdata_uart_index = Some(uidx);
            response.rxdata_value = self.buf[0];
            let dst = self.buf.as_mut_ptr() as *mut c_void;
            let src = (self.buf.as_ptr() as *mut c_void).add(1);
            ptr::copy(src, dst, MOUSE_BUFFER_LEN - 1);
            self.bufpos -= 1;
            response
        }
    }

    fn addbuf(&mut self, value: u8) {
        if self.bufpos >= MOUSE_BUFFER_LEN as u8 {
            return;
        }
        let pos = self.bufpos as usize;
        self.buf[pos] = value;
        self.bufpos += 1;
    }
}
