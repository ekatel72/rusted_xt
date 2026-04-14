#![no_std]

mod chipset;
mod modules;
mod types;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
    }
}
