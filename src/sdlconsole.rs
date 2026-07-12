use sdl2::Sdl;
use sdl2::mouse::MouseButton;
use sdl2::render::{Canvas, Texture, TextureAccess};
use sdl2::video::Window;

use crate::machine::now_us_from_epoch;

use bytemuck;
use core::cmp::{max, min};
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::PixelFormatEnum;

pub const WIN_WIDTH: u32 = 640;
pub const WIN_HEIGHT: u32 = 400;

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
    pub btn_pressed: bool,
    pub x_rel: i32,
    pub y_rel: i32,
}

pub struct SdlConsole {
    context: Sdl,
    canvas: Canvas<Window>,
    texture: Texture<'static>,
    frameTime: [u64; 30],
    curkey: u8,
    frameIdx: u8,
    grabbed: bool,
    ctrl: u8,
    alt: u8,
    title: String,
    lasttime: u64,
}

impl SdlConsole {
    pub fn new(title: String, context: Sdl) -> SdlConsole {
        let video = context.video().unwrap();
        let window = video
            .window(title.as_str(), WIN_WIDTH, WIN_HEIGHT)
            .position_centered()
            .build()
            .unwrap();
        let canvas = window.into_canvas().present_vsync().build().unwrap();
        let tc = canvas.texture_creator();
        let tex = tc
            .create_texture(
                PixelFormatEnum::ARGB8888,
                TextureAccess::Streaming,
                WIN_WIDTH,
                WIN_HEIGHT,
            )
            .unwrap();
        let texture = unsafe { std::mem::transmute::<Texture<'_>, Texture<'static>>(tex) };

        SdlConsole {
            title,
            context,
            canvas,
            texture,
            frameTime: [0; 30],
            curkey: 0,
            frameIdx: 0,
            grabbed: false,
            ctrl: 0,
            alt: 0,
            lasttime: 0,
        }
    }

    pub fn scancode(&self) -> u8 {
        self.curkey
    }

    pub fn blit(&mut self, pixels: &[u32], stride: usize) {
        let curtime = now_us_from_epoch();

        let v8 = bytemuck::cast_slice(pixels);
        if let Err(_) = self.texture.update(None, v8, stride) {
            panic!("texture.update() failed");
        }
        self.canvas.clear();
        if let Err(_) = self.canvas.copy(&self.texture, None, None) {
            panic!("canvas.copy() failed")
        }
        self.canvas.present();

        let lasttime = self.lasttime;

        if lasttime != 0 {
            let s = {
                let idx = min(self.frameIdx as usize, self.frameTime.len() - 1);
                self.frameTime[idx] = curtime.saturating_sub(lasttime);
                self.frameIdx += 1;
                if self.frameIdx >= 30 {
                    self.frameIdx = 0;
                    let mut avgcount: u64 = 0;
                    let mut curavg = 0;
                    for i in 0..30 {
                        if self.frameTime[i] != 0 {
                            curavg += self.frameTime[i];
                            avgcount += 1;
                        }
                    }
                    curavg /= max(1, avgcount);

                    let v = ((10_000_000) / max(1, curavg)) / 10;
                    format!("{:.2} FPS", v)
                } else {
                    String::from("")
                }
            };
            if !s.is_empty() {
                self.set_title(&s);
            }
        }
        self.lasttime = curtime;
    }

