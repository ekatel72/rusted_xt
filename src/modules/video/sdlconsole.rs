#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine_types::MACHINE_t;
use crate::modules::input::mouse::{
    MOUSE_ACTION_LEFT, MOUSE_ACTION_MOVE, MOUSE_ACTION_RIGHT, MOUSE_PRESSED, MOUSE_t,
};
use crate::modules::input::sdlkeys::{
    SDLK_F11, SDLK_F12, SDLK_LALT, SDLK_LCTRL, sdlconsole_translateMatrix,
};
use crate::modules::video::sdlevent::*;
use crate::timing::{TIMING_DISABLED, Timing};
use crate::types::{MOUSE_NEITHER, MOUSE_UNPRESSED, SDL_Keycode};

use core::cmp::{max, min};
use core::ffi::c_void;
use core::mem::zeroed;
use core::ptr::null_mut;
use std::sync::{Arc, Mutex};

pub type SDL_bool = u32;
pub const SDL_FALSE: SDL_bool = 0;
pub const SDL_TRUE: SDL_bool = 1;
pub const SDL_INIT_VIDEO: u32 = 32;
pub const SDL_WINDOWPOS_UNDEFINED_MASK: u32 = 0x1FFF0000;
pub const SDL_WINDOWPOS_UNDEFINED: u32 = SDL_WINDOWPOS_UNDEFINED_MASK | 0;
pub const SDL_WINDOW_OPENGL: u32 = 2;
pub const SDL_PIXELFORMAT_ARGB8888: u32 = 372645892;
pub const SDL_TEXTUREACCESS_STREAMING: i32 = 1;
pub const SDL_KEYDOWN: u32 = 768;
pub const SDL_KEYUP: u32 = 769;
pub const SDL_MOUSEMOTION: u32 = 1024;
pub const SDL_QUIT: u32 = 256;
pub const SDLCONSOLE_EVENT_KEY: i32 = 1;
pub const SDLCONSOLE_EVENT_NONE: i32 = 0;
pub const SDLCONSOLE_EVENT_DEBUG_1: i32 = 3;
pub const SDLCONSOLE_EVENT_DEBUG_2: i32 = 4;
pub const SDLCONSOLE_EVENT_QUIT: i32 = 2;

pub const SDL_MOUSEBUTTONDOWN: u32 = 1025;
pub const SDL_MOUSEBUTTONUP: u32 = 1026;
pub const SDL_BUTTON_LEFT: u32 = 1;
pub const SDL_BUTTON_RIGHT: u32 = 3;

unsafe extern "C" {
    pub fn SDL_Init(flags: u32) -> i32;
    pub fn SDL_CreateWindow(
        title: *const i8,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        flags: u32,
    ) -> *mut SDL_Window;
    pub fn SDL_DestroyWindow(window: *mut SDL_Window);
    pub fn SDL_DestroyRenderer(renderer: *mut SDL_Renderer);
    pub fn SDL_DestroyTexture(texture: *mut SDL_Texture);
    pub fn SDL_SetWindowSize(window: *mut SDL_Window, w: i32, h: i32);
    pub fn SDL_CreateRenderer(window: *mut SDL_Window, index: i32, flags: u32)
    -> *mut SDL_Renderer;
    pub fn SDL_CreateTexture(
        renderer: *mut SDL_Renderer,
        format: u32,
        access: i32,
        w: i32,
        h: i32,
    ) -> *mut SDL_Texture;
    pub fn SDL_SetWindowTitle(window: *mut SDL_Window, title: *const i8);

    pub fn SDL_PollEvent(event: *mut SDL_Event) -> i32;
    pub fn SDL_UpdateTexture(
        texture: *mut SDL_Texture,
        rect: *const SDL_Rect,
        pixels: *const c_void,
        pitch: i32,
    ) -> i32;
    pub fn SDL_RenderClear(renderer: *mut SDL_Renderer) -> i32;
    pub fn SDL_RenderCopy(
        renderer: *mut SDL_Renderer,
        texture: *mut SDL_Texture,
        srcrect: *const SDL_Rect,
        dstrect: *const SDL_Rect,
    ) -> i32;
    pub fn SDL_RenderPresent(renderer: *mut SDL_Renderer);
    pub fn SDL_SetRelativeMouseMode(enabled: SDL_bool) -> i32;
}

