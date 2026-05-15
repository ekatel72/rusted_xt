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
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

fn machine_loop(
    running: Arc<RwLock<bool>>,
    interrupt: Arc<RwLock<bool>>,
    machine: Machine,
    limitCPU: bool,
) -> impl FnMut() {
    move || {
        let cloned = machine.clone();
        while *running.read().unwrap() {
            if *interrupt.read().unwrap() {
                continue;
            }
            if let Ok(mut machine) = cloned.0.lock() {
                if !limitCPU {
                    machine.spd_ctrl.set_goCPU(true);
                }
                let goCPU = machine.spd_ctrl.goCPU();
                if goCPU {
                    cpu_interruptCheck(&mut *machine);
                    cpu_exec(&mut *machine);
                    machine.spd_ctrl.add_ops();
                    machine.spd_ctrl.set_goCPU(false);
                }
                {
                    let mut timing = machine.timing.clone();
                    timing.tick(&mut machine);
                }
                vga_render();
            }
        }
    }
}

fn main() -> Result<()> {
    unsafe {
        let mut machine = Machine::new();
        let running = Arc::new(RwLock::new(true));
        let interrupt = Arc::new(RwLock::new(false));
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
        thread::spawn(machine_loop(
            running.clone(),
            interrupt.clone(),
            machine.clone(),
            limitCPU,
        ));

        while *running.read().unwrap() {
            if sdl_timing.update() {
                *interrupt.write().unwrap() = true;
                if let Ok(mut machine) = machine.0.lock() {
                    sdl_timing.run_callbacks(&mut *machine);
                    if let Some((pixels, w, h, stride)) = vga_texture_data() {
                        console.blit(pixels, w, h, stride);
                    }
                    machine.update_sample_timing(&mut sdl_audio);
                    let evt = console.poll_event();
                    match evt {
                        SDLCONSOLE_EVENT_KEY => {
                            machine.set_scancode(console.scancode());
                            machine.do_irq_i8259(1);
                        }
                        SDLCONSOLE_EVENT_QUIT => *running.write().unwrap() = false,
                        SDLCONSOLE_EVENT_DEBUG_1 => {}
                        SDLCONSOLE_EVENT_DEBUG_2 => {}
                        _ => {}
                    }
                    *interrupt.write().unwrap() = false;
                }
            }
            thread::sleep(Duration::from_millis(1));
        }
        console.destroy_all();
        Ok(())
    }
}
