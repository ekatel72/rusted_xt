#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine::{MACHINE_t, Machine};
use crate::modules::input::mouse::{
    MOUSE, MOUSE_ACTION_LEFT, MOUSE_ACTION_MOVE, MOUSE_ACTION_RIGHT, MOUSE_PRESSED,
};
use crate::modules::input::mouse::{MOUSE_NEITHER, MOUSE_UNPRESSED};
use crate::modules::input::sdlkeys::{
    SDLK_F11, SDLK_F12, SDLK_LALT, SDLK_LCTRL, sdlconsole_translateMatrix,
};
use crate::modules::video::sdlevent::*;
use crate::sdl_timing::SdlTiming;
use crate::timing::{TimerCallBack, TimerRequest};

use core::cmp::{max, min};
use core::ffi::c_void;
use core::mem::zeroed;
use core::ptr::null_mut;
use std::cell::RefCell;
use std::rc::Rc;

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

#[derive(Clone)]
struct _SdlConsole {
    window: *mut SDL_Window,
    renderer: *mut SDL_Renderer,
    texture: *mut SDL_Texture,
    frameTime: [u64; 30],
    curkey: u8,
    lastKey: u8,
    frameIdx: u8,
    grabbed: bool,
    ctrl: u8,
    alt: u8,
    curw: i32,
    curh: i32,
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
    pub fn build(title: String, machine: &mut Machine, mut timing: SdlTiming) -> SdlConsole {
        unsafe {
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
            let mut inst = SdlConsole(Rc::new(RefCell::new(_SdlConsole {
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
                mouse: machine.mouse_clone(),
                timing: timing.clone(),
            })));
            let keyTimer = timing.addTimer(inst.keyRepeat(), 2.0, false);
            inst.0.borrow_mut().keyTimer = Some(keyTimer);
            inst
        }
    }

    pub fn scancode(&self) -> u8 {
        self.0.borrow().curkey
    }

    pub fn blit(&mut self, pixels: *mut u32, w: i32, h: i32, stride: i32) {
        unsafe {
            let curtime = SdlTiming::now();

            if (w != self.curw()) || (h != self.curh()) {
                self.set_window(w, h);
            }
            let tex = self.0.borrow_mut().texture;
            let rndr = self.0.borrow_mut().renderer;
            SDL_UpdateTexture(tex, null_mut(), pixels as *mut c_void, stride);
            SDL_RenderClear(rndr);
            SDL_RenderCopy(rndr, tex, null_mut(), null_mut());
            SDL_RenderPresent(rndr);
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
    }

    pub fn poll_event(&mut self) -> i32 {
        unsafe {
            let mut event: SDL_Event = zeroed::<SDL_Event>();

            if self.doRepeat() {
                self.set_doRepeat(false);
                self.set_curkey(self.lastKey());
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
                                self.set_ctrl(1);
                            }
                            if event.key.keysym.sym == SDLK_LALT as i32 {
                                self.set_alt(1);
                            }
                            if (self.ctrl() & self.alt()) != 0 {
                                self.mousegrab();
                            }
                            self.set_curkey(Self::translateScancode(event.key.keysym.sym));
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
                SDL_KEYUP => {
                    if event.key.repeat != 0 {
                        return SDLCONSOLE_EVENT_NONE;
                    }
                    if event.key.keysym.sym == SDLK_LCTRL as i32 {
                        self.set_ctrl(0);
                    }
                    if event.key.keysym.sym == SDLK_LALT as i32 {
                        self.set_alt(0);
                    }
                    self.set_curkey(Self::translateScancode(event.key.keysym.sym) | 0x80);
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
                SDL_MOUSEMOTION => {
                    if self.grabbed() {
                        self.0.borrow_mut().mouse.action(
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
                        if self.grabbed() {
                            self.mousegrab();
                            // break is not valid here in Rust, we just continue execution
                        }
                    } else if event.button.button == SDL_BUTTON_RIGHT as u8 {
                        action = MOUSE_ACTION_RIGHT;
                    }
                    if self.grabbed() {
                        let state = if event.button.state == 1 {
                            MOUSE_PRESSED
                        } else {
                            MOUSE_UNPRESSED as u8
                        };
                        self.0.borrow_mut().mouse.action(action, state, 0, 0);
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
            let mut ref_mut = self.0.borrow_mut();
            if !ref_mut.window.is_null() {
                SDL_DestroyWindow(ref_mut.window);
                ref_mut.window = null_mut();
            }
            if !ref_mut.renderer.is_null() {
                SDL_DestroyRenderer(ref_mut.renderer);
                ref_mut.renderer = null_mut();
            }
            if !ref_mut.texture.is_null() {
                SDL_DestroyTexture(ref_mut.texture);
                ref_mut.texture = null_mut();
            }
        }
    }

    fn set_window(&mut self, w: i32, h: i32) {
        unsafe {
            let mut ref_mut = self.0.borrow_mut();
            SDL_SetWindowSize(ref_mut.window, w, h);

            if !ref_mut.renderer.is_null() {
                SDL_DestroyRenderer(ref_mut.renderer);
                ref_mut.renderer = null_mut();
            }
            ref_mut.renderer = SDL_CreateRenderer(ref_mut.window, -1, 0);
            if ref_mut.renderer == null_mut() {
                if !ref_mut.window.is_null() {
                    SDL_DestroyWindow(ref_mut.window);
                    ref_mut.window = null_mut();
                }
                panic!("SDL_CreateRenderer failed");
            }

            if !ref_mut.texture.is_null() {
                SDL_DestroyTexture(ref_mut.texture);
                ref_mut.texture = null_mut();
            }
            ref_mut.texture = SDL_CreateTexture(
                ref_mut.renderer,
                SDL_PIXELFORMAT_ARGB8888,
                SDL_TEXTUREACCESS_STREAMING,
                w,
                h,
            );
            if ref_mut.texture == null_mut() {
                if !ref_mut.window.is_null() {
                    SDL_DestroyWindow(ref_mut.window);
                    ref_mut.window = null_mut();
                }
                if !ref_mut.renderer.is_null() {
                    SDL_DestroyRenderer(ref_mut.renderer);
                    ref_mut.renderer = null_mut();
                }
                panic!("SDL_CreateTexture failed");
            }
            ref_mut.curw = w;
            ref_mut.curh = h;
        }
    }

    fn mousegrab(&mut self) {
        unsafe {
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.ctrl = 0;
            ref_mut.alt = 0;
            if ref_mut.grabbed {
                SDL_SetRelativeMouseMode(SDL_FALSE);
                ref_mut.grabbed = false;
            } else {
                SDL_SetRelativeMouseMode(SDL_TRUE);
                ref_mut.grabbed = true;
            }
        }
    }
    fn set_title(&mut self, title: &String) {
        unsafe {
            let ref_ = self.0.borrow();
            let s = format!("{} - {}", ref_.title, title);
            SDL_SetWindowTitle(ref_.window, s.as_ptr() as *const i8);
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

    fn curw(&self) -> i32 {
        self.0.borrow().curw
    }

    fn curh(&self) -> i32 {
        self.0.borrow().curh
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

    fn translateScancode(keyval: SDL_Keycode) -> u8 {
        for i in 0usize..95 {
            if keyval == sdlconsole_translateMatrix[i][0] as SDL_Keycode {
                return sdlconsole_translateMatrix[i][1] as u8;
            }
        }
        0x00
    }
}
