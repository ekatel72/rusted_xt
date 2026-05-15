#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

mod args;
mod chipset;
mod cpu;
mod machine;
mod machine_accessor;
mod memory_map;
mod modules;
mod rtc;
mod sdl_timing;
mod speed_control;
mod timing;
mod types;

extern crate mish;

use crate::args::apply_args;
use crate::cpu::exec::cpu_exec;
use crate::cpu::instruction_set::cpu_interruptCheck;
use crate::machine::Machine;
use crate::modules::audio::sdlaudio::SdlAudio;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::modules::video::sdlconsole::{
    SDLCONSOLE_EVENT_DEBUG_1, SDLCONSOLE_EVENT_DEBUG_2, SDLCONSOLE_EVENT_KEY, SDLCONSOLE_EVENT_QUIT,
};
use crate::modules::video::vga::{vga_render, vga_texture_data};
use crate::sdl_timing::SdlTiming;
use crate::types::{STR_TITLE, STR_VERSION};
use anyhow::Result;
use clap::Parser;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn machine_loop(running: Arc<Mutex<bool>>, mut machine: Machine, limitCPU: bool) -> impl FnMut() {
    move || {
        while *running.lock().unwrap() {
            let mut i8259 = machine.i8259_clone();
            let mut spd_ctrl = machine.spd_ctrl_clone();
            let mut timing = machine.timing_clone();
            {
                let mut machine = machine.0.lock().unwrap();
                if !limitCPU {
                    spd_ctrl.set_goCPU(true);
                }
                let goCPU = spd_ctrl.goCPU();
                if goCPU {
                    cpu_interruptCheck(&mut *machine, &mut i8259);
                    cpu_exec(&mut *machine);
                    spd_ctrl.add_ops();
                    spd_ctrl.set_goCPU(false);
                }
                timing.tick(&mut machine);
                vga_render();
            }
        }
    }
}

fn main() -> Result<()> {
    unsafe {
        let mut machine = Machine::new();
        let running = machine.running_clone();
        let title = format!("{} v{} pre alpha", STR_TITLE, STR_VERSION);

        println!("{} (c)2020 Mike Chambers\n", &title);
        println!("[A portable, open source 80186 PC emulator]\n\n");

        let args = crate::args::Args::parse();
        apply_args(&args, &mut machine)?;

        let mut sdl_timing = SdlTiming::new();
        let mut console = SdlConsole::build(title, &mut machine, sdl_timing.clone());
        let mut sdl_audio = SdlAudio::new();
        machine.init(console.clone());
        SdlAudio::init(&mut sdl_audio, sdl_timing.clone());

        let mut timing = machine.timing_clone();
        let mut spd_ctrl = machine.spd_ctrl_clone();
        timing.addTimer(spd_ctrl.optimer(), 10.0, true);
        let cpuLimitTimer = timing.addTimer(spd_ctrl.cputimer(), 10000.0, false);
        spd_ctrl.set_cpuLimitTimer(cpuLimitTimer);
        let limitCPU: bool = spd_ctrl.set_speed(&mut machine.0.lock().unwrap());
        thread::spawn(machine_loop(running.clone(), machine.clone(), limitCPU));
        let mut curloop: u32 = 0;

        while *running.lock().unwrap() {
            {
                let mut machine = machine.0.lock().unwrap();
                sdl_timing.tick(&mut *machine);
                if let Some((pixels, w, h, stride)) = vga_texture_data() {
                    console.blit(pixels, w, h, stride);
                }
                machine.update_sample_timing(&mut sdl_audio);
                curloop += 1;
                if curloop == 100 {
                    let evt = console.poll_event();
                    match evt {
                        SDLCONSOLE_EVENT_KEY => {
                            machine.set_scancode(console.scancode());
                            machine.do_irq_i8259(1);
                        }
                        SDLCONSOLE_EVENT_QUIT => *running.lock().unwrap() = false,
                        SDLCONSOLE_EVENT_DEBUG_1 => {}
                        SDLCONSOLE_EVENT_DEBUG_2 => {}
                        _ => {}
                    }
                    curloop = 0;
                }
            }
            thread::sleep(Duration::from_millis(1));
        }
        console.destroy_all();
        Ok(())
    }
}