const WIN_WIDTH: i32 = 640;
const WIN_HEIGHT: i32 = 400;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_Window {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_Renderer {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_Texture {
    _unused: [u8; 0],
}

#[derive(Debug, Clone)]
pub struct SdlConsole {
    pub window: *mut SDL_Window,
    pub renderer: *mut SDL_Renderer,
    pub texture: *mut SDL_Texture,
    pub frameTime: [u64; 30],
    pub curkey: u8,
    pub lastKey: u8,
    pub frameIdx: u8,
    pub grabbed: bool,
    pub ctrl: u8,
    pub alt: u8,
    pub curw: i32,
    pub curh: i32,
    pub title: String,
    pub lasttime: u64,
    pub doRepeat: bool,
    pub keyTimer: Option<u32>,
    pub mouse: *mut MOUSE_t,
    pub timing: *mut Timing,
}

impl SdlConsole {
    pub fn build(title: String, machine: &mut MACHINE_t) -> Arc<Mutex<SdlConsole>> {
        unsafe {
            let mouse: *mut MOUSE_t = &mut machine.mouse;
            if SDL_Init(SDL_INIT_VIDEO) != 0 {
                panic!("SDL_Init failed");
            };

            let window = SDL_CreateWindow(
                title.as_ptr() as *const i8,
                SDL_WINDOWPOS_UNDEFINED as i32,
                SDL_WINDOWPOS_UNDEFINED as i32,
                WIN_WIDTH,
                WIN_HEIGHT,
                SDL_WINDOW_OPENGL,
            );
            if window == null_mut() {
                panic!("SDL_CreateWindow failed");
            }
            SDL_SetWindowSize(window, WIN_WIDTH, WIN_HEIGHT);

            let renderer = SDL_CreateRenderer(window, -1, 0);
            if renderer == null_mut() {
                SDL_DestroyWindow(window);
                panic!("SDL_CreateRenderer failed");
            }

            let texture = SDL_CreateTexture(
                renderer,
                SDL_PIXELFORMAT_ARGB8888,
                SDL_TEXTUREACCESS_STREAMING,
                WIN_WIDTH,
                WIN_HEIGHT,
            );
            if texture == null_mut() {
                SDL_DestroyWindow(window);
                SDL_DestroyRenderer(renderer);
                panic!("SDL_CreateTexture failed");
            }
            let timing: *mut Timing = &mut machine.timing;
            let inst = Arc::new(Mutex::new(SdlConsole {
                title,
                window,
                renderer,
                texture,
                curw: WIN_WIDTH,
                curh: WIN_HEIGHT,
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
                mouse,
                timing,
            }));
            let keyTimer = Timing::addTimer(
                timing,
                Self::keyRepeat(timing, inst.clone()),
                2.0,
                TIMING_DISABLED,
            );
            inst.lock().unwrap().keyTimer = Some(keyTimer);
            inst
        }
    }
    pub fn mousegrab(&mut self) {
        unsafe {
            self.ctrl = 0;
            self.alt = 0;
            if self.grabbed {
                SDL_SetRelativeMouseMode(SDL_FALSE);
                self.grabbed = false;
            } else {
                SDL_SetRelativeMouseMode(SDL_TRUE);
                self.grabbed = true;
            }
        }
    }
    pub fn scancode(&self) -> u8 {
        self.curkey
    }

    pub fn set_window(&mut self, w: i32, h: i32) {
        unsafe {
            SDL_SetWindowSize(self.window, w, h);

            if !self.renderer.is_null() {
                SDL_DestroyRenderer(self.renderer);
                self.renderer = null_mut();
            }
            self.renderer = SDL_CreateRenderer(self.window, -1, 0);
            if self.renderer == null_mut() {
                self.destroy_all();
                panic!("SDL_CreateRenderer failed");
            }

            if !self.texture.is_null() {
                SDL_DestroyTexture(self.texture);
                self.texture = null_mut();
            }
            self.texture = SDL_CreateTexture(
                self.renderer,
                SDL_PIXELFORMAT_ARGB8888,
                SDL_TEXTUREACCESS_STREAMING,
                w,
                h,
            );
            if self.texture == null_mut() {
                self.destroy_all();
                panic!("SDL_CreateTexture failed");
            }
            self.curw = w;
            self.curh = h;
        }
    }

    pub fn blit(&mut self, pixels: *mut u32, w: i32, h: i32, stride: i32) {
        unsafe {
            let curtime = Timing::getCur();

            if (w != self.curw) || (h != self.curh) {
                self.set_window(w, h);
            }
            SDL_UpdateTexture(self.texture, null_mut(), pixels as *mut c_void, stride);
            SDL_RenderClear(self.renderer);
            SDL_RenderCopy(self.renderer, self.texture, null_mut(), null_mut());
            SDL_RenderPresent(self.renderer);

            if self.lasttime != 0 {
                let idx = min(self.frameIdx as usize, self.frameTime.len() - 1);
                self.frameTime[idx] = curtime - self.lasttime;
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

                    let v = ((Timing::getFreq(self.timing) * 10) / max(1, curavg)) / 10;
                    let s = format!("{:.2} FPS", v);
                    self.set_title(&s);
                }
            }
            self.lasttime = curtime;
        }
    }

    pub fn poll_event(&mut self) -> i32 {
        unsafe {
            let mut event: SDL_Event = zeroed::<SDL_Event>();

            if self.doRepeat {
                self.doRepeat = false;
                self.curkey = self.lastKey;
                return SDLCONSOLE_EVENT_KEY;
            }
            if SDL_PollEvent(&mut event) == 0 {
                return SDLCONSOLE_EVENT_NONE;
            }

            match event.type_ {
                SDL_KEYDOWN => {
                    if event.key.repeat != 0 {
                        return SDLCONSOLE_EVENT_NONE;
                    }

                    match event.key.keysym.sym as u32 {
                        SDLK_F11 => return SDLCONSOLE_EVENT_DEBUG_1,
                        SDLK_F12 => return SDLCONSOLE_EVENT_DEBUG_2,
                        _ => {
                            if event.key.keysym.sym == SDLK_LCTRL as i32 {
                                self.ctrl = 1
                            };
                            if event.key.keysym.sym == SDLK_LALT as i32 {
                                self.alt = 1
                            };
                            if (self.ctrl & self.alt) != 0 {
                                self.mousegrab();
                            }
                            self.curkey = Self::translateScancode(event.key.keysym.sym);
                            if self.curkey == 0x00 {
                                return SDLCONSOLE_EVENT_NONE;
                            } else {
                                self.lastKey = self.curkey;
                                Timing::updateIntervalFreq(
                                    self.timing,
                                    self.keyTimer.unwrap(),
                                    2.0,
                                );
                                Timing::timerEnable(self.timing, self.keyTimer.unwrap());
                                return SDLCONSOLE_EVENT_KEY;
                            }
                        }
                    }
                }
                SDL_KEYUP => {
                    if event.key.repeat != 0 {
                        return SDLCONSOLE_EVENT_NONE;
                    }
                    if event.key.keysym.sym == SDLK_LCTRL as i32 {
                        self.ctrl = 0;
                    }
                    if event.key.keysym.sym == SDLK_LALT as i32 {
                        self.alt = 0;
                    }
                    self.curkey = Self::translateScancode(event.key.keysym.sym) | 0x80;
                    if (self.curkey & 0x7F) == self.lastKey {
                        Timing::timerDisable(self.timing, self.keyTimer.unwrap());
                    }
                    return if self.curkey == 0x80 {
                        SDLCONSOLE_EVENT_NONE
                    } else {
                        SDLCONSOLE_EVENT_KEY
                    };
                }
                SDL_MOUSEMOTION => {
                    if self.grabbed {
                        MOUSE_t::action(
                            self.mouse,
                            MOUSE_ACTION_MOVE,
                            MOUSE_NEITHER as u8,
                            max(-128, min(event.motion.xrel, 127)),
                            max(-128, min(event.motion.yrel, 127)),
                        );
                    }
                    return SDLCONSOLE_EVENT_NONE;
                }
                SDL_MOUSEBUTTONDOWN | SDL_MOUSEBUTTONUP => {
                    let mut action: u8 = 0;
                    if event.button.button == SDL_BUTTON_LEFT as u8 {
                        action = MOUSE_ACTION_LEFT;
                        if self.grabbed {
                            self.mousegrab();
                            // break is not valid here in Rust, we just continue execution
                        }
                    } else if event.button.button == SDL_BUTTON_RIGHT as u8 {
                        action = MOUSE_ACTION_RIGHT;
                    }
                    if self.grabbed {
                        let state = if event.button.state == 1 {
                            MOUSE_PRESSED
                        } else {
                            MOUSE_UNPRESSED as u8
                        };
                        MOUSE_t::action(self.mouse, action, state, 0, 0);
                    }
                    return SDLCONSOLE_EVENT_NONE;
                }
                SDL_QUIT => {
                    return SDLCONSOLE_EVENT_QUIT as i32;
                }
                _ => {}
            }
            return SDLCONSOLE_EVENT_NONE;
        }
    }

    pub fn destroy_all(&mut self) {
        unsafe {
            if !self.window.is_null() {
                SDL_DestroyWindow(self.window);
                self.window = null_mut();
            }
            if !self.renderer.is_null() {
                SDL_DestroyRenderer(self.renderer);
                self.renderer = null_mut();
            }
            if !self.renderer.is_null() {
                SDL_DestroyTexture(self.texture);
                self.texture = null_mut();
            }
        }
    }

    fn set_title(&mut self, title: &String) {
        unsafe {
            let s = format!("{} - {}", self.title, title);
            SDL_SetWindowTitle(self.window, s.as_ptr() as *const i8);
        }
    }

    fn keyRepeat(timing: *mut Timing, con: Arc<Mutex<SdlConsole>>) -> Box<dyn FnMut()> {
        Box::new(move || {
            let mut con = con.lock().unwrap();
            con.doRepeat = true;
            Timing::updateIntervalFreq(timing, con.keyTimer.unwrap(), 15.0);
        })
    }

    fn translateScancode(keyval: SDL_Keycode) -> u8 {
        for i in 0usize..95 {
            if keyval == sdlconsole_translateMatrix[i][0] as SDL_Keycode {
                return sdlconsole_translateMatrix[i][1] as u8;
            }
        }
        0x00
    }
}
