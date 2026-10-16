pub const SAMPLE_RATE: f64 = 48000.0;
pub const MACHINE_CONFIG_FILE: &str = "config.toml";
pub const POST_PORT: u16 = 0x0080; // Power-On Self-Test
pub const DEFAULT_SPEED: f64 = 14.31;
pub const FPS: u64 = 60;
pub const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (SAMPLE_RATE / FPS as f64) as usize; // 800
pub const AUDIO_SAMPLES_PER_VIDEO_FRAME: usize = AUDIO_FRAMES_PER_VIDEO_FRAME * 2; // 1600
pub const DEFAULT_FREQUENCY: u64 = 14_310_000;
pub const DEFAULT_CPU_FREQUENCY_HZ: f64 = DEFAULT_FREQUENCY as f64; // 14_310_000.0
pub const WIN_WIDTH: u32 = 640;
pub const WIN_HEIGHT: u32 = 480;
pub const MOUSE_BAUDRATE: u32 = 1200;

#[cfg(debug_assertions)]
use std::sync::atomic::AtomicBool;
#[cfg(debug_assertions)]
pub static LOGGING_ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(debug_assertions)]
pub static DEBUG2_FIRED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug)]
pub enum TimerCalleeId {
    I8253,
    I8255,
    Blaster,
    PCSpeaker,
    Mouse,
    SdlAudio,
    VgaBlink,
    VgaHBlink,
    VgaHBlinkEnd,
    VgaDraw,
}
pub struct Timer {
    pub interval: u64,
    pub previous: u64,
    pub enabled: bool,
    pub callee_id: TimerCalleeId,
    pub hz: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct TimerRequest {
    pub enabled: bool,
    pub id: u32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ConsoleEventType {
    EventKey,
    None,
    Debug1,
    Debug2,
    Quit,
    MouseMove,
    MouseLeft,
    MouseRight,
}
pub struct ConsoleEvent {
    pub type_: ConsoleEventType,
    pub emu_scan_code: u8,
    pub timestamp: u64,
    pub pressed: bool,
    pub x_rel: f32,
    pub y_rel: f32,
}
use std::env;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn generate_temp_path(prefix: &str) -> PathBuf {
    let mut dir = env::temp_dir();

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();

    let file_name = format!("{}_{}_{}.tmp", prefix, std::process::id(), nanos);
    dir.push(file_name);
    dir
}
