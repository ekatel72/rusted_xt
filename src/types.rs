pub const STR_TITLE: &str = "XTulator";
pub const STR_VERSION: &str = "0.24.5.24";
pub const SAMPLE_RATE: f64 = 48000.0;
pub const MACHINE_CONFIG_FILE: &str = "config.toml";
pub const POST_PORT: u16 = 0x0080; // Power-On Self-Test
pub const DEFAULT_SPEED: f64 = 14.31;
pub const FPS: u64 = 60;
pub const DEFAULT_FREQUENCY: u64 = 14_310_000;

#[derive(Clone, Copy)]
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
