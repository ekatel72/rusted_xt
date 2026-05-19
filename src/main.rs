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
use crate::modules::video::sdlconsole::SdlConsole;
use crate::modules::video::sdlconsole::{
    SDLCONSOLE_EVENT_DEBUG_1, SDLCONSOLE_EVENT_DEBUG_2, SDLCONSOLE_EVENT_KEY, SDLCONSOLE_EVENT_QUIT,
};
use crate::sdl_timing::SdlTiming;
use crate::types::{STR_TITLE, STR_VERSION, Timer, TimerCalleeId};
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
        let mut console =
            SdlConsole::build(title, &mut machine, sdl_timing.clone(), context.clone());
        let mut sdl_audio = SdlAudio::new();
        machine.init(console.clone());
        SdlAudio::init(&mut sdl_audio, sdl_timing.clone(), context.clone());

        let mut timing = machine.timing_clone();
        let mut spd_ctrl = machine.spd_ctrl_clone();
        let timer = Timer { interval: 10, previous: 0, callee_id: TimerCalleeId::SpeedControlOpTimer, enabled: true};
        timing.addTimer(timer);
        let timer = Timer { interval: 10000, previous: 0, callee_id: TimerCalleeId::SpeedControlCpuTimer, enabled: false};
        let cpuLimitTimer = timing.addTimer(timer);
        spd_ctrl.set_cpuLimitTimer(cpuLimitTimer);
        let limitCPU: bool = spd_ctrl.set_speed(&mut machine.0.lock().unwrap());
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
                    let requests = machine.tick_sdl(callees, &mut console, &mut sdl_audio);
                    for req in requests {
                        if req.enabled {
                            sdl_timing.timerEnable(req.id);
                        } else {
                            sdl_timing.timerDisable(req.id);
                        }
                    }
                    if let Some((pixels, stride)) = machine.vga.texture_data() {
                        console.blit(pixels, stride);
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
        Ok(())
    }
}