    pub fn poll_events(&mut self) -> Vec<ConsoleEvent> {
        let mut events: Vec<ConsoleEvent> = Vec::new();
        let context = self.context.clone();
        let mut evt_pomp = context.event_pump().unwrap();
        for event in evt_pomp.poll_iter() {
            match event {
                Event::Quit { .. } => {
                    events.push(ConsoleEvent {
                        type_: ConsoleEventType::Quit,
                        btn_pressed: false,
                        x_rel: 0,
                        y_rel: 0,
                    });
                }
                Event::KeyDown {
                    keycode: Some(keycode),
                    scancode: Some(scancode),
                    repeat,
                    ..
                } => match keycode {
                    Keycode::F11 => {
                        events.push(ConsoleEvent {
                            type_: ConsoleEventType::Debug1,
                            btn_pressed: false,
                            x_rel: 0,
                            y_rel: 0,
                        });
                    }
                    Keycode::F12 => {
                        events.push(ConsoleEvent {
                            type_: ConsoleEventType::Debug2,
                            btn_pressed: false,
                            x_rel: 0,
                            y_rel: 0,
                        });
                    }
                    _ => {
                        if repeat {
                            continue;
                        }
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
                        if self.curkey() != 0x00 {
                            events.push(ConsoleEvent {
                                type_: ConsoleEventType::EventKey,
                                btn_pressed: false,
                                x_rel: 0,
                                y_rel: 0,
                            });
                        }
                    }
                },
                Event::KeyUp {
                    keycode,
                    scancode,
                    repeat,
                    ..
                } => {
                    if repeat {
                        continue;
                    }
                    if keycode == Some(Keycode::LCTRL) {
                        self.set_ctrl(0);
                    }
                    if keycode == Some(Keycode::LALT) {
                        self.set_alt(0);
                    }
                    self.set_curkey(Self::translate_scancode(scancode.unwrap()) | 0x80);
                    if self.curkey() != 0x80 {
                        events.push(ConsoleEvent {
                            type_: ConsoleEventType::EventKey,
                            btn_pressed: false,
                            x_rel: 0,
                            y_rel: 0,
                        });
                    }
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    if self.grabbed() {
                        events.push(ConsoleEvent {
                            type_: ConsoleEventType::MouseMove,
                            btn_pressed: false,
                            x_rel: max(-128, min(xrel, 127)),
                            y_rel: max(-128, min(yrel, 127)),
                        });
                    }
                }
                Event::MouseButtonDown { mouse_btn, .. } => {
                    if mouse_btn == MouseButton::Left {
                        if !self.grabbed() {
                            self.mousegrab();
                            continue;
                        }
                    }
                    let con_evt = ConsoleEvent {
                        type_: match mouse_btn {
                            MouseButton::Left => ConsoleEventType::MouseLeft,
                            MouseButton::Right => ConsoleEventType::MouseRight,
                            _ => ConsoleEventType::None,
                        },
                        btn_pressed: self.grabbed(),
                        x_rel: 0,
                        y_rel: 0,
                    };
                    if con_evt.type_ != ConsoleEventType::None {
                        events.push(con_evt);
                    }
                }
                Event::MouseButtonUp { mouse_btn, .. } => {
                    if mouse_btn == MouseButton::Left {
                        if !self.grabbed() {
                            self.mousegrab();
                            continue;
                        }
                    }
                    let con_evt = ConsoleEvent {
                        type_: match mouse_btn {
                            MouseButton::Left => ConsoleEventType::MouseLeft,
                            MouseButton::Right => ConsoleEventType::MouseRight,
                            _ => ConsoleEventType::None,
                        },
                        btn_pressed: false,
                        x_rel: 0,
                        y_rel: 0,
                    };
                    if con_evt.type_ != ConsoleEventType::None && self.grabbed() {
                        events.push(con_evt);
                    }
                }
                _ => {}
            }
        }
        events
    }

    fn mousegrab(&mut self) {
        self.ctrl = 0;
        self.alt = 0;
        let context = self.context.clone();
        if self.grabbed {
            context.mouse().set_relative_mouse_mode(false);
            self.grabbed = false;
        } else {
            context.mouse().set_relative_mouse_mode(false);
            self.grabbed = true;
        }
    }

    fn set_title(&mut self, title: &str) {
        let title = { format!("{} - {}", self.title, title) };
        if let Err(_) = self.canvas.window_mut().set_title(&title) {
            panic!("window.set_title() failed");
        }
    }

    fn ctrl(&self) -> u8 {
        self.ctrl
    }

    fn alt(&self) -> u8 {
        self.alt
    }

    fn curkey(&self) -> u8 {
        self.curkey
    }

    fn grabbed(&self) -> bool {
        self.grabbed
    }

    fn set_curkey(&mut self, v: u8) {
        self.curkey = v;
    }

    fn set_ctrl(&mut self, v: u8) {
        self.ctrl = v;
    }

    fn set_alt(&mut self, v: u8) {
        self.alt = v;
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
