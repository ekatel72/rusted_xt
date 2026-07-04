#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

mod args;
mod machine;
mod sdl_timing;
mod sdlaudio;
mod sdlconsole;
mod speed_control;
mod types;

#[cfg(debug_assertions)]
mod cpu_logger;

extern crate mish;
extern crate sdl2;

use crate::args::apply_args;
use crate::machine::Machine;
use crate::sdl_timing::SdlTiming;
use crate::sdlaudio::SdlAudio;
use crate::sdlconsole::{ConsoleEventType, SdlConsole};
use crate::types::{STR_TITLE, STR_VERSION};
use anyhow::Result;
use clap::Parser;
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(debug_assertions)]
static LOGGING_ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(debug_assertions)]
static LOGFILE_OUTPUT_ENABLED: AtomicBool = AtomicBool::new(false);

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
                    machine.check_interruption();
                    machine.execute_cpu();
                    machine.spd_ctrl.add_ops();
                    machine.spd_ctrl.set_goCPU(false);
                }
                let callees = machine.databus.update_timing();
                machine.tick_machine(callees);
                machine.databus.render_vga();
            }
        }
    }
}

fn main() -> Result<()> {
    env_logger::init();
    // env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();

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
    let speed = machine.0.lock().unwrap().speed();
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
                if let Some((pixels, stride)) = machine.databus.vga_texture_data() {
                    console.blit(pixels, stride);
                }
                machine.update_sample_timing(&mut sdl_audio);
                let evt = console.poll_event();
                match evt.type_ {
                    ConsoleEventType::Quit => *running.write().unwrap() = false,
                    ConsoleEventType::Debug1 => {
                        #[cfg(debug_assertions)]
                        {
                            let b = LOGGING_ENABLED.load(Ordering::Relaxed);
                            LOGGING_ENABLED.store(!b, Ordering::Relaxed);
                        }
                    }
                    ConsoleEventType::Debug2 => {
                        #[cfg(debug_assertions)]
                        {
                            let enabled = LOGFILE_OUTPUT_ENABLED.load(Ordering::Relaxed);
                            LOGFILE_OUTPUT_ENABLED.store(!enabled, Ordering::Relaxed);
                            let msg = if enabled {
                                "Start logging to the file"
                            } else {
                                "Stop logging to the file"
                            };
                            log::info!("{}", msg);
                        }
                    }
                    ConsoleEventType::EventKey => {
                        machine.set_scancode(console.scancode());
                        machine.do_irq_i8259(1);
                    }
                    ConsoleEventType::MouseMove
                    | ConsoleEventType::MouseLeft
                    | ConsoleEventType::MouseRight => {
                        machine.databus.handle_mouse_event(evt);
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
