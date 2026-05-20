#![allow(non_snake_case)]

use crate::cpu::ports::{PortsCalleeId, PortsPair};
use crate::cpu::types::CPU_t;
use crate::modules::audio::pcspeaker::PC_SPEAKER_GATE_TIMER2;
use crate::timing::Timing;
use crate::types::{Timer, TimerCalleeId};

const NUM_PORTS: usize = 4;

pub struct I8253Response {
    pub i8259_irq: Option<u8>,
    pub speaker_gate: Option<u8>,
    pub speaker_value: u8,
}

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
}

#[derive(Clone)]
pub struct I8253(I8253_t);
impl I8253 {
    pub fn new() -> I8253 {
        I8253(I8253_t {
            active: [0; 3usize],
            counter: [0; 3usize],
            reload: [0; 3usize],
            mode: [0; 3usize],
            dataflipflop: [0; 3usize],
            bcd: [0; 3usize],
            rlmode: [0; 3usize],
            latch: [0; 3usize],
            out: [0; 3usize],
        })
    }

    pub fn init(&mut self, cpu: *mut CPU_t, mut timing: Timing) {
        unsafe {
            let timer = Timer {
                interval: 48000,
                previous: 0,
                callee_id: TimerCalleeId::I8253,
                enabled: true,
            };
            timing.addTimer(timer); //79545.47

            let start: u16 = 0x40;
            let range = start..(start + NUM_PORTS as u16);
            let read8_pair: PortsPair = (range.clone(), PortsCalleeId::I8253Read);
            let write8_pair: PortsPair = (range, PortsCalleeId::I8253Write);
            (*cpu).reqister_ranges(read8_pair, Some(write8_pair));
        }
    }

    pub fn tick(&mut self) -> I8253Response {
        let mut response = I8253Response {
            speaker_gate: None,
            speaker_value: 0,
            i8259_irq: None,
        };

        for i in 0..3 {
            if (i == 2) && self.0.mode[2] != 3 {
                response.speaker_gate = Some(PC_SPEAKER_GATE_TIMER2);
                response.speaker_value = 0;
            }
            if self.0.active[i] != 0 {
                match self.0.mode[i] {
                    0 => {
                        //interrupt on terminal count
                        self.0.counter[i] -= 25;
                        if self.0.counter[i] <= 0 {
                            self.0.counter[i] = 0;
                            self.0.out[i] = 1;
                            if i == 0 {
                                response.i8259_irq = Some(0);
                            }
                        }
                    }
                    2 => {
                        //rate generator
                        self.0.counter[i] -= 25;
                        if self.0.counter[i] <= 0 {
                            self.0.out[i] ^= 1;
                            if i == 0 {
                                response.i8259_irq = Some(0);
                            }
                            self.0.counter[i] += self.0.reload[i];
                        }
                    }
                    3 => {
                        //square wave generator
                        self.0.counter[i] -= 50;
                        if self.0.counter[i] <= 0 {
                            self.0.out[i] ^= 1;
                            if self.0.out[i] == 0 && i == 0 {
                                response.i8259_irq = Some(0);
                            }
                            if i == 2 {
                                let val = if self.0.reload[i] < 50 {
                                    0
                                } else {
                                    self.0.out[i]
                                };
                                response.speaker_gate = Some(PC_SPEAKER_GATE_TIMER2);
                                response.speaker_value = val;
                            }
                            self.0.counter[i] += self.0.reload[i];
                        }
                    }
                    _ => {}
                }
            }
        }
        response
    }

    pub fn write(&mut self, portnum: u16, value: u8) {
        let portnum = portnum as usize & 3;
        match portnum {
            0 | 1 | 2 => {
                //load counters
                let mut loaded = false;
                match self.0.rlmode[portnum] {
                    1 => {
                        //MSB only
                        self.0.reload[portnum] = (value as i32) << 8;
                        self.0.active[portnum] = 1;
                        loaded = true;
                    }
                    2 => {
                        //LSB only
                        self.0.reload[portnum] = value as i32;
                        self.0.active[portnum] = 1;
                        loaded = true;
                    }
                    3 => {
                        //LSB, then MSB
                        if self.0.dataflipflop[portnum] == 0 {
                            //LSB
                            self.0.reload[portnum] =
                                (self.0.reload[portnum] & 0xFF00) | value as i32;
                        } else {
                            //MSB
                            self.0.reload[portnum] =
                                (self.0.reload[portnum] & 0x00FF) | ((value as i32) << 8);
                            self.0.counter[portnum] = self.0.reload[portnum];
                            if self.0.reload[portnum] == 0 {
                                self.0.reload[portnum] = 65536;
                            }
                            self.0.active[portnum] = 1;
                            loaded = true;
                        }
                        self.0.dataflipflop[portnum] ^= 1;
                    }
                    _ => {}
                }
                if loaded {
                    match self.0.mode[portnum] {
                        0 | 1 => {
                            self.0.out[portnum] = 0;
                        }
                        2 | 3 => {
                            self.0.out[portnum] = 1;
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
                    self.0.latch[sel] = self.0.counter[sel] as u16;
                } else {
                    //set mode
                    self.0.rlmode[sel] = rl;
                    self.0.mode[sel] = (value >> 1) & 7 as u8;
                    if self.0.mode[sel] & 0x02 != 0 {
                        self.0.mode[sel] &= 3; //MSB is "don't care" if bit 1 is set
                    }
                    self.0.bcd[sel] = value & 1;
                }
                self.0.dataflipflop[sel] = 0;
            }
            _ => {}
        }
    }

    pub fn read(&mut self, portnum: u16) -> u8 {
        let portnum = portnum as usize & 3;

        if portnum == 3 {
            return 0xFF; //no read of control word possible
        }

        match self.0.rlmode[portnum] {
            1 => {
                //MSB only
                (self.0.latch[portnum] >> 8) as u8
            }
            2 => {
                //LSB only
                self.0.latch[portnum] as u8
            }
            _ => {
                //LSB, then MSB (case 3, but say default so MSVC stops warning me about control paths not all returning a value)
                self.0.dataflipflop[portnum] ^= 1;
                if self.0.dataflipflop[portnum] == 0 {
                    //LSB
                    self.0.latch[portnum] as u8
                } else {
                    //MSB
                    (self.0.latch[portnum] >> 8) as u8
                }
            }
        }
    }
}
