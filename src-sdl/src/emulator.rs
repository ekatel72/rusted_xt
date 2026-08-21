use crate::config::ConfigLoader;
use crate::sdlaudio::{AudioRingBuffer, SdlAudio};
use crate::sdlconsole::SdlConsole;
use anyhow::Result;
use rusted_xt_core::input_adapter::InputAdapter;
use rusted_xt_core::sync_state::{EmuKeyEvent, EmuMouseEvent, FrameBuffer, FrameSync};
use rusted_xt_core::types::{FPS, STR_TITLE, STR_VERSION};
use rusted_xt_core::wasm_api::WasmMachine;
use std::collections::VecDeque;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

fn emulator_thread(
    mut machine: WasmMachine,
    frame_tx: mpsc::Sender<FrameBuffer>,
    scancodes: Arc<Mutex<VecDeque<EmuKeyEvent>>>,
    mouse_events: Arc<Mutex<VecDeque<EmuMouseEvent>>>,
    framesync: Arc<FrameSync>,
    running: Arc<AtomicBool>,
    audio_ring: Arc<AudioRingBuffer>,
) {
    while running.load(Ordering::Relaxed) {
        let mut sc = scancodes.lock().unwrap();
        let mut me = mouse_events.lock().unwrap();
        machine.execute_frame_with_events(&mut sc, &mut me);
        drop(sc);
        drop(me);
        let fb = machine.render_screen_sdl();
        let _ = frame_tx.send(fb);
        let samples = machine.drain_audio_samples_sdl();
        if !samples.is_empty() {
            audio_ring.write(&samples);
        }
        framesync.wait_main_done();
    }
    if let Err(e) = machine.flush_to_disk() {
        eprintln!("Failed to flush disk images: {}", e);
    }
}

pub fn emulator_main() -> Result<()> {
    let mut machine = WasmMachine::new();
    let title = format!("{} v{} pre alpha", STR_TITLE, STR_VERSION);
    println!("{} (c)2020 Mike Chambers\n", &title);
    println!("[A portable, open source 80186 PC emulator]\n\n");

    let config_loader = ConfigLoader::load()?;
    let machine_config = config_loader.machine_config();
    let config_json = serde_json::to_string(machine_config).unwrap();
    let mut rom_data_list = Vec::new();
    for cfg in machine_config.mem_configs.iter() {
        rom_data_list.push(cfg.data.clone());
    }
    let _ = machine.init_machine_sdl(config_json.as_str(), rom_data_list);
    let bios_disk = config_loader.bios_disk();
    for disk_idx in 0..4 {
        if bios_disk.inserted(disk_idx) {
            let data = bios_disk.get_disk_data(disk_idx).unwrap();
            let path = bios_disk.disk_ref(disk_idx).original_path.clone();
            let _ = machine.insert_disk(disk_idx, &data, path);
        }
    }
    machine.set_bootdrive(bios_disk.boot_drive() as u8);
    let mut input_adapter = InputAdapter::new();
    let max_cycles_per_sec = machine.max_cycles_per_sec();
    input_adapter.set_max_cycles_per_sec(max_cycles_per_sec);

    let context = sdl3::init().unwrap();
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
    let emu_handle = thread::spawn(move || {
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
                use rusted_xt_core::types::LOGGING_ENABLED;

                let b = LOGGING_ENABLED.load(Ordering::Relaxed);
                LOGGING_ENABLED.store(!b, Ordering::Relaxed);
            }
        }
        if input_adapter.debug2_pressed() {
            #[cfg(debug_assertions)]
            {
                use rusted_xt_core::types::DEBUG2_FIRED;

                DEBUG2_FIRED.store(true, Ordering::Relaxed);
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
                console.blit(fb);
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
    let _ = emu_handle.join();
    Ok(())
}
