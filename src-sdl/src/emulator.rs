use crate::config::ConfigLoader;
use crate::ScreenData;
use anyhow::Result;
use rusted_xt_core::input_adapter::InputAdapter;
use rusted_xt_core::machine::Machine;
use rusted_xt_core::sync_state::{EmuKeyEvent, EmuMouseEvent, FrameBuffer, FrameSync};
use rusted_xt_core::types::{FPS, STR_TITLE, STR_VERSION, WIN_HEIGHT, WIN_WIDTH};
use std::collections::VecDeque;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

fn emulator_thread(
    mut machine: Machine,
    frame_tx: mpsc::Sender<FrameBuffer>,
    scancodes: Arc<Mutex<VecDeque<EmuKeyEvent>>>,
    mouse_events: Arc<Mutex<VecDeque<EmuMouseEvent>>>,
    framesync: Arc<FrameSync>,
    running: Arc<AtomicBool>,
    // audio_ring: Arc<AudioRingBuffer>,
) {
    while running.load(Ordering::Relaxed) {
        let mut sc = scancodes.lock().unwrap();
        let mut me = mouse_events.lock().unwrap();
        machine.execute_frame(&mut sc, &mut me);
        drop(sc);
        drop(me);
        let fb = machine.render_screen();
        let _ = frame_tx.send(fb);
        framesync.wait_main_done();
    }
}

pub fn emulator_main(app: AppHandle, config_loader: ConfigLoader) -> Result<()> {
    env_logger::init();

    let mut machine = Machine::new();
    let title = format!("{} v{} pre alpha", STR_TITLE, STR_VERSION);
    println!("{} (c)2020 Mike Chambers\n", &title);
    println!("[A portable, open source 80186 PC emulator]\n\n");

    config_loader.apply_to_machine(&mut machine)?;
    let speed = machine.speed;
    machine
        .spd_ctrl
        .set_speed(speed, machine.databus.timing_mut());
    let mut input_adapter = InputAdapter::new();
    input_adapter.set_max_cycles_per_sec(machine.spd_ctrl.max_cycles_per_sec());

    // let context = sdl2::init().unwrap();
    // let mut console = SdlConsole::new(title, context.clone());
    // let mut sdl_audio = SdlAudio::new();
    // let audio_ring = sdl_audio.ring.clone();
    // sdl_audio.init(context);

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
            // audio_ring,
        );
    });
    let target_frame_duration = Duration::from_secs(1) / FPS as u32;
    let mut next_frame_time = Instant::now();

    while running.load(Ordering::Relaxed) {
        // let end_ticks = console.sdl_ticks();
        // input_adapter.update_inputs(console.poll_events(), end_ticks);
        if input_adapter.quit_requested() {
            running.store(false, Ordering::Relaxed);
        }
        if input_adapter.debug1_pressed() {
            #[cfg(debug_assertions)]
            {
                use rusted_xt_core::types::LOGGING_ENABLED;

                let b = LOGGING_ENABLED.load(Ordering::Relaxed);
                LOGGING_ENABLED.store(!b, Ordering::Relaxed);
            }
        }
        if input_adapter.debug2_pressed() {}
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
                // console.blit(&fb.pixels, fb.stride);
                // let ticks = console.sdl_ticks();
                // input_adapter.set_start_ticks(ticks);
                let v8 = bytemuck::cast_slice(&fb.pixels).to_vec();
                let screen_data = ScreenData {
                    width: WIN_WIDTH,
                    height: WIN_HEIGHT,
                    pixels: v8,
                };
                let _ = app.emit("pixels-updated", screen_data);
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
