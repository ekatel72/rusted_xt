#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::modules::input::mouse::{
    MOUSE_ACTION_LEFT, MOUSE_ACTION_MOVE, MOUSE_ACTION_RIGHT, MOUSE_PRESSED, mouse_action,
};
use crate::modules::input::sdlkeys::{
    SDLK_F11, SDLK_F12, SDLK_LALT, SDLK_LCTRL, sdlconsole_translateMatrix,
};
use crate::modules::video::sdlevent::*;
use crate::timing::{
    TIMING_DISABLED, timing_addTimer, timing_timerDisable, timing_timerEnable,
    timing_updateIntervalFreq,
};
use crate::types::{MOUSE_NEITHER, MOUSE_UNPRESSED, SDL_Keycode};

use core::cmp::{max, min};
use core::ffi::{c_char, c_int, c_uchar, c_uint, c_ulong, c_void};
use core::mem::zeroed;
use core::ptr::null_mut;
use std::sync::{Arc, Mutex};

pub type SDL_bool = c_uint;
pub const SDL_FALSE: SDL_bool = 0;
pub const SDL_TRUE: SDL_bool = 1;
pub const SDL_INIT_VIDEO: c_uint = 32;
pub const SDL_WINDOWPOS_UNDEFINED_MASK: c_uint = 0x1FFF0000;
pub const SDL_WINDOWPOS_UNDEFINED: c_uint = SDL_WINDOWPOS_UNDEFINED_MASK | 0;
pub const SDL_WINDOW_OPENGL: c_uint = 2;
pub const SDL_PIXELFORMAT_ARGB8888: c_uint = 372645892;
pub const SDL_TEXTUREACCESS_STREAMING: c_int = 1;
pub const SDL_KEYDOWN: c_uint = 768;
pub const SDL_KEYUP: c_uint = 769;
pub const SDL_MOUSEMOTION: c_uint = 1024;
pub const SDL_QUIT: c_uint = 256;
pub const SDLCONSOLE_EVENT_KEY: c_int = 1;
pub const SDLCONSOLE_EVENT_NONE: c_int = 0;
pub const SDLCONSOLE_EVENT_DEBUG_1: c_int = 3;
pub const SDLCONSOLE_EVENT_DEBUG_2: c_int = 4;
pub const SDLCONSOLE_EVENT_QUIT: c_int = 2;

pub const SDL_MOUSEBUTTONDOWN: c_uint = 1025;
pub const SDL_MOUSEBUTTONUP: c_uint = 1026;
pub const SDL_BUTTON_LEFT: c_uint = 1;
pub const SDL_BUTTON_RIGHT: c_uint = 3;

static mut sdlconsole_doRepeat: bool = false;
static mut sdlconsole_keyTimer: u32 = 0;

unsafe extern "C" {
    pub fn SDL_Init(flags: c_uint) -> c_int;
    pub fn SDL_CreateWindow(
        title: *const c_char,
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        flags: c_uint,
    ) -> *mut SDL_Window;
    pub fn SDL_DestroyWindow(window: *mut SDL_Window);
    pub fn SDL_DestroyRenderer(renderer: *mut SDL_Renderer);
    pub fn SDL_DestroyTexture(texture: *mut SDL_Texture);
    pub fn SDL_SetWindowSize(window: *mut SDL_Window, w: c_int, h: c_int);
    pub fn SDL_CreateRenderer(
        window: *mut SDL_Window,
        index: c_int,
        flags: c_uint,
    ) -> *mut SDL_Renderer;
    pub fn SDL_CreateTexture(
        renderer: *mut SDL_Renderer,
        format: c_uint,
        access: c_int,
        w: c_int,
        h: c_int,
    ) -> *mut SDL_Texture;
    pub fn sprintf(__s: *mut c_char, __format: *const c_char, ...) -> c_int;
    pub fn SDL_SetWindowTitle(window: *mut SDL_Window, title: *const c_char);

    pub fn SDL_PollEvent(event: *mut SDL_Event) -> c_int;
    pub fn SDL_UpdateTexture(
        texture: *mut SDL_Texture,
        rect: *const SDL_Rect,
        pixels: *const c_void,
        pitch: c_int,
    ) -> c_int;
    pub fn SDL_RenderClear(renderer: *mut SDL_Renderer) -> c_int;
    pub fn SDL_RenderCopy(
        renderer: *mut SDL_Renderer,
        texture: *mut SDL_Texture,
        srcrect: *const SDL_Rect,
        dstrect: *const SDL_Rect,
    ) -> c_int;
    pub fn SDL_RenderPresent(renderer: *mut SDL_Renderer);
    pub fn SDL_SetRelativeMouseMode(enabled: SDL_bool) -> c_int;
    pub fn timing_getCur() -> c_ulong;
    pub fn timing_getFreq() -> c_ulong;
}

const WIN_WIDTH: i32 = 640;
const WIN_HEIGHT: i32 = 400;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_Rect {
    pub x: c_int,
    pub y: c_int,
    pub w: c_int,
    pub h: c_int,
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

#[derive(Debug, Copy, Clone)]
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
    pub title: *mut c_uchar,
    pub lasttime: u64,
}

