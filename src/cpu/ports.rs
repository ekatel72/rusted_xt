use crate::machine::MACHINE_t;
use crate::modules::audio::pcspeaker::{
    PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2,
};
use crate::rtc::rtc_read;
use std::ops::Range;

// const PORTS_COUNT: usize = 4096;

#[derive(Clone, Copy)]
pub enum PortsCalleeId {
    I8237ReadPort,
    I8237ReadPage,
    I8237WritePort,
    I8237WritePage,
    Pit8253Read,
    Pit8253Write,
    I8255ReadPort,
    I8255WritePort,
    Pic8259Read,
    Pic8259Write,
    UartReadPort,
    UartWritePort,
    BlasterRead,
    BlasterWrite,
    Opl3Read,
    Opl3Write,
    RtcRead,
    VgaReadPort,
    VgaWritePort,
}

pub type PortsPair = (Range<u16>, PortsCalleeId);
pub struct Ports {
    read8_ranges: Vec<PortsPair>,
    write8_ranges: Vec<PortsPair>,
}

impl Ports {
    pub fn new() -> Ports {
        Ports {
            read8_ranges: Vec::new(),
            write8_ranges: Vec::new(),
        }
    }

    pub fn reqister_ranges(&mut self, read8_pair: PortsPair, write8_pair: Option<PortsPair>) {
        self.read8_ranges.push(read8_pair);
        if let Some(pair) = write8_pair {
            self.write8_ranges.push(pair);
        }
    }

    pub fn write8(&mut self, machine: &mut MACHINE_t, portnum: u16, value: u8) {
        if let Some(id) = self.callee_id_w8(portnum) {
            match id {
                PortsCalleeId::I8237WritePort => {
                    machine.i8237.writeport(portnum, value);
                    return;
                }
                PortsCalleeId::I8237WritePage => {
                    machine.i8237.writepage(portnum, value);
                    return;
                }
                PortsCalleeId::Pit8253Write => {
                    machine.pit8253.write(portnum, value);
                    return;
                }
                PortsCalleeId::I8255WritePort => {
                    match portnum & 7 {
                        0 => {
                            machine.set_scancode(0xAA);
                        }
                        1 => {
                            let portB = machine.i8255.portB();
                            if value & 0x01 != 0 {
                                machine.pcspeaker.selectGate(PC_SPEAKER_USE_TIMER2);
                            } else {
                                machine.pcspeaker.selectGate(PC_SPEAKER_USE_DIRECT);
                            }
                            machine
                                .pcspeaker
                                .setGateState(PC_SPEAKER_GATE_DIRECT, (value >> 1) & 1 as u8);
                            if (value & 0x40 != 0) && (portB & 0x40) == 0 {
                                machine.set_scancode(0xAA);
                            }
                            machine.i8255.set_portB((value & 0xEF) | (portB & 0x10));
                        }
                        _ => {}
                    }
                    return;
                }
                PortsCalleeId::Pic8259Write => {
                    machine.pic8259.write(portnum, value);
                    return;
                }
                PortsCalleeId::UartWritePort => {
                    let idx: usize = if portnum == 0x3F8 { 0 } else { 1 };
                    let (i8259_irq, uart_mcr) = machine.uart[idx].writeport(portnum, value);
                    if let Some(irq) = i8259_irq {
                        machine.pic8259.doirq(irq);
                    }
                    if let Some(value) = uart_mcr {
                        machine.mouse.toggle_reset(value);
                    }
                    return;
                }
                PortsCalleeId::BlasterWrite => {
                    let res = machine.blaster.write(portnum, value);
                    if res.needs_interval_update {
                        let samplerate = machine.blaster.samplerate();
                        machine
                            .timing
                            .updateIntervalFreq(res.interval_timer_id, samplerate);
                    }
                    if res.do_irq {
                        let irq = machine.blaster.irq();
                        machine.pic8259.doirq(irq);
                    }
                    if res.needs_memory_fill {
                        let dmachan = machine.blaster.dmachan();
                        let addr = machine.i8237.next_address_w(dmachan);
                        machine.write_memmap(addr, res.write_value);
                    }
                    if let Some(t_req) = res.timer_request {
                        if t_req.enabled {
                            machine.timing.timerEnable(t_req.id);
                        } else {
                            machine.timing.timerDisable(t_req.id);
                        }
                    }
                    return;
                }
                PortsCalleeId::Opl3Write => {
                    machine.OPL3.write(portnum, value);
                    return;
                }
                PortsCalleeId::VgaWritePort => {
                    let timing_freq = machine.timing.freq() as f64;
                    if let Some(req) = machine.vga.writeport(timing_freq, portnum, value) {
                        machine.timing.updateInterval(
                            req.interval_update_vals[0].0,
                            req.interval_update_vals[0].1,
                        );
                        machine.timing.updateInterval(
                            req.interval_update_vals[1].0,
                            req.interval_update_vals[1].1,
                        );
                        assert!(req.timer_requests[0].enabled == true);
                        machine.timing.timerEnable(req.timer_requests[0].id);
                        assert!(req.timer_requests[1].enabled == false);
                        machine.timing.timerDisable(req.timer_requests[1].id);
                        if let Some((tnum, freq)) = req.intervalfreq_update_val {
                            machine.timing.updateIntervalFreq(tnum, freq);
                        }
                    }
                    return;
                }
                _ => {}
            };
        }
    }

