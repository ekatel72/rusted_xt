#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

mod args;
mod chipset;
mod machine;
mod machine_defines;
mod memory;
mod modules;
mod ports;
mod rtc;
mod timing;
mod types;
mod utility;

extern crate mish;

use crate::args::{MachineId, apply_args};
use crate::chipset::i8259::{I8259_t, i8259_doirq};
use crate::machine::machine_init;
use crate::machine_defines::MACHINE_t;
use crate::memory::memory_init;
use crate::modules::audio::sdlaudio::{sdlaudio_init, sdlaudio_updateSampleTiming};
use crate::modules::disk::biosdisk::{biosdisk, bootdrive};
use crate::modules::video::sdlconsole::{
    SDLCONSOLE_EVENT_DEBUG_1, SDLCONSOLE_EVENT_DEBUG_2, SDLCONSOLE_EVENT_KEY, SDLCONSOLE_EVENT_QUIT,
};
use crate::modules::video::sdlconsole::{sdlconsole_getScancode, sdlconsole_init, sdlconsole_loop};
use crate::ports::ports_init;
use crate::timing::{TIMING_DISABLED, TIMING_ENABLED, timing_addTimer, timing_init};
use crate::timing::{timing_loop, timing_timerDisable, timing_timerEnable};
use crate::types::{CPU_t, STR_TITLE, STR_VERSION, VideoType};
use clap::Parser;
use core::mem::zeroed;
use std::ffi::{CStr, c_char, c_double, c_uchar, c_uint, c_ulong, c_void};
use std::ptr::null_mut;

pub static mut usemachine: MachineId = MachineId::GenericXt;
pub static mut title: [c_char; 64] = [0; 64]; //assuming 64 isn't safe if somebody starts messing with STR_TITLE and STR_VERSION
pub static mut ops: c_ulong = 0;
pub static mut baudrate: c_uint = 115200;
pub static mut ramsize: c_uint = 640;
pub static mut instructionsperloop: c_uint = 100;
pub static mut cpuLimitTimer: c_uint = 0;
pub static mut videocard: Option<VideoType> = None;
pub static mut showMIPS: bool = false;
pub static mut goCPU: bool = true;
pub static mut limitCPU: c_uchar = 0;
pub static mut speed: c_double = 0.0;
pub static mut running: c_uchar = 1;
pub static mut machine: MACHINE_t = unsafe { zeroed::<MACHINE_t>() };

unsafe extern "C" {
    pub fn cpu_read(cpu: *mut CPU_t, addr: u32) -> u8;
    pub fn cpu_readw(cpu: *mut CPU_t, addr: u32) -> u16;
    pub fn cpu_write(cpu: *mut CPU_t, addr32: u32, value: u8);
    pub fn cpu_writew(cpu: *mut CPU_t, addr32: u32, value: u16);
    pub fn cpu_intcall(cpu: *mut CPU_t, intnum: u8);
    pub fn cpu_reset(cpu: *mut CPU_t);
    pub fn cpu_interruptCheck(cpu: *mut CPU_t, i8259: *mut I8259_t);
    pub fn cpu_exec(cpu: *mut CPU_t, execloops: u32);
    pub fn port_write(cpu: *mut CPU_t, portnum: u16, value: u8);
    pub fn port_writew(cpu: *mut CPU_t, portnum: u16, value: u16);
    pub fn port_read(cpu: *mut CPU_t, portnum: u16) -> u8;
    pub fn port_readw(cpu: *mut CPU_t, portnum: u16) -> u16;
}

fn optimer(_: *mut c_void) {
    unsafe {
        ops /= 10000;
        if showMIPS {
            println!("{}.{} MIPS          \n", ops / 10, ops % 10);
        }
        ops = 0;
    }
}
fn cputimer(_: *mut c_void) {
    unsafe {
        goCPU = true;
    }
}

fn setspeed(mhz: c_double) {
    unsafe {
        if mhz > 0.0 {
            speed = mhz;
            instructionsperloop = ((speed * 1000000.0) / 140000.0) as c_uint;
            limitCPU = 1;
            println!(
                "[MACHINE] Throttling speed to approximately a {:02} MHz 8088 ({} instructions/sec)\n",
                speed,
                instructionsperloop * 10000
            );
            timing_timerEnable(cpuLimitTimer);
        } else {
            speed = 0.0;
            instructionsperloop = 100;
            limitCPU = 0;
            timing_timerDisable(cpuLimitTimer);
        }
    }
}

fn main() {
    unsafe {
        let mut curloop: c_uint = 0;
        let ttl = CStr::from_bytes_with_nul(STR_TITLE).unwrap();
        let ver = CStr::from_bytes_with_nul(STR_VERSION).unwrap();
        let mut ttl = format!(
            "{} v{} pre alpha",
            ttl.to_str().unwrap(),
            ver.to_str().unwrap()
        );
        title = *(ttl.as_mut_ptr() as *mut [c_uchar; 64]);

        println!("{} (c)2020 Mike Chambers\n", ttl);
        println!("[A portable, open source 80186 PC emulator]\n\n");

        ports_init();
        timing_init();
        memory_init();

        machine.pcap_if = -1;
        let args = crate::args::Args::parse();
        apply_args(&args, &mut machine);

        if sdlconsole_init(ttl.as_mut_ptr()) != 0 {
            panic!("[ERROR] SDL initialization failure");
        }
        if sdlaudio_init(&mut machine) != 0 {
            panic!("[WARNING] SDL audio initialization failure");
        }
        if machine_init(&mut machine, &usemachine) < 0 {
            panic!("[ERROR] Machine initialization failure");
        }

        if bootdrive == 0xFF {
            bootdrive = if biosdisk[2].inserted != 0 {
                0x80
            } else {
                0x00
            };
        }

        timing_addTimer(optimer as *mut c_void, null_mut(), 10.0, TIMING_ENABLED);
        cpuLimitTimer = timing_addTimer(
            cputimer as *mut c_void,
            null_mut(),
            10000.0,
            TIMING_DISABLED,
        );
        if speed > 0.0 {
            setspeed(speed);
        }
        while running != 0 {
            if limitCPU == 0 {
                goCPU = true;
            }
            if goCPU {
                cpu_interruptCheck(&mut machine.CPU, &mut machine.i8259);
                cpu_exec(&mut machine.CPU, instructionsperloop);
                ops += instructionsperloop as c_ulong;
                goCPU = false;
            }
            timing_loop();
            sdlaudio_updateSampleTiming();
            curloop += 1;
            if curloop == 100 {
                match sdlconsole_loop() {
                    SDLCONSOLE_EVENT_KEY => {
                        machine.KeyState.scancode = sdlconsole_getScancode();
                        machine.KeyState.isNew = 1;
                        i8259_doirq(&mut machine.i8259, 1);
                    }
                    SDLCONSOLE_EVENT_QUIT => running = 0,
                    SDLCONSOLE_EVENT_DEBUG_1 => {}
                    SDLCONSOLE_EVENT_DEBUG_2 => {}
                    _ => {}
                }
                curloop = 0;
            }
        }
    }
}
