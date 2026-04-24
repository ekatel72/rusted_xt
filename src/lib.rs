#![no_std]
#![allow(rust_2024_compatibility)]

mod chipset;
mod modules;
mod types;
mod utility;
mod rtc;
mod memory;
mod ports;
mod timing;
mod machine;
mod machine_defines;

extern crate mish;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
    }
}
