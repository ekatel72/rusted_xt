#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

mod args;
mod input_adapter;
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
use crate::input_adapter::InputAdapter;
use crate::machine::Machine;
use crate::sdlaudio::{AudioRingBuffer, SdlAudio};
use crate::sdlconsole::SdlConsole;
use crate::sync_state::{EmuKeyEvent, EmuMouseEvent, FrameBuffer, FrameSync};
use crate::types::{FPS, STR_TITLE, STR_VERSION};
use anyhow::Result;
use clap::Parser;
use std::collections::VecDeque;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(debug_assertions)]
static LOGGING_ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(debug_assertions)]
static LOGFILE_OUTPUT_ENABLED: AtomicBool = AtomicBool::new(false);

fn emulator_thread(
    mut machine: Machine,
    frame_tx: mpsc::Sender<FrameBuffer>,
    scancodes: Arc<Mutex<VecDeque<EmuKeyEvent>>>,
    mouse_events: Arc<Mutex<VecDeque<EmuMouseEvent>>>,
    framesync: Arc<FrameSync>,
    running: Arc<AtomicBool>,
    audio_ring: Arc<AudioRingBuffer>,
) {
    while running.load(Ordering::Relaxed) {
        machine.execute_frame(&scancodes, &mouse_events, &audio_ring);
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
    let speed = machine.speed;
    machine
        .spd_ctrl
        .set_speed(speed, machine.databus.timing_mut());
    let mut input_adapter = InputAdapter::new();
    input_adapter.set_max_cycles_per_sec(machine.spd_ctrl.max_cycles_per_sec());

    let context = sdl2::init().unwrap();
    let mut console = SdlConsole::new(title, context.clone());
    let mut sdl_audio = SdlAudio::new();
    let audio_ring = sdl_audio.ring.clone();
    sdl_audio.init(context);

    let running = Arc::new(AtomicBool::new(true));
    let framesync = Arc::new(FrameSync::new());
    let (frame_tx, frame_rx) = mpsc::channel::<FrameBuffer>();
    let scancodes = Arc::new(Mutex::new(VecDeque::<EmuKeyEvent>::new()));
    let mouse_events = Arc::new(Mutex::new(VecDeque::<EmuMouseEvent>::new()));

    let running_emu = running.clone();
    let fsync_emu = framesync.clone();
    let scancodes_emu = scancodes.clone();
    let mouse_events_emu = mouse_events.clone();
    thread::spawn(move || {
        emulator_thread(
            machine,
            frame_tx,
            scancodes_emu,
            mouse_events_emu,
            fsync_emu,
            running_emu,
            audio_ring,
        );
    });
    let target_frame_duration = Duration::from_secs(1) / FPS as u32;
    let mut next_frame_time = Instant::now();

    while running.load(Ordering::Relaxed) {
        let end_ticks = console.sdl_ticks();
        input_adapter.update_inputs(console.poll_events(), end_ticks);
        if input_adapter.quit_requested() {
            running.store(false, Ordering::Relaxed);
        }
        if input_adapter.debug1_pressed() {
            #[cfg(debug_assertions)]
            {
                let b = LOGGING_ENABLED.load(Ordering::Relaxed);
                LOGGING_ENABLED.store(!b, Ordering::Relaxed);
            }
        }
        if input_adapter.debug2_pressed() {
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
        for key_evt in input_adapter.emu_key_events() {
            scancodes.lock().unwrap().push_back(key_evt);
        }
        for mouse_evt in input_adapter.emu_mouse_events() {
            mouse_events.lock().unwrap().push_back(mouse_evt);
        }

        let now = Instant::now();
        if now < next_frame_time {
            thread::sleep(next_frame_time - now);
        }

        match frame_rx.recv() {
            Ok(fb) => {
                console.blit(&fb.pixels, fb.stride);
                let ticks = console.sdl_ticks();
                input_adapter.set_start_ticks(ticks);
                framesync.notify_main_done();
                next_frame_time += target_frame_duration;
                // If the frame processing took too long, do not try to catch up.
                if next_frame_time < Instant::now() {
                    next_frame_time = Instant::now();
                }
            }
            Err(_) => {}
        }
    }
    Ok(())
}
