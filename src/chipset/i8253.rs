#![allow(non_snake_case)]

use core::ffi::c_void;
use std::ptr::{null_mut, write_bytes};

use crate::chipset::{i8259::I8259_t, i8259::i8259_doirq};
use crate::modules::audio::pcspeaker::{PCSPEAKER_t, pcspeaker_setGateState};
use crate::ports::ports_cbRegister;
use crate::timing::{TIMING_ENABLED, timing_addTimer};
use crate::types::{PC_SPEAKER_GATE_TIMER2, ReadB, WriteB};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8253CB_t {
    pub i8253: *mut c_void,
    pub i8259: *mut I8259_t,
    pub pcspeaker: *mut PCSPEAKER_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8253_t {
    pub chandata: [u16; 3usize],
    pub accessmode: [u8; 3usize],
    pub bytetoggle: [u8; 3usize],
    pub effectivedata: [u32; 3usize],
    pub chanfreq: [f32; 3usize],
    pub active: [u8; 3usize],
    pub counter: [i32; 3usize],
    pub reload: [i32; 3usize],
    pub mode: [u8; 3usize],
    pub dataflipflop: [u8; 3usize],
    pub bcd: [u8; 3usize],
    pub rlmode: [u8; 3usize],
    pub latch: [u16; 3usize],
    pub out: [u8; 3usize],
    pub cbdata: I8253CB_t,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_write(i8253: *mut c_void, portnum: u32, value: u8) {
    unsafe {
        let i8253 = i8253 as *mut I8253_t;
        let portnum = portnum as usize & 3;

        match portnum {
            0 | 1 | 2 => {
                //load counters
                let mut loaded = false;
                match (*i8253).rlmode[portnum] {
                    1 => {
                        //MSB only
                        (*i8253).reload[portnum] = (value as i32) << 8;
                        (*i8253).active[portnum] = 1;
                        loaded = true;
                    }
                    2 => {
                        //LSB only
                        (*i8253).reload[portnum] = value as i32;
                        (*i8253).active[portnum] = 1;
                        loaded = true;
                    }
                    3 => {
                        //LSB, then MSB
                        if (*i8253).dataflipflop[portnum] == 0 {
                            //LSB
                            (*i8253).reload[portnum] =
                                ((*i8253).reload[portnum] & 0xFF00) | value as i32;
                        } else {
                            //MSB
                            (*i8253).reload[portnum] =
                                ((*i8253).reload[portnum] & 0x00FF) | ((value as i32) << 8);
                            (*i8253).counter[portnum] = (*i8253).reload[portnum];
                            if (*i8253).reload[portnum] == 0 {
                                (*i8253).reload[portnum] = 65536;
                            }
                            (*i8253).active[portnum] = 1;
                            loaded = true;
                        }
                        (*i8253).dataflipflop[portnum] ^= 1;
                    }
                    _ => {}
                }
                if loaded {
                    match (*i8253).mode[portnum] {
                        0 | 1 => {
                            (*i8253).out[portnum] = 0;
                        }
                        2 | 3 => {
                            (*i8253).out[portnum] = 1;
                        }
                        _ => {}
                    }
                }
            }
            3 => {
                //control word
                let sel: usize = value as usize >> 6;
                if sel == 3 {
                    return;
                } //illegal 

                let rl: u8 = (value >> 4) & 3; //read/load mode
                if rl == 0 {
                    //counter latching operation
                    (*i8253).latch[sel] = (*i8253).counter[sel] as u16;
                } else {
                    //set mode
                    (*i8253).rlmode[sel] = rl;
                    (*i8253).mode[sel] = (value >> 1) & 7;
                    if (*i8253).mode[sel] & 0x02 != 0 {
                        (*i8253).mode[sel] &= 3; //MSB is "don't care" if bit 1 is set
                    }
                    (*i8253).bcd[sel] = value & 1;
                }
                (*i8253).dataflipflop[sel] = 0;
            }
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_read(i8253: *mut c_void, portnum: u32) -> u8 {
    unsafe {
        let i8253 = i8253 as *mut I8253_t;
        let portnum = portnum as usize & 3;

        if portnum == 3 {
            return 0xFF; //no read of control word possible
        }

        match (*i8253).rlmode[portnum] {
            1 => {
                //MSB only
                ((*i8253).latch[portnum] >> 8) as u8
            }
            2 => {
                //LSB only
                (*i8253).latch[portnum] as u8
            }
            _ => {
                //LSB, then MSB (case 3, but say default so MSVC stops warning me about control paths not all returning a value)
                (*i8253).dataflipflop[portnum] ^= 1;
                if (*i8253).dataflipflop[portnum] == 0 {
                    //LSB
                    (*i8253).latch[portnum] as u8
                } else {
                    //MSB
                    ((*i8253).latch[portnum] >> 8) as u8
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_timerCallback0(i8259: *mut I8259_t) {
    unsafe {
        i8259_doirq(i8259, 0);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_timerCallback1(_: *mut I8259_t) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_timerCallback2(_: *mut I8259_t) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_tickCallback(i8253cb: *mut I8253CB_t) {
    unsafe {
        let i8253: *mut I8253_t = (*i8253cb).i8253 as *mut I8253_t;
        let i8259: *mut I8259_t = (*i8253cb).i8259;

        for i in 0..3 {
            if (i == 2) && (*i8253).mode[2] != 3 {
                pcspeaker_setGateState((*i8253).cbdata.pcspeaker, PC_SPEAKER_GATE_TIMER2, 0);
            }
            if (*i8253).active[i] != 0 {
                match (*i8253).mode[i] {
                    0 => {
                        //interrupt on terminal count
                        (*i8253).counter[i] -= 25;
                        if (*i8253).counter[i] <= 0 {
                            (*i8253).counter[i] = 0;
                            (*i8253).out[i] = 1;
                            if i == 0 {
                                i8253_timerCallback0(i8259);
                            }
                        }
                    }
                    2 => {
                        //rate generator
                        (*i8253).counter[i] -= 25;
                        if (*i8253).counter[i] <= 0 {
                            (*i8253).out[i] ^= 1;
                            if i == 0 {
                                i8253_timerCallback0(i8259);
                            }
                            (*i8253).counter[i] += (*i8253).reload[i];
                        }
                    }
                    3 => {
                        //square wave generator
                        (*i8253).counter[i] -= 50;
                        if (*i8253).counter[i] <= 0 {
                            (*i8253).out[i] ^= 1;
                            if (*i8253).out[i] == 0 && i == 0 {
                                i8253_timerCallback0(i8259);
                            }
                            if i == 2 {
                                pcspeaker_setGateState(
                                    (*i8253).cbdata.pcspeaker,
                                    PC_SPEAKER_GATE_TIMER2,
                                    if (*i8253).reload[i] < 50 {
                                        0
                                    } else {
                                        (*i8253).out[i]
                                    },
                                );
                            }
                            (*i8253).counter[i] += (*i8253).reload[i];
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_init(
    i8253: *mut I8253_t,
    i8259: *mut I8259_t,
    pcspeaker: *mut PCSPEAKER_t,
) {
    unsafe {
        write_bytes(i8253, 0, 1);

        (*i8253).cbdata.i8253 = i8253 as *mut c_void;
        (*i8253).cbdata.i8259 = i8259;
        (*i8253).cbdata.pcspeaker = pcspeaker;

        let pit_ptr = (&mut (*i8253).cbdata as *mut I8253CB_t) as *mut c_void;
        timing_addTimer(
            i8253_tickCallback as *mut c_void,
            pit_ptr,
            48000.0,
            TIMING_ENABLED,
        ); //79545.47

        ports_cbRegister(
            0x40,
            4,
            i8253_read as *mut ReadB,
            null_mut(),
            i8253_write as *mut WriteB,
            null_mut(),
            i8253 as *mut c_void,
        );
    }
}
