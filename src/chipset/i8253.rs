#![allow(non_snake_case)]

use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use crate::chipset::i8259::I8259;
use crate::cpu::types::CPU_t;
use crate::machine::Machine;
use crate::modules::audio::pcspeaker::{PC_SPEAKER_GATE_TIMER2, PCSPEAKER};
use crate::timing::{TimerCallBack, TimerRequest, Timing};
use crate::types::{ReadB, WriteB};

const NUM_PORTS: usize = 4;

#[derive(Clone)]
pub struct I8253_t {
    active: [u8; 3usize],
    counter: [i32; 3usize],
    reload: [i32; 3usize],
    mode: [u8; 3usize],
    dataflipflop: [u8; 3usize],
    bcd: [u8; 3usize],
    rlmode: [u8; 3usize],
    latch: [u16; 3usize],
    out: [u8; 3usize],
    pub i8259: OnceCell<I8259>,
    pub pcspeaker: OnceCell<PCSPEAKER>,
}

#[derive(Clone)]
pub struct I8253(Rc<RefCell<I8253_t>>);
impl I8253 {
    pub fn new() -> I8253 {
        I8253(Rc::new(RefCell::new(I8253_t {
            active: [0; 3usize],
            counter: [0; 3usize],
            reload: [0; 3usize],
            mode: [0; 3usize],
            dataflipflop: [0; 3usize],
            bcd: [0; 3usize],
            rlmode: [0; 3usize],
            latch: [0; 3usize],
            out: [0; 3usize],
            i8259: OnceCell::new(),
            pcspeaker: OnceCell::new(),
        })))
    }

    pub fn init(
        &mut self,
        cpu: *mut CPU_t,
        mut timing: Timing,
        i8259: I8259,
        pcspeaker: PCSPEAKER,
    ) {
        unsafe {
            let cloned = self.clone();
            let ref_mut = cloned.0.borrow_mut();
            let _ = ref_mut.i8259.set(i8259);
            let _ = ref_mut.pcspeaker.set(pcspeaker);

            timing.addTimer(self.tickCallback(), 48000.0, true); //79545.47

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.read()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.write()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(0x40, read_bs, read_ws, write_bs, write_ws);
        }
    }

    fn write(&mut self) -> WriteB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |portnum, value| {
            let mut ref_mut = cloned.0.borrow_mut();
            let portnum = portnum as usize & 3;

            match portnum {
                0 | 1 | 2 => {
                    //load counters
                    let mut loaded = false;
                    match ref_mut.rlmode[portnum] {
                        1 => {
                            //MSB only
                            ref_mut.reload[portnum] = (value as i32) << 8;
                            ref_mut.active[portnum] = 1;
                            loaded = true;
                        }
                        2 => {
                            //LSB only
                            ref_mut.reload[portnum] = value as i32;
                            ref_mut.active[portnum] = 1;
                            loaded = true;
                        }
                        3 => {
                            //LSB, then MSB
                            if ref_mut.dataflipflop[portnum] == 0 {
                                //LSB
                                ref_mut.reload[portnum] =
                                    (ref_mut.reload[portnum] & 0xFF00) | value as i32;
                            } else {
                                //MSB
                                ref_mut.reload[portnum] =
                                    (ref_mut.reload[portnum] & 0x00FF) | ((value as i32) << 8);
                                ref_mut.counter[portnum] = ref_mut.reload[portnum];
                                if ref_mut.reload[portnum] == 0 {
                                    ref_mut.reload[portnum] = 65536;
                                }
                                ref_mut.active[portnum] = 1;
                                loaded = true;
                            }
                            ref_mut.dataflipflop[portnum] ^= 1;
                        }
                        _ => {}
                    }
                    if loaded {
                        match ref_mut.mode[portnum] {
                            0 | 1 => {
                                ref_mut.out[portnum] = 0;
                            }
                            2 | 3 => {
                                ref_mut.out[portnum] = 1;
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

                    let rl: u8 = (value >> 4) & 3 as u8; //read/load mode
                    if rl == 0 {
                        //counter latching operation
                        ref_mut.latch[sel] = ref_mut.counter[sel] as u16;
                    } else {
                        //set mode
                        ref_mut.rlmode[sel] = rl;
                        ref_mut.mode[sel] = (value >> 1) & 7 as u8;
                        if ref_mut.mode[sel] & 0x02 != 0 {
                            ref_mut.mode[sel] &= 3; //MSB is "don't care" if bit 1 is set
                        }
                        ref_mut.bcd[sel] = value & 1;
                    }
                    ref_mut.dataflipflop[sel] = 0;
                }
                _ => {}
            }
        }))
    }

    fn read(&mut self) -> ReadB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |portnum| {
            let mut ref_mut = cloned.0.borrow_mut();
            let portnum = portnum as usize & 3;

            if portnum == 3 {
                return 0xFF; //no read of control word possible
            }

            match ref_mut.rlmode[portnum] {
                1 => {
                    //MSB only
                    (ref_mut.latch[portnum] >> 8) as u8
                }
                2 => {
                    //LSB only
                    ref_mut.latch[portnum] as u8
                }
                _ => {
                    //LSB, then MSB (case 3, but say default so MSVC stops warning me about control paths not all returning a value)
                    ref_mut.dataflipflop[portnum] ^= 1;
                    if ref_mut.dataflipflop[portnum] == 0 {
                        //LSB
                        ref_mut.latch[portnum] as u8
                    } else {
                        //MSB
                        (ref_mut.latch[portnum] >> 8) as u8
                    }
                }
            }
        }))
    }

    fn tickCallback(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Box::new(move |_: &mut Machine| -> Option<TimerRequest> {
            let mut ref_mut = cloned.0.borrow_mut();
            let mut i8259 = ref_mut.i8259.clone();
            let i8259 = i8259.get_mut().unwrap();
            let mut spk = ref_mut.pcspeaker.clone();
            let spk = spk.get_mut().unwrap();

            for i in 0..3 {
                if (i == 2) && ref_mut.mode[2] != 3 {
                    spk.setGateState(PC_SPEAKER_GATE_TIMER2, 0);
                }
                if ref_mut.active[i] != 0 {
                    match ref_mut.mode[i] {
                        0 => {
                            //interrupt on terminal count
                            ref_mut.counter[i] -= 25;
                            if ref_mut.counter[i] <= 0 {
                                ref_mut.counter[i] = 0;
                                ref_mut.out[i] = 1;
                                if i == 0 {
                                    i8259.doirq(0);
                                }
                            }
                        }
                        2 => {
                            //rate generator
                            ref_mut.counter[i] -= 25;
                            if ref_mut.counter[i] <= 0 {
                                ref_mut.out[i] ^= 1;
                                if i == 0 {
                                    i8259.doirq(0);
                                }
                                ref_mut.counter[i] += ref_mut.reload[i];
                            }
                        }
                        3 => {
                            //square wave generator
                            ref_mut.counter[i] -= 50;
                            if ref_mut.counter[i] <= 0 {
                                ref_mut.out[i] ^= 1;
                                if ref_mut.out[i] == 0 && i == 0 {
                                    i8259.doirq(0);
                                }
                                if i == 2 {
                                    spk.setGateState(
                                        PC_SPEAKER_GATE_TIMER2,
                                        if ref_mut.reload[i] < 50 {
                                            0
                                        } else {
                                            ref_mut.out[i]
                                        },
                                    );
                                }
                                ref_mut.counter[i] += ref_mut.reload[i];
                            }
                        }
                        _ => {}
                    }
                }
            }
            None
        })
    }
}
