#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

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
pub const SDLCONSOLE_EVENT_QUIT: c_uint = 2;

pub const SDL_MOUSEBUTTONDOWN: c_uint = 1025;
pub const SDL_MOUSEBUTTONUP: c_uint = 1026;
pub const SDL_BUTTON_LEFT: c_uint = 1;
pub const SDL_BUTTON_RIGHT: c_uint = 3;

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

#[unsafe(no_mangle)]
pub static mut sdlconsole_window: *mut SDL_Window = null_mut();
#[unsafe(no_mangle)]
pub static mut sdlconsole_renderer: *mut SDL_Renderer = null_mut();
#[unsafe(no_mangle)]
pub static mut sdlconsole_texture: *mut SDL_Texture = null_mut();

static mut sdlconsole_frameTime: [c_ulong; 30] = [0; 30];
static mut sdlconsole_keyTimer: c_uint = 0;
static mut sdlconsole_curkey: c_uchar = 0;
static mut sdlconsole_lastKey: c_uchar = 0;
static mut sdlconsole_frameIdx: c_uchar = 0;
static mut sdlconsole_grabbed: c_uchar = 0;
static mut sdlconsole_ctrl: c_uchar = 0;
static mut sdlconsole_alt: c_uchar = 0;
static mut sdlconsole_doRepeat: c_uchar = 0;

#[unsafe(no_mangle)]
pub static mut sdlconsole_curw: c_int = 0;
#[unsafe(no_mangle)]
pub static mut sdlconsole_curh: c_int = 0;

static mut sdlconsole_title: *mut c_uchar = null_mut();

