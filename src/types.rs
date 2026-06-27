pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const SAMPLE_RATE: f64 = 48000.0;
pub const MACHINE_CONFIG_FILE: &str = "config.toml";
pub const POST_PORT: u16 = 0x0080; // Power-On Self-Test

#[derive(Clone, Copy)]
pub enum TimerCalleeId {
    I8253,
    I8255,
    Blaster,
    PCSpeaker,
    Mouse,
    SdlAudio,
    SdlConsole,
    VgaBlink,
    VgaHBlink,
    VgaHBlinkEnd,
    VgaDraw,
    SpeedControlOpTimer,
    SpeedControlCpuTimer,
}
pub struct Timer {
    pub interval: u64,
    pub previous: u64,
    pub enabled: bool,
    pub callee_id: TimerCalleeId,
}

#[derive(Clone, Copy, Debug)]
pub struct TimerRequest {
    pub enabled: bool,
    pub id: u32,
}
