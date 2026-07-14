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
use crate::sdlconsole::{ConsoleEvent, ConsoleEventType, SdlConsole};
use crate::sync_state::{FrameBuffer, FrameSync};
use crate::types::{FPS, STR_TITLE, STR_VERSION};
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
    mut machine: Machine,
    frame_tx: mpsc::Sender<FrameBuffer>,
    mut scancode_rx: mpsc::Receiver<u8>,
    mut mouse_rx: mpsc::Receiver<ConsoleEvent>,
    framesync: Arc<FrameSync>,
    running: Arc<AtomicBool>,
    // audio_ring: Arc<AudioRingBuffer>,
) {
    let speed = machine.speed;
    machine.spd_ctrl.set_speed(speed, machine.databus.timing_mut());

    while running.load(Ordering::Relaxed) {
        machine.execute_frame(&mut scancode_rx, &mut mouse_rx);
        let fb = machine.render_screen();
        let _ = frame_tx.send(fb);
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
    let framesync = Arc::new(FrameSync::new());
    let (frame_tx, frame_rx) = mpsc::channel::<FrameBuffer>();
    let (scancode_tx, scancode_rx) = mpsc::channel::<u8>();
    let (mouse_tx, mouse_rx) = mpsc::channel::<ConsoleEvent>();

    let running_emu = running.clone();
    let fsync_emu = framesync.clone();
    thread::spawn(move || {
        emulator_thread(
            machine,
            frame_tx,
            scancode_rx,
            mouse_rx,
            fsync_emu,
            running_emu,
        );
    });
    let frame_duration = (1000 / FPS as u32) - 1;
    let mut milli_sec_cnt: u32 = 0;

    while running.load(Ordering::Relaxed) {
        for evt in console.poll_events() {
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
                    let _ = scancode_tx.send(console.scancode());
                }
                ConsoleEventType::MouseMove
                | ConsoleEventType::MouseLeft
                | ConsoleEventType::MouseRight => {
                    let _ = mouse_tx.send(evt);
                }
                _ => {}
            }
        }

        if milli_sec_cnt >= frame_duration {
            match frame_rx.recv() {
                Ok(fb) => {
                    console.blit(&fb.pixels, fb.stride);
                    framesync.notify_main_done();
                    milli_sec_cnt = 0;
                }
                _ => {}
            }
        }
        thread::sleep(Duration::from_millis(1));
        milli_sec_cnt += 1;
    }
    Ok(())
}
