#![no_std]

mod chipset;
mod modules;
mod types;
mod utility;

extern crate mish;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
    }
}
