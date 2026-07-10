#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

mod args;
mod machine;
mod sdlaudio;
mod sdlconsole;
mod speed_control;
mod sync_state;
mod types;

#[cfg(debug_assertions)]
mod cpu_logger;

extern crate mish;
extern crate sdl2;

use crate::args::apply_args;
use crate::machine::Machine;
use crate::sdlconsole::{ConsoleEventType, SdlConsole};
use crate::sync_state::{FrameBuffer, FrameSync, InputState};
use crate::types::{STR_TITLE, STR_VERSION};
use anyhow::Result;
use clap::Parser;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread;
use std::time::Duration;

#[cfg(debug_assertions)]
static LOGGING_ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(debug_assertions)]
static LOGFILE_OUTPUT_ENABLED: AtomicBool = AtomicBool::new(false);

fn emulator_thread(
    machine: Machine,
    frame_tx: mpsc::Sender<FrameBuffer>,
    input: Arc<InputState>,
    framesync: Arc<FrameSync>,
    running: Arc<AtomicBool>,
    // audio_ring: Arc<AudioRingBuffer>,
) {
    let mut machine = match std::sync::Arc::try_unwrap(machine.0) {
        Ok(val) => val.into_inner().unwrap(),
        Err(_) => panic!("Arc::try_unwrap() failed"),
    };

    let mut timing = machine.databus.timing();
    machine.spd_ctrl.init(&mut timing);
    let speed = machine.speed;
    machine.spd_ctrl.set_speed(speed, &mut timing);

    while running.load(Ordering::Relaxed) {
        let target_cycles = timing.freq() / 60;
        let mut cycles_accum: u64 = 0;
        while cycles_accum < target_cycles {
            machine.check_interruption();
            let remaining = target_cycles - cycles_accum;
            let (cycles_delta, instructions) = machine.execute_cpu_with_limit(remaining);
            cycles_accum += cycles_delta;
            machine.spd_ctrl.add_ops(instructions);
            let callees = machine.databus.update_timing(cycles_delta);
            machine.tick_machine(callees);

            // let sample = machine.speaker_sample();
            // let _ = audio_ring.write(&[sample]);
        }

        machine.databus.render_vga();
        let fb = if let Some((pixels, stride)) = machine.databus.vga_texture_data() {
            Some(FrameBuffer {
                pixels: pixels.to_vec(),
                stride,
            })
        } else {
            None
        };

        if input.do_irq1.swap(false, Ordering::Relaxed) {
            let code = input.scancode.load(Ordering::Relaxed);
            machine.databus.set_scancode(code);
            machine.do_irq_i8259(1);
        }
        // if let Some(evt) = input.mouse_evt.lock().unwrap().take() {
        //     machine.databus.handle_mouse_event(evt);
        // }

        if let Some(fb) = fb {
            let _ = frame_tx.send(fb);
        }
        framesync.wait_main_done();
    }
}

fn main() -> Result<()> {
    env_logger::init();
    // env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();

    let mut machine = Machine::new();
    let title = format!("{} v{} pre alpha", STR_TITLE, STR_VERSION);
    println!("{} (c)2020 Mike Chambers\n", &title);
    println!("[A portable, open source 80186 PC emulator]\n\n");

    let args = crate::args::Args::parse();
    apply_args(&args, &mut machine)?;
    machine.init();

    let context = sdl2::init().unwrap();
    let mut console = SdlConsole::new(title, context.clone());
    // let mut sdl_audio = SdlAudio::new();
    // let audio_ring = sdl_audio.ring.clone();
    // SdlAudio::init(&mut sdl_audio, sdl_timing.clone(), context.clone());

    let running = Arc::new(AtomicBool::new(true));
    let input = Arc::new(InputState::new());
    let framesync = Arc::new(FrameSync::new());
    let (frame_tx, frame_rx) = mpsc::channel::<FrameBuffer>();

    let running_emu = running.clone();
    let input_emu = input.clone();
    let fsync_emu = framesync.clone();
    thread::spawn(move || {
        emulator_thread(machine, frame_tx, input_emu, fsync_emu, running_emu);
    });

    while running.load(Ordering::Relaxed) {
        let evt = console.poll_event();
        match evt.type_ {
            ConsoleEventType::Quit => {
                running.store(false, Ordering::Relaxed);
            }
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
                input.scancode.store(console.scancode(), Ordering::Relaxed);
                input.do_irq1.store(true, Ordering::Relaxed);
            }
            ConsoleEventType::MouseMove
            | ConsoleEventType::MouseLeft
            | ConsoleEventType::MouseRight => {
                // *input.mouse_evt.lock().unwrap() = Some(evt);
            }
            _ => {}
        }

        framesync.notify_main_done();

        match frame_rx.recv_timeout(Duration::from_millis(100)) {
            Ok(fb) => {
                console.blit(&fb.pixels, fb.stride);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Frame not ready yet. Recheck running flag and continue
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    Ok(())
}
