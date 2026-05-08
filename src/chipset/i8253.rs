#![allow(non_snake_case)]

use core::ffi::c_void;
use std::collections::VecDeque;
use std::ptr::{null_mut, write_bytes};

use crate::chipset::i8259::I8259_t;
use crate::modules::audio::pcspeaker::PCSPEAKER_t;
use crate::ports::ports_cbRegister;
use crate::timing::{TIMING_ENABLED, Timing};
use crate::types::{PC_SPEAKER_GATE_TIMER2, ReadB, WriteB};

const NUM_PORTS: usize = 4;

#[derive(Debug, Copy, Clone)]
pub struct I8253CB_t {
    pub i8253: *mut c_void,
    pub i8259: *mut I8259_t,
    pub pcspeaker: *mut PCSPEAKER_t,
}

#[derive(Debug, Copy, Clone)]
pub struct I8253_t {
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

impl I8253_t {
    pub fn new() -> I8253_t {
        I8253_t {
            active: [0; 3usize],
            counter: [0; 3usize],
            reload: [0; 3usize],
            mode: [0; 3usize],
            dataflipflop: [0; 3usize],
            bcd: [0; 3usize],
            rlmode: [0; 3usize],
            latch: [0; 3usize],
            out: [0; 3usize],
            cbdata: I8253CB_t {
                i8253: null_mut(),
                i8259: null_mut(),
                pcspeaker: null_mut(),
            },
        }
    }

    pub fn init(
        timing: *mut Timing,
        i8253: *mut I8253_t,
        i8259: *mut I8259_t,
        pcspeaker: *mut PCSPEAKER_t,
    ) {
        unsafe {
            write_bytes(i8253, 0, 1);

            (*i8253).cbdata.i8253 = i8253 as *mut c_void;
            (*i8253).cbdata.i8259 = i8259;
            (*i8253).cbdata.pcspeaker = pcspeaker;

            let pit_ptr = &mut (*i8253).cbdata as *mut I8253CB_t;
            Timing::addTimer(timing, Self::tickCallback(pit_ptr), 48000.0, TIMING_ENABLED); //79545.47

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(Self::read(i8253)));
                read_ws.push_back(None);
                write_bs.push_back(Some(Self::write(i8253)));
                write_ws.push_back(None);
            }
            ports_cbRegister(0x40, read_bs, read_ws, write_bs, write_ws);
        }
    }

    fn write(i8253: *mut I8253_t) -> WriteB {
        Box::new(move |portnum, value| unsafe {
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
        })
    }

    fn read(i8253: *mut I8253_t) -> ReadB {
        Box::new(move |portnum| unsafe {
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
        })
    }

    fn tickCallback(i8253cb: *mut I8253CB_t) -> Box<dyn FnMut()> {
        Box::new(move || unsafe {
            let i8253: *mut I8253_t = (*i8253cb).i8253 as *mut I8253_t;
            let i8259: *mut I8259_t = (*i8253cb).i8259;

            for i in 0..3 {
                if (i == 2) && (*i8253).mode[2] != 3 {
                    PCSPEAKER_t::setGateState((*i8253).cbdata.pcspeaker, PC_SPEAKER_GATE_TIMER2, 0);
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
                                    Self::timerCallback0(i8259);
                                }
                            }
                        }
                        2 => {
                            //rate generator
                            (*i8253).counter[i] -= 25;
                            if (*i8253).counter[i] <= 0 {
                                (*i8253).out[i] ^= 1;
                                if i == 0 {
                                    Self::timerCallback0(i8259);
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
                                    Self::timerCallback0(i8259);
                                }
                                if i == 2 {
                                    PCSPEAKER_t::setGateState(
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
        })
    }

    fn timerCallback0(i8259: *mut I8259_t) {
        I8259_t::doirq(i8259, 0);
    }
}
