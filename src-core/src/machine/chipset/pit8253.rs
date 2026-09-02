use crate::machine::{PortsCalleeId, PortsPair, Timing};
use crate::types::{Timer, TimerCalleeId};

const NUM_PORTS: usize = 4;

pub struct Pit8253Response {
    pub i8259_irq: Option<u8>,
    pub speaker_reload: Option<i32>,
    pub speaker_mode: Option<u8>,
    pub speaker_output: bool,
    pub speaker_counter_reached_zero: bool,
}
#[derive(Debug, Default)]
pub struct Pit8253 {
    active: [u8; 3usize],
    counter: [i32; 3usize],
    reload: [i32; 3usize],
    mode: [u8; 3usize],
    dataflipflop: [u8; 3usize],
    bcd: [u8; 3usize],
    rlmode: [u8; 3usize],
    latch: [u16; 3usize],
    out: [u8; 3usize],
    last_out: [u8; 3usize],
    pending_reload: Option<i32>,
    pending_mode: Option<u8>,
}

impl Pit8253 {
    pub fn new() -> Pit8253 {
        Pit8253::default()
    }

    pub fn port_ranges() -> (PortsPair, PortsPair) {
        let start: u16 = 0x40;
        let range = start..(start + NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::Pit8253Read);
        let write8_pair: PortsPair = (range, PortsCalleeId::Pit8253Write);
        (read8_pair, write8_pair)
    }

    pub fn init(&mut self, timing: &mut Timing) {
        let timer = Timer {
            interval: 48000,
            previous: 0,
            callee_id: TimerCalleeId::I8253,
            enabled: true,
            hz: 0,
        };
        timing.add_timer(timer);
    }

    pub fn tick(&mut self) -> Pit8253Response {
        let mut response = Pit8253Response {
            i8259_irq: None,
            speaker_reload: self.pending_reload.take(),
            speaker_mode: self.pending_mode.take(),
            speaker_output: self.out[2] != 0,
            speaker_counter_reached_zero: false,
        };

        for i in 0..3 {
            if self.active[i] != 0 {
                match self.mode[i] {
                    0 => {
                        //interrupt on terminal count
                        self.counter[i] = self.counter[i].wrapping_sub(25);
                        if self.counter[i] <= 0 {
                            self.counter[i] = 0;
                            self.out[i] = 1;
                            self.last_out[i] = 1;
                            if i == 0 {
                                response.i8259_irq = Some(0);
                            }
                            if i == 2 {
                                response.speaker_counter_reached_zero = true;
                            }
                        }
                    }
                    2 => {
                        //rate generator
                        self.counter[i] = self.counter[i].wrapping_sub(25);
                        if self.counter[i] <= 0 {
                            self.last_out[i] = self.out[i];
                            self.out[i] ^= 1;
                            if i == 0 {
                                response.i8259_irq = Some(0);
                            }
                            if i == 2 {
                                response.speaker_counter_reached_zero = true;
                            }
                            self.counter[i] += self.reload[i];
                        }
                    }
                    3 => {
                        //square wave generator
                        self.counter[i] = self.counter[i].wrapping_sub(25);
                        if self.counter[i] <= 0 {
                            let reload = self.reload[i].max(1);
                            let mut toggle_count = 0;
                            while self.counter[i] <= 0 {
                                self.counter[i] += reload;
                                toggle_count += 1;
                            }
                            if toggle_count % 2 != 0 {
                                self.last_out[i] = self.out[i];
                                self.out[i] ^= 1;
                            }
                            if i == 0 && self.out[i] != self.last_out[i] {
                                response.i8259_irq = Some(0);
                            }
                            if i == 2 {
                                response.speaker_counter_reached_zero = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        response.speaker_output = self.out[2] != 0;
        response
    }

    pub fn write(&mut self, portnum: u16, value: u8) {
        let portnum = portnum as usize & 3;
        match portnum {
            0 | 1 | 2 => {
                //load counters
                let mut loaded = false;
                match self.rlmode[portnum] {
                    1 => {
                        //MSB only
                        self.reload[portnum] = (value as i32) << 8;
                        if self.reload[portnum] == 0 {
                            self.reload[portnum] = 65536;
                        }
                        self.counter[portnum] = self.reload[portnum];
                        self.active[portnum] = 1;
                        loaded = true;
                    }
                    2 => {
                        //LSB only
                        self.reload[portnum] = value as i32;
                        if self.reload[portnum] == 0 {
                            self.reload[portnum] = 65536;
                        }
                        self.counter[portnum] = self.reload[portnum];
                        self.active[portnum] = 1;
                        loaded = true;
                    }
                    3 => {
                        //LSB, then MSB
                        if self.dataflipflop[portnum] == 0 {
                            //LSB
                            self.reload[portnum] = (self.reload[portnum] & 0xFF00) | value as i32;
                        } else {
                            //MSB
                            self.reload[portnum] =
                                (self.reload[portnum] & 0x00FF) | ((value as i32) << 8);
                            self.counter[portnum] = self.reload[portnum];
                            if self.reload[portnum] == 0 {
                                self.reload[portnum] = 65536;
                                self.counter[portnum] = 65536;
                            }
                            self.active[portnum] = 1;
                            loaded = true;
                        }
                        self.dataflipflop[portnum] ^= 1;
                    }
                    _ => {}
                }
                if loaded {
                    if portnum == 2 {
                        self.pending_reload = Some(self.reload[portnum]);
                        self.pending_mode = Some(self.mode[portnum]);
                    }
                    match self.mode[portnum] {
                        0 | 1 => {
                            self.out[portnum] = 0;
                        }
                        2 | 3 => {
                            self.out[portnum] = 1;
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
                    self.latch[sel] = self.counter[sel] as u16;
                } else {
                    //set mode
                    self.rlmode[sel] = rl;
                    self.mode[sel] = (value >> 1) & 7 as u8;
                    if self.mode[sel] & 0x02 != 0 {
                        self.mode[sel] &= 3; //MSB is "don't care" if bit 1 is set
                    }
                    self.bcd[sel] = value & 1;
                    if sel == 2 {
                        self.pending_mode = Some(self.mode[sel]);
                    }
                }
                self.dataflipflop[sel] = 0;
            }
            _ => {}
        }
    }

    pub fn read(&mut self, portnum: u16) -> u8 {
        let portnum = portnum as usize & 3;

        if portnum == 3 {
            return 0xFF; //no read of control word possible
        }

        match self.rlmode[portnum] {
            1 => {
                //MSB only
                (self.latch[portnum] >> 8) as u8
            }
            2 => {
                //LSB only
                self.latch[portnum] as u8
            }
            _ => {
                //LSB, then MSB (case 3, but say default so MSVC stops warning me about control paths not all returning a value)
                if self.dataflipflop[portnum] == 0 {
                    //LSB
                    self.dataflipflop[portnum] = 1;
                    self.latch[portnum] as u8
                } else {
                    //MSB
                    self.dataflipflop[portnum] = 0;
                    (self.latch[portnum] >> 8) as u8
                }
            }
        }
    }
}
