#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use sdl2::Sdl;
use sdl2::mouse::MouseButton;
use sdl2::render::TextureAccess;
use sdl2::video::Window;

use crate::machine::{MACHINE_t, Machine};
use crate::modules::input::mouse::{
    MOUSE, MOUSE_ACTION_LEFT, MOUSE_ACTION_MOVE, MOUSE_ACTION_RIGHT, MOUSE_NEITHER, MOUSE_PRESSED,
    MOUSE_UNPRESSED,
};
use crate::sdl_timing::SdlTiming;
use crate::timing::{TimerCallBack, TimerRequest};

use bytemuck;
use core::cmp::{max, min};
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::PixelFormatEnum;
use std::cell::RefCell;
use std::rc::Rc;

pub const SDLCONSOLE_EVENT_KEY: i32 = 1;
pub const SDLCONSOLE_EVENT_NONE: i32 = 0;
pub const SDLCONSOLE_EVENT_DEBUG_1: i32 = 3;
pub const SDLCONSOLE_EVENT_DEBUG_2: i32 = 4;
pub const SDLCONSOLE_EVENT_QUIT: i32 = 2;

pub const WIN_WIDTH: u32 = 640;
pub const WIN_HEIGHT: u32 = 400;

#[derive(Clone)]
struct _SdlConsole {
    context: Sdl,
    window: Window,
    frameTime: [u64; 30],
    curkey: u8,
    lastKey: u8,
    frameIdx: u8,
    grabbed: bool,
    ctrl: u8,
    alt: u8,
    title: String,
    lasttime: u64,
    doRepeat: bool,
    keyTimer: Option<u32>,
    mouse: MOUSE,
    timing: SdlTiming,
}

#[derive(Clone)]
pub struct SdlConsole(Rc<RefCell<_SdlConsole>>);
impl SdlConsole {
    pub fn build(
        title: String,
        machine: &mut Machine,
        mut timing: SdlTiming,
        context: Sdl,
    ) -> SdlConsole {
        let video = context.video().unwrap();
        let window = video
            .window(title.as_str(), WIN_WIDTH, WIN_HEIGHT)
            .position_centered()
            .build()
            .unwrap();

        let mut inst = SdlConsole(Rc::new(RefCell::new(_SdlConsole {
            title,
            context,
            window,
            frameTime: [0; 30],
            curkey: 0,
            lastKey: 0,
            frameIdx: 0,
            grabbed: false,
            ctrl: 0,
            alt: 0,
            lasttime: 0,
            doRepeat: false,
            keyTimer: None,
            mouse: machine.mouse_clone(),
            timing: timing.clone(),
        })));
        let keyTimer = timing.addTimer(inst.keyRepeat(), 2.0, false);
        inst.0.borrow_mut().keyTimer = Some(keyTimer);
        inst
    }

    pub fn scancode(&self) -> u8 {
        self.0.borrow().curkey
    }

    pub fn blit(&mut self, pixels: Rc<RefCell<&'static mut [u32]>>, stride: usize) {
        let curtime = SdlTiming::now();

        let win = self.0.borrow_mut().window.clone();
        let mut canvas = win.into_canvas().build().unwrap();
        let creator = canvas.texture_creator();
        let tex = creator.create_texture(
            PixelFormatEnum::ARGB8888,
            TextureAccess::Streaming,
            WIN_WIDTH,
            WIN_HEIGHT,
        );
        if tex.is_err() {
            panic!("Cannot make SdlTexture");
        }
        let mut tex = tex.unwrap();
        let ref_ = pixels.borrow();
        let v8 = bytemuck::cast_slice(*ref_);
        if let Err(_) = tex.update(None, v8, stride) {
            panic!("texture.update() failed");
        }
        canvas.clear();
        if let Err(_) = canvas.copy(&tex, None, None) {
            panic!("canvas.copy() failed")
        }
        canvas.present();

        let lasttime = self.0.borrow_mut().lasttime;

        if lasttime != 0 {
            let s = {
                let mut ref_mut = self.0.borrow_mut();
                let idx = min(ref_mut.frameIdx as usize, ref_mut.frameTime.len() - 1);
                ref_mut.frameTime[idx] = curtime - lasttime;
                ref_mut.frameIdx += 1;
                if ref_mut.frameIdx >= 30 {
                    ref_mut.frameIdx = 0;
                    let mut avgcount: u64 = 0;
                    let mut curavg = 0;
                    for i in 0..30 {
                        if ref_mut.frameTime[i] != 0 {
                            curavg += ref_mut.frameTime[i];
                            avgcount += 1;
                        }
                    }
                    curavg /= max(1, avgcount);

                    let v = ((ref_mut.timing.freq() * 10) / max(1, curavg)) / 10;
                    format!("{:.2} FPS", v)
                } else {
                    String::from("")
                }
            };
            if !s.is_empty() {
                self.set_title(&s);
            }
        }
        self.0.borrow_mut().lasttime = curtime;
    }

