#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

mod args;
mod chipset;
mod cpu;
mod machine;
mod machine_accessor;
mod modules;
mod rtc;
mod sdl_timing;
mod speed_control;
mod timing;
mod types;

extern crate mish;
extern crate sdl2;

use crate::args::apply_args;
use crate::cpu::exec::cpu_exec;
use crate::cpu::instruction_set::cpu_interruptCheck;
use crate::machine::Machine;
use crate::modules::audio::sdlaudio::SdlAudio;
use crate::modules::video::sdlconsole::ConsoleEventType;
use crate::modules::video::sdlconsole::SdlConsole;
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
                let callees = machine.timing.update();
                machine.tick_machine(callees);
                machine.vga.render();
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
        let context = sdl2::init().unwrap();
        let mut console = SdlConsole::build(title, sdl_timing.clone(), context.clone());
        let mut sdl_audio = SdlAudio::new();
        machine.init();
        SdlAudio::init(&mut sdl_audio, sdl_timing.clone(), context.clone());

        let mut timing = machine.timing_clone();
        machine.0.lock().unwrap().spd_ctrl.init(&mut timing);
        let speed = machine.0.lock().unwrap().speed;
        let (limitCPU, timer) = machine.0.lock().unwrap().spd_ctrl.set_speed(speed);
        if let Some(timer_id) = timer {
            timing.timerEnable(timer_id);
        }

        thread::spawn(machine_loop(
            running.clone(),
            interrupt.clone(),
            machine.clone(),
            limitCPU,
        ));

        while *running.read().unwrap() {
            let callees = sdl_timing.update();
            if !callees.is_empty() {
                *interrupt.write().unwrap() = true;
                if let Ok(mut machine) = machine.0.lock() {
                    sdl_timing.tick(callees, &mut *machine, &mut console, &mut sdl_audio);
                    if let Some((pixels, stride)) = machine.vga.texture_data() {
                        console.blit(pixels, stride);
                    }
                    machine.update_sample_timing(&mut sdl_audio);
                    let evt = console.poll_event();
                    match evt.type_ {
                        ConsoleEventType::Quit => *running.write().unwrap() = false,
                        ConsoleEventType::EventKey => {
                            machine.set_scancode(console.scancode());
                            machine.do_irq_i8259(1);
                        }
                        ConsoleEventType::MouseMove
                        | ConsoleEventType::MouseLeft
                        | ConsoleEventType::MouseRight => {
                            machine.mouse.action(evt);
                        }
                        _ => {}
                    }
                    *interrupt.write().unwrap() = false;
                }
            }
            thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }
}