#[unsafe(no_mangle)]
unsafe extern "C" fn sdlconsole_mousegrab() {
    sdlconsole_ctrl = 0;
    sdlconsole_alt = 0;
    if sdlconsole_grabbed != 0 {
        SDL_SetRelativeMouseMode(SDL_FALSE);
        sdlconsole_grabbed = 0;
    } else {
        SDL_SetRelativeMouseMode(SDL_TRUE);
        sdlconsole_grabbed = 1;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sdlconsole_keyRepeat(_: *mut c_void) {
    unsafe {
        sdlconsole_doRepeat = 1;
        timing_updateIntervalFreq(sdlconsole_keyTimer, 15.0);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlconsole_init(title: *mut c_char) -> c_int {
    unsafe {
        if SDL_Init(SDL_INIT_VIDEO) != 0 {
            return -1;
        };

        sdlconsole_title = title;

        sdlconsole_window = SDL_CreateWindow(
            sdlconsole_title,
            SDL_WINDOWPOS_UNDEFINED as c_int,
            SDL_WINDOWPOS_UNDEFINED as c_int,
            640,
            400,
            SDL_WINDOW_OPENGL,
        );
        if sdlconsole_window == null_mut() {
            return -1;
        }

        if sdlconsole_setWindow(640, 400) != 0 {
            return -1;
        }

        sdlconsole_keyTimer = timing_addTimer(
            sdlconsole_keyRepeat as *mut c_void,
            null_mut(),
            2.0,
            TIMING_DISABLED,
        );

        return 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlconsole_blit(pixels: *mut u32, w: c_int, h: c_int, stride: c_int) {
    unsafe {
        static mut lasttime: c_ulong = 0;
        let curtime = timing_getCur();

        if (w != sdlconsole_curw) || (h != sdlconsole_curh) {
            sdlconsole_setWindow(w, h);
        }
        SDL_UpdateTexture(
            sdlconsole_texture,
            null_mut(),
            pixels as *mut c_void,
            stride,
        );
        SDL_RenderClear(sdlconsole_renderer);
        SDL_RenderCopy(
            sdlconsole_renderer,
            sdlconsole_texture,
            null_mut(),
            null_mut(),
        );
        SDL_RenderPresent(sdlconsole_renderer);

        if lasttime != 0 {
            let idx = min(sdlconsole_frameIdx as usize, sdlconsole_frameTime.len() - 1);
            sdlconsole_frameTime[idx] = curtime - lasttime;
            sdlconsole_frameIdx += 1;
            if sdlconsole_frameIdx >= 30 {
                sdlconsole_frameIdx = 0;
                let mut avgcount: c_ulong = 0;
                let mut curavg = 0;
                for i in 0..30 {
                    if sdlconsole_frameTime[i] != 0 {
                        curavg += sdlconsole_frameTime[i];
                        avgcount += 1;
                    }
                }
                curavg /= max(1, avgcount);
                let mut tmp: [c_char; 64] = ['\0' as c_char; 64];

                let v = ((timing_getFreq() * 10) / max(1, curavg)) / 10;
                sprintf(tmp.as_mut_ptr(), "%.2f FPS".as_ptr(), v);
                sdlconsole_setTitle(tmp.as_mut_ptr());
            }
        }
        lasttime = curtime;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlconsole_loop() -> c_int {
    unsafe {
        let mut event: SDL_Event = zeroed::<SDL_Event>();

        if sdlconsole_doRepeat != 0 {
            sdlconsole_doRepeat = 0;
            sdlconsole_curkey = sdlconsole_lastKey;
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
                            sdlconsole_ctrl = 1
                        };
                        if event.key.keysym.sym == SDLK_LALT as c_int {
                            sdlconsole_alt = 1
                        };
                        if (sdlconsole_ctrl & sdlconsole_alt) != 0 {
                            sdlconsole_mousegrab();
                        }
                        sdlconsole_curkey = sdlconsole_translateScancode(event.key.keysym.sym);
                        if sdlconsole_curkey == 0x00 {
                            return SDLCONSOLE_EVENT_NONE;
                        } else {
                            sdlconsole_lastKey = sdlconsole_curkey;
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
                    sdlconsole_ctrl = 0;
                }
                if event.key.keysym.sym == SDLK_LALT as c_int {
                    sdlconsole_alt = 0;
                }
                sdlconsole_curkey = sdlconsole_translateScancode(event.key.keysym.sym) | 0x80;
                if (sdlconsole_curkey & 0x7F) == sdlconsole_lastKey {
                    timing_timerDisable(sdlconsole_keyTimer);
                }
                return if sdlconsole_curkey == 0x80 {
                    SDLCONSOLE_EVENT_NONE
                } else {
                    SDLCONSOLE_EVENT_KEY
                };
            }
            SDL_MOUSEMOTION => {
                if sdlconsole_grabbed != 0 {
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
                    if sdlconsole_grabbed == 0 {
                        sdlconsole_mousegrab();
                        // break is not valid here in Rust, we just continue execution
                    }
                } else if event.button.button == SDL_BUTTON_RIGHT as c_uchar {
                    action = MOUSE_ACTION_RIGHT;
                }
                if sdlconsole_grabbed != 0 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlconsole_getScancode() -> c_uchar {
    unsafe {
        return sdlconsole_curkey;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlconsole_translateScancode(keyval: SDL_Keycode) -> c_uchar {
    unsafe {
        for i in 0usize..95 {
            if keyval == sdlconsole_translateMatrix[i][0] as SDL_Keycode {
                return sdlconsole_translateMatrix[i][1] as c_uchar;
            }
        }
        return 0x00;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlconsole_setWindow(w: c_int, h: c_int) -> c_int {
    unsafe {
        if sdlconsole_renderer != null_mut() {
            SDL_DestroyRenderer(sdlconsole_renderer)
        }
        if sdlconsole_texture != null_mut() {
            SDL_DestroyTexture(sdlconsole_texture)
        }
        sdlconsole_renderer = null_mut();
        sdlconsole_texture = null_mut();

        SDL_SetWindowSize(sdlconsole_window, w, h);

        sdlconsole_renderer = SDL_CreateRenderer(sdlconsole_window, -1, 0);
        if sdlconsole_renderer == null_mut() {
            return -1;
        }

        sdlconsole_texture = SDL_CreateTexture(
            sdlconsole_renderer,
            SDL_PIXELFORMAT_ARGB8888,
            SDL_TEXTUREACCESS_STREAMING,
            w,
            h,
        );
        if sdlconsole_texture == null_mut() {
            return -1;
        }

        sdlconsole_curw = w;
        sdlconsole_curh = h;

        return 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlconsole_setTitle(title: *mut c_char) {
    unsafe {
        let mut tmp: [c_char; 1024] = ['\0' as c_char; 1024];
        sprintf(
            tmp.as_mut_ptr(),
            "%s - %s".as_ptr(),
            sdlconsole_title,
            title,
        );
        SDL_SetWindowTitle(sdlconsole_window, tmp.as_mut_ptr());
    }
}