    pub fn poll_event(&mut self) -> i32 {
        if self.doRepeat() {
            self.set_doRepeat(false);
            self.set_curkey(self.lastKey());
            return SDLCONSOLE_EVENT_KEY;
        }
        let context = self.0.borrow().context.clone();
        let mut evt_pomp = context.event_pump().unwrap();
        for event in evt_pomp.poll_iter() {
            match event {
                Event::Quit { .. } => {
                    return SDLCONSOLE_EVENT_QUIT as i32;
                }
                Event::KeyDown {
                    keycode: Some(keycode),
                    scancode: Some(scancode),
                    repeat,
                    ..
                } => {
                    if repeat {
                        return SDLCONSOLE_EVENT_NONE;
                    }
                    match keycode {
                        Keycode::F11 => return SDLCONSOLE_EVENT_DEBUG_1,
                        Keycode::F12 => return SDLCONSOLE_EVENT_DEBUG_2,
                        _ => {
                            if let Keycode::LCTRL = keycode {
                                self.set_ctrl(1);
                            }
                            if let Keycode::LALT = keycode {
                                self.set_alt(1);
                            }
                            if (self.ctrl() & self.alt()) != 0 {
                                self.mousegrab();
                            }
                            self.set_curkey(Self::translate_scancode(scancode));
                            if self.curkey() == 0x00 {
                                return SDLCONSOLE_EVENT_NONE;
                            } else {
                                self.set_lastKey(self.curkey());

                                let mut ref_mut = self.0.borrow_mut();
                                let kt = ref_mut.keyTimer.unwrap();
                                ref_mut.timing.updateIntervalFreq(kt, 2.0);
                                ref_mut.timing.timerEnable(kt);
                                return SDLCONSOLE_EVENT_KEY;
                            }
                        }
                    }
                }
                Event::KeyUp {
                    keycode,
                    scancode,
                    repeat,
                    ..
                } => {
                    if repeat {
                        return SDLCONSOLE_EVENT_NONE;
                    }
                    if keycode == Some(Keycode::LCTRL) {
                        self.set_ctrl(0);
                    }
                    if keycode == Some(Keycode::LALT) {
                        self.set_alt(0);
                    }
                    self.set_curkey(Self::translate_scancode(scancode.unwrap()) | 0x80);
                    if (self.curkey() & 0x7F) == self.lastKey() {
                        let mut ref_mut = self.0.borrow_mut();
                        let kt = ref_mut.keyTimer.unwrap();
                        ref_mut.timing.timerDisable(kt);
                    }
                    return if self.curkey() == 0x80 {
                        SDLCONSOLE_EVENT_NONE
                    } else {
                        SDLCONSOLE_EVENT_KEY
                    };
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    if self.grabbed() {
                        self.0.borrow_mut().mouse.action(
                            MOUSE_ACTION_MOVE,
                            MOUSE_NEITHER as u8,
                            max(-128, min(xrel, 127)),
                            max(-128, min(yrel, 127)),
                        );
                    }
                    return SDLCONSOLE_EVENT_NONE;
                }
                Event::MouseButtonDown { mouse_btn, .. } => {
                    let mut action: u8 = 0;
                    if mouse_btn == MouseButton::Left {
                        action = MOUSE_ACTION_LEFT;
                        if self.grabbed() {
                            self.mousegrab();
                            // break is not valid here in Rust, we just continue execution
                        }
                    } else if mouse_btn == MouseButton::Right {
                        action = MOUSE_ACTION_RIGHT;
                    }
                    if self.grabbed() {
                        self.0
                            .borrow_mut()
                            .mouse
                            .action(action, MOUSE_PRESSED, 0, 0);
                    }
                    return SDLCONSOLE_EVENT_NONE;
                }
                Event::MouseButtonUp { mouse_btn, .. } => {
                    let mut action: u8 = 0;
                    if mouse_btn == MouseButton::Left {
                        action = MOUSE_ACTION_LEFT;
                        if self.grabbed() {
                            self.mousegrab();
                            // break is not valid here in Rust, we just continue execution
                        }
                    } else if mouse_btn == MouseButton::Right {
                        action = MOUSE_ACTION_RIGHT;
                    }
                    if self.grabbed() {
                        self.0
                            .borrow_mut()
                            .mouse
                            .action(action, MOUSE_UNPRESSED, 0, 0);
                    }
                    return SDLCONSOLE_EVENT_NONE;
                }
                _ => {}
            }
        }
        return SDLCONSOLE_EVENT_NONE;
    }