    pub fn read8(&mut self, machine: &mut MACHINE_t, portnum: u16) -> u8 {
        if let Some(id) = self.callee_id_r8(portnum) {
            match id {
                PortsCalleeId::I8237ReadPort => return machine.i8237.readport(portnum),
                PortsCalleeId::I8237ReadPage => return machine.i8237.readpage(portnum),
                PortsCalleeId::Pit8253Read => return machine.pit8253.read(portnum),
                PortsCalleeId::I8255ReadPort => {
                    if let Some(v) = machine.i8255.readport(portnum) {
                        return v;
                    }
                    return machine.scancode();
                }
                PortsCalleeId::Pic8259Read => return machine.pic8259.read(portnum),
                PortsCalleeId::UartReadPort => {
                    let idx: usize = if portnum == 0x3F8 { 0 } else { 1 };
                    let (val, irq) = machine.uart[idx].readport(portnum);
                    if let Some(irq) = irq {
                        machine.pic8259.doirq(irq);
                    }
                    return val;
                }
                PortsCalleeId::BlasterRead => {
                    return machine.blaster.read(portnum);
                }
                PortsCalleeId::Opl3Read => return machine.OPL3.read(portnum),
                PortsCalleeId::RtcRead => return rtc_read(portnum),
                PortsCalleeId::VgaReadPort => {
                    return machine.vga.readport(portnum);
                }
                _ => {}
            };
        }
        0xFF
    }

    pub fn write16(&mut self, machine: &mut MACHINE_t, portnum: u16, value: u16) {
        let portnum = portnum & 0x0FFF;
        self.write8(machine, portnum, value as u8);
        self.write8(machine, portnum + 1, (value >> 8) as u8);
    }

    pub fn read16(&mut self, machine: &mut MACHINE_t, portnum: u16) -> u16 {
        let portnum = portnum & 0x0FFF;
        let lo = self.read8(machine, portnum) as u16;
        lo | ((self.read8(machine, portnum + 1) as u16) << 8)
    }

    fn callee_id_r8(&self, portnum: u16) -> Option<PortsCalleeId> {
        for (range, id) in self.read8_ranges.iter() {
            if range.contains(&portnum) {
                return Some(id.clone());
            }
        }
        None
    }

    fn callee_id_w8(&self, portnum: u16) -> Option<PortsCalleeId> {
        for (range, id) in self.write8_ranges.iter() {
            if range.contains(&portnum) {
                return Some(id.clone());
            }
        }
        None
    }
}
