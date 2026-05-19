#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine::{MACHINE_t, Machine};
use crate::types::{ReadB, Timer, TimerCalleeId, TimerRequest, WriteB};

use core::ffi::c_void;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ptr;
use std::rc::Rc;

const cmd_E2_table: [i16; 9] = [0x01, -0x02, -0x04, 0x08, -0x10, 0x20, 0x40, -0x80, -106];
const NUM_PORTS: usize = 16;

pub struct BlasterResponse {
    pub i8259_irq: Option<u8>,
    pub i8237_write_chan: Option<u8>,
    pub i8237_write_val: u8,
    pub timer_request: Option<TimerRequest>,
}

struct BLASTER_t {
    dspenable: u8,
    sample: i16,
    readbuf: [u8; 16usize],
    readlen: u8,
    timeconst: u8,
    samplerate: f64,
    timer: u32,
    dmalen: u32,
    dmachan: u8,
    irq: u8,
    lastcmd: u8,
    writehilo: u8,
    dmacount: u32,
    autoinit: u8,
    testreg: u8,
    silencedsp: u8,
    dorecord: u8,
    activedma: u8,
}

#[derive(Clone)]
pub struct Blaster(Rc<RefCell<BLASTER_t>>);
impl Blaster {
    pub fn new() -> Blaster {
        Blaster(Rc::new(RefCell::new(BLASTER_t {
            dspenable: 0,
            sample: 0,
            readbuf: [0; 16usize],
            readlen: 0,
            timeconst: 0,
            samplerate: 0.0,
            timer: 0,
            dmalen: 0,
            dmachan: 0,
            irq: 0,
            lastcmd: 0,
            writehilo: 0,
            dmacount: 0,
            autoinit: 0,
            testreg: 0,
            silencedsp: 0,
            dorecord: 0,
            activedma: 0,
        })))
    }

    pub fn init(&mut self, machine: &mut Machine, base: u16, dma: u8, irq: u8) {
        unsafe {
            self.0.borrow_mut().dmachan = dma;
            self.0.borrow_mut().irq = irq;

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
            let cpu = machine.0.lock().unwrap().cpu_ptr();
            (*cpu).register_ports_cbs(base as u32, read_bs, read_ws, write_bs, write_ws);
            let mut timing = machine.timing_clone();
            let timer = Timer {
                interval: 22050,
                previous: 0,
                callee_id: TimerCalleeId::Blaster,
                enabled: false,
            };
            let timer_id = timing.addTimer(timer);
            self.0.borrow_mut().timer = timer_id;
        }
    }

