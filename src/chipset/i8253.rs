#![allow(non_snake_case)]

use core::ffi::{c_float, c_int, c_uchar, c_uint, c_ushort, c_void};
use core::mem::size_of;
use core::ptr::null_mut;

use crate::chipset::{i8259::I8259_t, i8259::i8259_doirq};
use crate::modules::audio::pcspeaker::{PCSPEAKER_t, pcspeaker_setGateState};
use crate::ports::ports_cbRegister;
use crate::timing::{TIMING_ENABLED, timing_addTimer};
use crate::types::{PC_SPEAKER_GATE_TIMER2, ReadB, WriteB, memset};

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
    pub chandata: [c_ushort; 3usize],
    pub accessmode: [c_uchar; 3usize],
    pub bytetoggle: [c_uchar; 3usize],
    pub effectivedata: [c_uint; 3usize],
    pub chanfreq: [c_float; 3usize],
    pub active: [c_uchar; 3usize],
    pub counter: [c_int; 3usize],
    pub reload: [c_int; 3usize],
    pub mode: [c_uchar; 3usize],
    pub dataflipflop: [c_uchar; 3usize],
    pub bcd: [c_uchar; 3usize],
    pub rlmode: [c_uchar; 3usize],
    pub latch: [c_ushort; 3usize],
    pub out: [c_uchar; 3usize],
    pub cbdata: I8253CB_t,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8253_write(i8253: *mut c_void, portnum: c_uint, value: c_uchar) {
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
                        (*i8253).reload[portnum] = (value as c_int) << 8;
                        (*i8253).active[portnum] = 1;
                        loaded = true;
                    }
                    2 => {
                        //LSB only
                        (*i8253).reload[portnum] = value as c_int;
                        (*i8253).active[portnum] = 1;
                        loaded = true;
                    }
                    3 => {
                        //LSB, then MSB
                        if (*i8253).dataflipflop[portnum] == 0 {
                            //LSB
                            (*i8253).reload[portnum] =
                                ((*i8253).reload[portnum] & 0xFF00) | value as c_int;
                        } else {
                            //MSB
                            (*i8253).reload[portnum] =
                                ((*i8253).reload[portnum] & 0x00FF) | ((value as c_int) << 8);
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

                let rl: c_uchar = (value >> 4) & 3; //read/load mode
                if rl == 0 {
                    //counter latching operation
                    (*i8253).latch[sel] = (*i8253).counter[sel] as c_ushort;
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
pub unsafe extern "C" fn i8253_read(i8253: *mut c_void, portnum: c_uint) -> c_uchar {
    unsafe {
        let i8253 = i8253 as *mut I8253_t;
        let portnum = portnum as usize & 3;

        if portnum == 3 {
            return 0xFF; //no read of control word possible
        }

        match (*i8253).rlmode[portnum] {
            1 => {
                //MSB only
                ((*i8253).latch[portnum] >> 8) as c_uchar
            }
            2 => {
                //LSB only
                (*i8253).latch[portnum] as c_uchar
            }
            _ => {
                //LSB, then MSB (case 3, but say default so MSVC stops warning me about control paths not all returning a value)
                (*i8253).dataflipflop[portnum] ^= 1;
                if (*i8253).dataflipflop[portnum] == 0 {
                    //LSB
                    (*i8253).latch[portnum] as c_uchar
                } else {
                    //MSB
                    ((*i8253).latch[portnum] >> 8) as c_uchar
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
        memset(i8253 as *mut c_void, 0, size_of::<I8253_t>());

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
