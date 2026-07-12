use std::sync::{Condvar, Mutex};

pub struct FrameSyncState {
    pub main_done: bool,
}
pub struct FrameSync {
    pub cond: Condvar,
    pub state: Mutex<FrameSyncState>,
}

pub struct FrameBuffer {
    pub pixels: Vec<u32>,
    pub stride: usize,
}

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