impl SdlConsole {
    pub fn build(title: *mut c_char) -> Arc<Mutex<SdlConsole>> {
        unsafe {
            if SDL_Init(SDL_INIT_VIDEO) != 0 {
                panic!("SDL_Init failed");
            };

            let window = SDL_CreateWindow(
                title,
                SDL_WINDOWPOS_UNDEFINED as c_int,
                SDL_WINDOWPOS_UNDEFINED as c_int,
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

            sdlconsole_keyTimer = timing_addTimer(
                sdlconsole_keyRepeat as *mut c_void,
                null_mut(),
                2.0,
                TIMING_DISABLED,
            );

            Arc::new(Mutex::new(SdlConsole {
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
            }))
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
    pub fn scancode(&self) -> c_uchar {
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
            let curtime = timing_getCur();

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
                    let mut avgcount: c_ulong = 0;
                    let mut curavg = 0;
                    for i in 0..30 {
                        if self.frameTime[i] != 0 {
                            curavg += self.frameTime[i];
                            avgcount += 1;
                        }
                    }
                    curavg /= max(1, avgcount);
                    let mut tmp: [c_char; 64] = ['\0' as c_char; 64];

                    let v = ((timing_getFreq() * 10) / max(1, curavg)) / 10;
                    sprintf(tmp.as_mut_ptr(), "%.2f FPS".as_ptr(), v);
                    self.set_title(tmp.as_mut_ptr());
                }
            }
            self.lasttime = curtime;
        }
    }

    pub fn _loop(&mut self) -> c_int {
        unsafe {
            let mut event: SDL_Event = zeroed::<SDL_Event>();

            if sdlconsole_doRepeat {
                sdlconsole_doRepeat = false;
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

                    match event.key.keysym.sym as c_uint {
                        SDLK_F11 => return SDLCONSOLE_EVENT_DEBUG_1,
                        SDLK_F12 => return SDLCONSOLE_EVENT_DEBUG_2,
                        _ => {
                            if event.key.keysym.sym == SDLK_LCTRL as c_int {
                                self.ctrl = 1
                            };
                            if event.key.keysym.sym == SDLK_LALT as c_int {
                                self.alt = 1
                            };
                            if (self.ctrl & self.alt) != 0 {
                                self.mousegrab();
                            }
                            self.curkey = sdlconsole_translateScancode(event.key.keysym.sym);
                            if self.curkey == 0x00 {
                                return SDLCONSOLE_EVENT_NONE;
                            } else {
                                self.lastKey = self.curkey;
                                timing_updateIntervalFreq(sdlconsole_keyTimer, 2.0);
                                timing_timerEnable(sdlconsole_keyTimer);
                                return SDLCONSOLE_EVENT_KEY;
                            }
                        }
                    }
                }
                SDL_KEYUP => {
                    if event.key.repeat != 0 {
                        return SDLCONSOLE_EVENT_NONE;
                    }
                    if event.key.keysym.sym == SDLK_LCTRL as c_int {
                        self.ctrl = 0;
                    }
                    if event.key.keysym.sym == SDLK_LALT as c_int {
                        self.alt = 0;
                    }
                    self.curkey = sdlconsole_translateScancode(event.key.keysym.sym) | 0x80;
                    if (self.curkey & 0x7F) == self.lastKey {
                        timing_timerDisable(sdlconsole_keyTimer);
                    }
                    return if self.curkey == 0x80 {
                        SDLCONSOLE_EVENT_NONE
                    } else {
                        SDLCONSOLE_EVENT_KEY
                    };
                }
                SDL_MOUSEMOTION => {
                    if self.grabbed {
                        mouse_action(
                            MOUSE_ACTION_MOVE,
                            MOUSE_NEITHER as c_uchar,
                            max(-128, min(event.motion.xrel, 127)),
                            max(-128, min(event.motion.yrel, 127)),
                        );
                    }
                    return SDLCONSOLE_EVENT_NONE;
                }
                SDL_MOUSEBUTTONDOWN | SDL_MOUSEBUTTONUP => {
                    let mut action: c_uchar = 0;
                    if event.button.button == SDL_BUTTON_LEFT as c_uchar {
                        action = MOUSE_ACTION_LEFT;
                        if self.grabbed {
                            self.mousegrab();
                            // break is not valid here in Rust, we just continue execution
                        }
                    } else if event.button.button == SDL_BUTTON_RIGHT as c_uchar {
                        action = MOUSE_ACTION_RIGHT;
                    }
                    if self.grabbed {
                        let state = if event.button.state == 1 {
                            MOUSE_PRESSED
                        } else {
                            MOUSE_UNPRESSED as c_uchar
                        };
                        mouse_action(action, state, 0, 0);
                    }
                    return SDLCONSOLE_EVENT_NONE;
                }
                SDL_QUIT => {
                    return SDLCONSOLE_EVENT_QUIT as c_int;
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

    fn set_title(&mut self, title: *mut c_char) {
        unsafe {
            let mut tmp: [c_char; 1024] = ['\0' as c_char; 1024];
            sprintf(tmp.as_mut_ptr(), "%s - %s".as_ptr(), self.title, title);
            SDL_SetWindowTitle(self.window, tmp.as_mut_ptr());
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sdlconsole_keyRepeat(_: *mut c_void) {
    unsafe {
        sdlconsole_doRepeat = true;
        timing_updateIntervalFreq(sdlconsole_keyTimer, 15.0);
    }
}

fn sdlconsole_translateScancode(keyval: SDL_Keycode) -> c_uchar {
    for i in 0usize..95 {
        if keyval == sdlconsole_translateMatrix[i][0] as SDL_Keycode {
            return sdlconsole_translateMatrix[i][1] as c_uchar;
        }
    }
    0x00
}