    fn mousegrab(&mut self) {
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.ctrl = 0;
        ref_mut.alt = 0;
        let context = self.0.borrow_mut().context.clone();
        if ref_mut.grabbed {
            context.mouse().set_relative_mouse_mode(false);
            ref_mut.grabbed = false;
        } else {
            context.mouse().set_relative_mouse_mode(false);
            ref_mut.grabbed = true;
        }
    }

    fn set_title(&mut self, title: &String) {
        let title = {
            let ref_ = self.0.borrow();
            format!("{} - {}", ref_.title, title)
        };
        let mut window = self.0.borrow_mut().window.clone();
        if let Err(_) = window.set_title(&title) {
            panic!("window.set_title() failed");
        }
    }

    fn doRepeat(&self) -> bool {
        self.0.borrow().doRepeat
    }

    fn lastKey(&self) -> u8 {
        self.0.borrow().lastKey
    }

    fn ctrl(&self) -> u8 {
        self.0.borrow().ctrl
    }

    fn alt(&self) -> u8 {
        self.0.borrow().alt
    }

    fn curkey(&self) -> u8 {
        self.0.borrow().curkey
    }

    fn grabbed(&self) -> bool {
        self.0.borrow().grabbed
    }

    fn set_doRepeat(&mut self, b: bool) {
        self.0.borrow_mut().doRepeat = b;
    }

    fn set_curkey(&mut self, v: u8) {
        self.0.borrow_mut().curkey = v;
    }

    fn set_ctrl(&mut self, v: u8) {
        self.0.borrow_mut().ctrl = v;
    }

    fn set_alt(&mut self, v: u8) {
        self.0.borrow_mut().alt = v;
    }

    fn set_lastKey(&mut self, v: u8) {
        self.0.borrow_mut().lastKey = v;
    }

