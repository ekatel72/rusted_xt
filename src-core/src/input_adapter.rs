use std::mem;

use crate::{
    sync_state::{EmuKeyEvent, EmuMouseEvent},
    types::{ConsoleEvent, ConsoleEventType},
    types::{DEFAULT_FREQUENCY, FPS},
};

const KEY_REPEAT_DELAY: u64 = 500;
const KEY_REPEAT_INTERVAL: u64 = 100;

// Modifier keys that should not generate repeat events
const MODIFIER_SCAN_CODES: [u8; 4] = [0x1D, 0x2A, 0x36, 0x38]; // LCtrl, LShift, RShift, LAlt

pub struct InputAdapter {
    max_cycles_per_sec: u64,
    cycles_per_frame: u64,
    current_frame: u64,
    start_ticks: u64,
    //Store the repeat fire tick. The index should be emu_scan_code.
    keyboard_state: [Option<u64>; 0x80],
    pending_emu_key_events: Vec<EmuKeyEvent>,
    pending_emu_mouse_events: Vec<EmuMouseEvent>,
    quit_requested: bool,
    debug1_pressed: bool,
    debug2_pressed: bool,
}
impl InputAdapter {
    pub fn new() -> InputAdapter {
        InputAdapter {
            max_cycles_per_sec: DEFAULT_FREQUENCY,
            cycles_per_frame: DEFAULT_FREQUENCY / FPS,
            current_frame: 1,
            start_ticks: 0,
            keyboard_state: [None; 0x80],
            pending_emu_key_events: Vec::new(),
            pending_emu_mouse_events: Vec::new(),
            quit_requested: false,
            debug1_pressed: false,
            debug2_pressed: false,
        }
    }

    pub fn update_inputs(&mut self, events: Vec<ConsoleEvent>, end_ticks: u64) {
        let start_cycle = self.cycles_per_frame * self.current_frame;
        for evt in events {
            let elapsed_ms = evt.timestamp.saturating_sub(self.start_ticks);
            let fire_cycle = start_cycle + (elapsed_ms as u64 * self.max_cycles_per_sec / 1000);

            match evt.type_ {
                ConsoleEventType::Quit => self.quit_requested = true,
                ConsoleEventType::Debug1 => self.debug1_pressed = evt.pressed,
                ConsoleEventType::Debug2 => self.debug2_pressed = evt.pressed,
                ConsoleEventType::EventKey => {
                    if evt.pressed {
                        self.keyboard_state[evt.emu_scan_code as usize] =
                            Some(evt.timestamp + KEY_REPEAT_DELAY);
                        self.pending_emu_key_events.push(EmuKeyEvent {
                            code: evt.emu_scan_code,
                            fire_cycle,
                        });
                    } else {
                        let code = evt.emu_scan_code & 0x7F;
                        self.keyboard_state[code as usize] = None;
                        self.pending_emu_key_events.push(EmuKeyEvent {
                            code: evt.emu_scan_code,
                            fire_cycle,
                        });
                    }
                }
                ConsoleEventType::MouseMove => {
                    self.pending_emu_mouse_events.push(EmuMouseEvent {
                        x_rel: evt.x_rel.round() as i32,
                        y_rel: evt.y_rel.round() as i32,
                        button: 0,
                        pressed: false,
                    });
                }
                ConsoleEventType::MouseLeft => {
                    self.pending_emu_mouse_events.push(EmuMouseEvent {
                        x_rel: evt.x_rel.round() as i32,
                        y_rel: evt.y_rel.round() as i32,
                        button: 1,
                        pressed: evt.pressed,
                    });
                }
                ConsoleEventType::MouseRight => {
                    self.pending_emu_mouse_events.push(EmuMouseEvent {
                        x_rel: evt.x_rel.round() as i32,
                        y_rel: evt.y_rel.round() as i32,
                        button: 2,
                        pressed: evt.pressed,
                    });
                }
                _ => {}
            }
        }

        // Generate keyboard repeat events
        // Repeat Delay: 0.5 seconds, Repeat Interval: 0.1 seconds
        for (code, state) in self.keyboard_state.iter_mut().enumerate() {
            let code = code as u8;
            if MODIFIER_SCAN_CODES.contains(&code) {
                continue;
            }
            if let Some(fire_tick) = state {
                while *fire_tick < end_ticks {
                    let cycle_offset = ((*fire_tick).saturating_sub(self.start_ticks)) as u64
                        * self.max_cycles_per_sec
                        / 1000;
                    self.pending_emu_key_events.push(EmuKeyEvent {
                        code,
                        fire_cycle: start_cycle + cycle_offset,
                    });
                    *fire_tick += KEY_REPEAT_INTERVAL;
                }
                *state = Some(*fire_tick);
            }
        }
        self.current_frame += 1;
        self.start_ticks = end_ticks;
    }

    pub fn set_max_cycles_per_sec(&mut self, cycles: u64) {
        self.max_cycles_per_sec = cycles;
        self.cycles_per_frame = cycles / FPS;
    }

    pub fn set_start_ticks(&mut self, ticks: u64) {
        self.start_ticks = ticks;
    }

    pub fn emu_key_events(&mut self) -> Vec<EmuKeyEvent> {
        mem::take(&mut self.pending_emu_key_events)
    }

    pub fn emu_mouse_events(&mut self) -> Vec<EmuMouseEvent> {
        mem::take(&mut self.pending_emu_mouse_events)
    }

    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    pub fn debug1_pressed(&mut self) -> bool {
        let pressed = self.debug1_pressed;
        self.debug1_pressed = false;
        pressed
    }

    pub fn debug2_pressed(&mut self) -> bool {
        let pressed = self.debug2_pressed;
        self.debug2_pressed = false;
        pressed
    }
}
