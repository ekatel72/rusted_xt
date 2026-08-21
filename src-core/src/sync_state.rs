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
    pub width: u32,
    pub height: u32,
}

#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Condvar, Mutex};

#[cfg(not(target_arch = "wasm32"))]
pub struct FrameSyncState {
    pub main_done: bool,
}

#[cfg(not(target_arch = "wasm32"))]
pub struct FrameSync {
    pub cond: Condvar,
    pub state: Mutex<FrameSyncState>,
}

#[cfg(not(target_arch = "wasm32"))]
impl FrameSync {
    pub fn new() -> Self {
        Self {
            cond: Condvar::new(),
            state: Mutex::new(FrameSyncState { main_done: true }),
        }
    }

    pub fn wait_main_done(&self) {
        let mut st = self.state.lock().unwrap();
        while !st.main_done {
            st = self.cond.wait(st).unwrap();
        }
        st.main_done = false;
    }

    pub fn notify_main_done(&self) {
        let mut st = self.state.lock().unwrap();
        st.main_done = true;
        self.cond.notify_one();
    }
}