    fn keyRepeat(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                let (mut timing, keyTimer) = {
                    let mut ref_mut = cloned.0.borrow_mut();
                    let timing = ref_mut.timing.clone();
                    ref_mut.doRepeat = true;
                    let keyTimer = ref_mut.keyTimer.unwrap();
                    (timing, keyTimer)
                };
                timing.updateIntervalFreq(keyTimer, 15.0);
                None
            },
        ))
    }

    fn translate_scancode(code: Scancode) -> u8 {
        match code {
            Scancode::Escape => 0x01,
            Scancode::Num1 => 0x02,
            Scancode::Num2 => 0x03,
            Scancode::Num3 => 0x04,
            Scancode::Num4 => 0x05,
            Scancode::Num5 => 0x06,
            Scancode::Num6 => 0x07,
            Scancode::Num7 => 0x08,
            Scancode::Num8 => 0x09,
            Scancode::Num9 => 0x0A,
            Scancode::Num0 => 0x0B,
            Scancode::Minus => 0x0C,
            Scancode::Equals => 0x0D,
            Scancode::Backspace => 0x0E,
            Scancode::Tab => 0x0F,
            Scancode::Q => 0x10,
            Scancode::W => 0x11,
            Scancode::E => 0x12,
            Scancode::R => 0x13,
            Scancode::T => 0x14,
            Scancode::Y => 0x15,
            Scancode::U => 0x16,
            Scancode::I => 0x17,
            Scancode::O => 0x18,
            Scancode::P => 0x19,
            Scancode::LeftBracket => 0x1A,
            Scancode::RightBracket => 0x1B,
            Scancode::Return => 0x1C,
            Scancode::Return2 => 0x1C,
            Scancode::KpEnter => 0x1C,
            Scancode::LCtrl => 0x1D,
            Scancode::A => 0x1E,
            Scancode::S => 0x1F,
            Scancode::D => 0x20,
            Scancode::F => 0x21,
            Scancode::G => 0x22,
            Scancode::H => 0x23,
            Scancode::J => 0x24,
            Scancode::K => 0x25,
            Scancode::L => 0x26,
            Scancode::Semicolon => 0x27,
            Scancode::Apostrophe => 0x28,
            Scancode::Grave => 0x29,
            Scancode::LShift => 0x2A,
            Scancode::Backslash => 0x2B,
            Scancode::Z => 0x2C,
            Scancode::X => 0x2D,
            Scancode::C => 0x2E,
            Scancode::V => 0x2F,
            Scancode::B => 0x30,
            Scancode::N => 0x31,
            Scancode::M => 0x32,
            Scancode::Comma => 0x33,
            Scancode::Period => 0x34,
            Scancode::Slash => 0x35,
            Scancode::RShift => 0x36,
            Scancode::KpMultiply => 0x37,
            Scancode::LAlt => 0x38,
            Scancode::Space => 0x39,
            Scancode::CapsLock => 0x3A,
            Scancode::F1 => 0x3B,
            Scancode::F2 => 0x3C,
            Scancode::F3 => 0x3D,
            Scancode::F4 => 0x3E,
            Scancode::F5 => 0x3F,
            Scancode::F6 => 0x40,
            Scancode::F7 => 0x41,
            Scancode::F8 => 0x42,
            Scancode::F9 => 0x43,
            Scancode::F10 => 0x44,
            Scancode::NumLockClear => 0x45,
            Scancode::ScrollLock => 0x46,
            Scancode::Kp7 => 0x47,
            Scancode::Home => 0x47,
            Scancode::Kp8 => 0x48,
            Scancode::Up => 0x48,
            Scancode::Kp9 => 0x49,
            Scancode::PageUp => 0x49,
            Scancode::KpMinus => 0x4A,
            Scancode::Kp4 => 0x4B,
            Scancode::Left => 0x4B,
            Scancode::Kp5 => 0x4C,
            Scancode::Kp6 => 0x4D,
            Scancode::Right => 0x4D,
            Scancode::KpPlus => 0x4E,
            Scancode::Kp1 => 0x4F,
            Scancode::End => 0x4F,
            Scancode::Kp2 => 0x50,
            Scancode::Down => 0x50,
            Scancode::Kp3 => 0x51,
            Scancode::PageDown => 0x51,
            Scancode::Kp0 => 0x52,
            Scancode::Insert => 0x52,
            Scancode::KpPeriod => 0x53,
            Scancode::Delete => 0x53,
            _ => 0x00,
        }
    }
}