    pub fn tick(&mut self, machine: &mut MACHINE_t) -> BlasterResponse {
        //for DMA mode
        let mut response = BlasterResponse {
            i8237_write_chan: None,
            i8237_write_val: 0,
            i8259_irq: None,
            timer_request: None,
        };
        let mut ref_mut = self.0.borrow_mut();
        let silencedsp = ref_mut.silencedsp;
        let dorecord = ref_mut.dorecord;
        let dmachan = ref_mut.dmachan;
        if silencedsp == 0 {
            if dorecord == 0 {
                let i8237 = machine.i8237.clone();
                ref_mut.sample = i8237.read(machine, dmachan) as i16;
                ref_mut.sample -= 128;
                ref_mut.sample *= 256;
            } else {
                response.i8237_write_chan = Some(dmachan);
                response.i8237_write_val = 128;
            }
        } else {
            ref_mut.sample = 0;
        }

        ref_mut.dmacount += 1;
        let dmacount = ref_mut.dmacount;
        let dmalen = ref_mut.dmalen;
        if dmacount == dmalen {
            ref_mut.dmacount = 0;
            let irq = ref_mut.irq;
            response.i8259_irq = Some(irq);
            let autoinit = ref_mut.autoinit;
            if autoinit == 0 {
                ref_mut.activedma = 0;
                let timer_id = ref_mut.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: false,
                    id: timer_id,
                });
            }
        }
        let dspenable = ref_mut.dspenable;
        if dspenable == 0 {
            ref_mut.sample = 0;
        }
        response
    }

    fn put_readbuf(&mut self, value: u8) {
        let mut ref_mut = self.0.borrow_mut();
        if ref_mut.readlen >= 16 {
            return;
        }

        let idx = ref_mut.readlen as usize;
        ref_mut.readlen += 1;
        ref_mut.readbuf[idx] = value;
    }

    fn reset(&mut self) {
        {
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.dspenable = 0;
            ref_mut.sample = 0;
            ref_mut.readlen = 0;
        }
        self.put_readbuf(0xAA);
    }

    fn write_cmd(&mut self, machine: &mut MACHINE_t, value: u8) {
        let lastcmd = self.0.borrow().lastcmd;
        match lastcmd {
            0x10 => {
                //direct DAC, 8-bit
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.sample = value as i16;
                ref_mut.sample -= 128;
                ref_mut.sample *= 256;
                ref_mut.lastcmd = 0;
                return;
            }
            0x14 | 0x24 => {
                //DMA DAC, 8-bit
                let mut ref_mut = self.0.borrow_mut();
                if ref_mut.writehilo == 0 {
                    ref_mut.dmalen = value as u32;
                    ref_mut.writehilo = 1;
                } else {
                    ref_mut.dmalen |= (value as u32) << 8;
                    ref_mut.dmalen += 1;
                    ref_mut.lastcmd = 0;
                    ref_mut.dmacount = 0;
                    ref_mut.silencedsp = 0;
                    ref_mut.autoinit = 0;
                    ref_mut.dorecord = 1;
                    ref_mut.activedma = 1;
                    let timer_id = ref_mut.timer;
                    machine.timing.timerEnable(timer_id);
                }
                return;
            }
            0x40 => {
                //set time constant
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.timeconst = value;
                ref_mut.samplerate = 1000000.0 / (256.0 - value as f64);

                let timer_id = ref_mut.timer;
                let samplerate = ref_mut.samplerate;
                machine.timing.updateIntervalFreq(timer_id, samplerate);
                ref_mut.lastcmd = 0;
                return;
            }
            0x48 => {
                //set DMA block size
                let mut ref_mut = self.0.borrow_mut();
                if ref_mut.writehilo == 0 {
                    ref_mut.dmalen = value as u32;
                    ref_mut.writehilo = 1;
                } else {
                    ref_mut.dmalen |= (value as u32) << 8;
                    ref_mut.dmalen += 1;
                    ref_mut.lastcmd = 0;
                }
                return;
            }
            0x80 => {
                //silence DAC
                let mut ref_mut = self.0.borrow_mut();
                if ref_mut.writehilo == 0 {
                    ref_mut.dmalen = value as u32;
                    ref_mut.writehilo = 1;
                } else {
                    ref_mut.dmalen |= (value as u32) << 8;
                    ref_mut.dmalen += 1;
                    ref_mut.lastcmd = 0;
                    ref_mut.dmacount = 0;
                    ref_mut.silencedsp = 1;
                    ref_mut.autoinit = 0;
                    let timer_id = ref_mut.timer;
                    machine.timing.timerEnable(timer_id);
                }
                return;
            }
            0xE0 => {
                //DSP identification (returns bitwise NOT of data byte)
                self.put_readbuf(!value);
                self.0.borrow_mut().lastcmd = 0;
                return;
            }
            0xE2 => {
                //DMA identification write
                let mut val: i16 = 0xAA;
                for i in 0..8 {
                    if (value >> i) & 0x01 != 0 {
                        val += cmd_E2_table[i];
                    }
                }
                val += cmd_E2_table[8];
                let mut ref_mut = self.0.borrow_mut();
                let dmachan = ref_mut.dmachan;
                let mut i8237 = machine.i8237.clone();
                i8237.write(machine, dmachan, val as u8);
                ref_mut.lastcmd = 0;
                return;
            }
            0xE4 => {
                //write test register
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.testreg = value;
                ref_mut.lastcmd = 0;
                return;
            }
            _ => {}
        }

        match value {
            0x10 => {}                                        //direct DAC, 8-bit
            0x14 | 0x24 => self.0.borrow_mut().writehilo = 0, //DMA DAC, 8-bit
            0x1C | 0x2C => {
                //auto-initialize DMA DAC, 8-bit
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.dmacount = 0;
                ref_mut.silencedsp = 0;
                ref_mut.autoinit = 1;
                ref_mut.dorecord = if value == 0x2C { 1 } else { 0 };
                ref_mut.activedma = 1;
                let timer_id = ref_mut.timer;
                machine.timing.timerEnable(timer_id);
            }
            0x20 => self.put_readbuf(128), //direct DAC, 8-bit record
            0x40 => {}                     //set time constant
            0x48 => {
                //set DMA block size
                self.0.borrow_mut().writehilo = 0;
            }
            0x80 => self.0.borrow_mut().writehilo = 0, //silence DAC
            0xD0 => {
                //halt DMA operation, 8-bit
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.activedma = 0;
                let timer_id = ref_mut.timer;
                machine.timing.timerDisable(timer_id);
            }
            0xD1 => {
                //speaker on
                self.0.borrow_mut().dspenable = 1;
            }
            0xD3 => self.0.borrow_mut().dspenable = 0, //speaker off
            0xD4 => {
                //continue DMA operation, 8-bit
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.activedma = 1;
                let timer_id = ref_mut.timer;
                machine.timing.timerEnable(timer_id);
            }
            0xDA => {
                //exit auto-initialize DMA operation, 8-bit
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.activedma = 0;
                ref_mut.autoinit = 0;
            }
            0xE0 => {} //DSP identification (returns bitwise NOT of data byte)
            0xE1 => {
                //DSP version (SB 2.0 is DSP 2.01)
                self.put_readbuf(2);
                self.put_readbuf(1);
            }
            0xE2 => {} //DMA identification write
            0xE4 => {} //write test register
            0xE8 => {
                let testreg = self.0.borrow().testreg;
                self.put_readbuf(testreg);
            } //read test register
            0xF2 => {
                let irq = self.0.borrow().irq;
                machine.i8259.doirq(irq)
            } //trigger 8-bit IRQ
            0xF8 => self.put_readbuf(0), //Undocumented
            _ => {}
        }
        self.0.borrow_mut().lastcmd = value;
    }

    fn get_readbuf(&mut self) -> u8 {
        unsafe {
            let mut ref_mut = self.0.borrow_mut();
            let ret = ref_mut.readbuf[0];
            if ref_mut.readlen > 0 {
                ref_mut.readlen -= 1;
            }
            let dst = ref_mut.readbuf.as_mut_ptr() as *mut c_void;
            let src = (ref_mut.readbuf.as_ptr() as *const c_void).add(1);
            ptr::copy(src, dst, 15);

            return ret;
        }
    }

    fn write(&mut self) -> WriteB {
        let mut cloned = self.clone();
        Rc::new(RefCell::new(move |machine: &mut MACHINE_t, addr, value| {
            match addr & 0x0F {
                0x06 => {
                    if value == 0 {
                        cloned.reset();
                    }
                }
                0x0C => cloned.write_cmd(machine, value), //DSP write (command/data)
                _ => {}
            }
        }))
    }

    fn read(&mut self) -> ReadB {
        let mut cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr| {
            match addr & 0x0F {
                0x0A => cloned.get_readbuf(),
                0x0C => 0x00,
                0x0E => {
                    if cloned.0.borrow().readlen > 0 {
                        0x80
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            }
        }))
    }

    // pub fn getSample(&self) -> i16 {
    //     self.0.borrow().sample
    // }
}
