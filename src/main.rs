#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

mod args;
mod chipset;
mod cpu;
mod machine;
mod machine_types;
mod memory;
mod modules;
mod rtc;
mod speed_control;
mod timing;
mod types;

extern crate mish;

use crate::args::apply_args;
use crate::cpu::exec::cpu_exec;
use crate::cpu::instruction_set::cpu_interruptCheck;
use crate::machine::machine_init;
use crate::machine_types::MACHINE_t;
use crate::memory::memory_init;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::modules::video::sdlconsole::{
    SDLCONSOLE_EVENT_DEBUG_1, SDLCONSOLE_EVENT_DEBUG_2, SDLCONSOLE_EVENT_KEY, SDLCONSOLE_EVENT_QUIT,
};
use crate::speed_control::SpeedControl;
use crate::timing::Timing;
use crate::types::{STR_TITLE, STR_VERSION};
use anyhow::{Result, bail};
use clap::Parser;

fn main() -> Result<()> {
    unsafe {
        let mut machine = MACHINE_t::new();
        let running = machine.running.clone();
        let machine = &mut machine;
        let mut spd_ctrl = SpeedControl::new();
        let title = format!("{} v{} pre alpha", STR_TITLE, STR_VERSION);

        println!("{} (c)2020 Mike Chambers\n", &title);
        println!("[A portable, open source 80186 PC emulator]\n\n");

        memory_init();

        machine.pcap_if = -1;
        let args = crate::args::Args::parse();
        apply_args(&args, machine, spd_ctrl.clone())?;

        let console = SdlConsole::build(title, machine);
        if let Err(_) = machine.console.set(console) {
            bail!("OnceLock::set() failed");
        }
        machine_init(machine);

        let timing: *mut Timing = &mut machine.timing;
        (*timing).addTimer(spd_ctrl.optimer(), 10.0, true);
        let cpuLimitTimer = (*timing).addTimer(spd_ctrl.cputimer(), 10000.0, false);
        spd_ctrl.set_cpuLimitTimer(cpuLimitTimer);
        let limitCPU: bool = spd_ctrl.set_speed(machine);
        let mut curloop: u32 = 0;
        let con = machine.console.get_mut().unwrap().clone();

        while *running.lock().unwrap() {
            if !limitCPU {
                spd_ctrl.set_goCPU(true);
            }
            let goCPU = spd_ctrl.goCPU();
            if goCPU {
                cpu_interruptCheck(&mut machine.CPU, machine.i8259.clone());
                cpu_exec(&mut machine.CPU, spd_ctrl.instructionsperloop());
                spd_ctrl.add_ops();
                spd_ctrl.set_goCPU(false);
            }
            (*timing).tick();
            machine.update_sample_timing();
            curloop += 1;
            if curloop == 100 {
                let evt = con.lock().unwrap().poll_event();
                match evt {
                    SDLCONSOLE_EVENT_KEY => {
                        machine.KeyState.scancode = con.lock().unwrap().scancode();
                        machine.KeyState.isNew = 1;
                        machine.i8259.doirq(1);
                    }
                    SDLCONSOLE_EVENT_QUIT => *running.lock().unwrap() = false,
                    SDLCONSOLE_EVENT_DEBUG_1 => {}
                    SDLCONSOLE_EVENT_DEBUG_2 => {}
                    _ => {}
                }
                curloop = 0;
            }
        }
        con.lock().unwrap().destroy_all();
        Ok(())
    }
}
