#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::{cell::RefCell, rc::Rc};

use crate::machine::MACHINE_t;

pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const SAMPLE_RATE: f64 = 48000.0;

#[derive(Debug, Copy, Clone)]
pub struct KEYSTATE_t {
    pub scancode: u8,
}

impl KEYSTATE_t {
    pub fn new() -> KEYSTATE_t {
        KEYSTATE_t { scancode: 0 }
    }
}

pub type ReadB = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32) -> u8>>;
pub type ReadW = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32) -> u16>>;
pub type WriteB = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32, u8)>>;
pub type WriteW = Rc<RefCell<dyn FnMut(&mut MACHINE_t, u32, u16)>>;
