pub struct EmuKeyEvent {
    pub code: u8,
    pub fire_cycle: u64,
}

#[allow(unused)]
pub struct EmuMouseEvent {
    pub x_rel: i32,
    pub y_rel: i32,
    pub btn_pressed: bool,
}

pub struct FrameBuffer {
    pub pixels: Vec<u32>,
    pub stride: usize,
}
