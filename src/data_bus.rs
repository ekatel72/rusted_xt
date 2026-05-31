use crate::chipset::i8237::I8237A;
use crate::chipset::i8255::I8255;
use crate::chipset::pic8259::Pic8259A;
use crate::chipset::pit8253::Pit8253;
use crate::chipset::uart::Uart;
use crate::cpu::PortsCalleeId;
use crate::memory_map::MemoryMap;
use crate::modules::audio::blaster::Blaster;
use crate::modules::audio::nukedopl::Opl3;
use crate::modules::audio::pcspeaker::{
    PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2, PcSpeaker,
};
use crate::modules::disk::biosdisk::{BiosDisk, BootDrive, DISK_t, DiskAccessError};
use crate::modules::input::mouse::Mouse;
use crate::modules::video::vga::Vga;
use crate::ports::Ports;
use crate::rtc::rtc_read;
use crate::timing::Timing;

pub struct DataBus<'a> {
    vga: &'a mut Vga,
    memmap: &'a mut MemoryMap,
    ports: &'a mut Ports,
    bios_disk: &'a mut BiosDisk,
    i8237: &'a mut I8237A,
    i8255: &'a mut I8255,
    pic8259: &'a mut Pic8259A,
    pit8253: &'a mut Pit8253,
    uart: &'a mut [Uart; 2usize],
    pcspeaker: &'a mut PcSpeaker,
    blaster: &'a mut Blaster,
    opl3: &'a mut Opl3,
    mouse: &'a mut Mouse,
    timing: &'a mut Timing,
    scancode: u8,
}

impl DataBus<'_> {
    pub fn new<'a>(
        vga: &'a mut Vga,
        memmap: &'a mut MemoryMap,
        ports: &'a mut Ports,
        bios_disk: &'a mut BiosDisk,
        i8237: &'a mut I8237A,
        i8255: &'a mut I8255,
        pic8259: &'a mut Pic8259A,
        pit8253: &'a mut Pit8253,
        uart: &'a mut [Uart; 2usize],
        pcspeaker: &'a mut PcSpeaker,
        blaster: &'a mut Blaster,
        opl3: &'a mut Opl3,
        mouse: &'a mut Mouse,
        timing: &'a mut Timing,
        scancode: u8,
    ) -> DataBus<'a> {
        DataBus {
            vga,
            memmap,
            ports,
            bios_disk,
            i8237,
            i8255,
            pic8259,
            pit8253,
            uart,
            pcspeaker,
            blaster,
            opl3,
            mouse,
            timing,
            scancode,
        }
    }

    pub fn read8(&mut self, addr32: u32) -> u8 {
        if let Ok((value, is_vram)) = self.memmap.read(addr32) {
            if is_vram {
                return self.vga.readmemory(addr32);
            }
            return value;
        }
        0xFF
    }

    pub fn read16(&mut self, addr32: u32) -> u16 {
        let v1 = self.read8(addr32) as u16;
        let v2 = (self.read8(addr32 + 1) as u16) << 8;
        v1 | v2
    }

    pub fn write8(&mut self, addr32: u32, value: u8) {
        if let Ok(is_vram) = self.memmap.write(addr32, value) {
            if is_vram {
                self.vga.writememory(addr32 as u32, value);
            }
        }
    }

    pub fn write16(&mut self, addr32: u32, value: u16) {
        self.write8(addr32, value as u8);
        self.write8(addr32 + 1, (value >> 8) as u8);
    }

    pub fn read_seg8(&mut self, x: u16, y: u16) -> u8 {
        self.read8(Self::segbase(x) + y as u32)
    }

    pub fn read_seg16(&mut self, x: u16, y: u16) -> u16 {
        self.read16(Self::segbase(x) + y as u32)
    }

    pub fn write_seg8(&mut self, x: u16, y: u16, z: u8) {
        self.write8(Self::segbase(x) + y as u32, z);
    }

    pub fn write_seg16(&mut self, x: u16, y: u16, z: u16) {
        self.write16(Self::segbase(x) + y as u32, z);
    }

    pub fn bios_disk_lastah(&self) -> u8 {
        self.bios_disk.lastah()
    }

    pub fn bios_disk_lastcf(&self) -> u8 {
        self.bios_disk.lastcf()
    }

    pub fn set_bios_disk_lastah(&mut self, value: u8) {
        self.bios_disk.set_lastah(value);
    }

    pub fn set_bios_disk_lastcf(&mut self, value: u8) {
        self.bios_disk.set_lastcf(value);
    }

    pub fn bios_disk_boot_drive(&self) -> BootDrive {
        self.bios_disk.boot_drive()
    }

    pub fn bios_disk_inserted(&self, curdisk: usize) -> bool {
        self.bios_disk.inserted(curdisk)
    }

    pub fn bios_disk_read(
        &mut self,
        drivenum: u8,
        dstseg: u16,
        dstoff: u16,
        cyl: u16,
        sect: u16,
        head: u16,
        sectcount: u16,
    ) -> Result<(Vec<u8>, u32, u32), DiskAccessError> {
        self.bios_disk
            .read(drivenum, dstseg, dstoff, cyl, sect, head, sectcount)
    }

    pub fn bios_disk_write(
        &mut self,
        data: Vec<u8>,
        drivenum: u8,
        cyl: u16,
        sect: u16,
        head: u16,
    ) -> Result<(), DiskAccessError> {
        self.bios_disk.write(data, drivenum, cyl, sect, head)
    }

    pub fn bios_disk_disk_ref(&self, disk_idx: usize) -> &DISK_t {
        self.bios_disk.disk_ref(disk_idx)
    }

    pub fn bios_disk_num_hdds(&mut self) -> u8 {
        self.bios_disk.num_hdds()
    }

    pub fn read_ports8(&mut self, portnum: u16) -> u8 {
        if let Some(id) = self.ports.callee_id_r8(portnum) {
            match id {
                PortsCalleeId::I8237ReadPort => return self.i8237.readport(portnum),
                PortsCalleeId::I8237ReadPage => return self.i8237.readpage(portnum),
                PortsCalleeId::Pit8253Read => return self.pit8253.read(portnum),
                PortsCalleeId::I8255ReadPort => {
                    if let Some(v) = self.i8255.readport(portnum) {
                        return v;
                    }
                    return self.scancode();
                }
                PortsCalleeId::Pic8259Read => return self.pic8259.read(portnum),
                PortsCalleeId::UartReadPort => {
                    let idx: usize = if portnum == 0x3F8 { 0 } else { 1 };
                    let (val, irq) = self.uart[idx].readport(portnum);
                    if let Some(irq) = irq {
                        self.pic8259.doirq(irq);
                    }
                    return val;
                }
                PortsCalleeId::BlasterRead => {
                    return self.blaster.read(portnum);
                }
                PortsCalleeId::Opl3Read => return self.opl3.read(portnum),
                PortsCalleeId::RtcRead => return rtc_read(portnum),
                PortsCalleeId::VgaReadPort => {
                    return self.vga.readport(portnum);
                }
                _ => {}
            };
        }
        0xFF
    }

    pub fn read_ports16(&mut self, portnum: u16) -> u16 {
        let portnum = portnum & 0x0FFF;
        let lo = self.read_ports8(portnum) as u16;
        lo | ((self.read_ports8(portnum + 1) as u16) << 8)
    }

    pub fn write_ports8(&mut self, portnum: u16, value: u8) {
        if let Some(id) = self.ports.callee_id_w8(portnum) {
            match id {
                PortsCalleeId::I8237WritePort => {
                    self.i8237.writeport(portnum, value);
                    return;
                }
                PortsCalleeId::I8237WritePage => {
                    self.i8237.writepage(portnum, value);
                    return;
                }
                PortsCalleeId::Pit8253Write => {
                    self.pit8253.write(portnum, value);
                    return;
                }
                PortsCalleeId::I8255WritePort => {
                    match portnum & 7 {
                        0 => {
                            self.set_scancode(0xAA);
                        }
                        1 => {
                            let portB = self.i8255.portB();
                            if value & 0x01 != 0 {
                                self.pcspeaker.selectGate(PC_SPEAKER_USE_TIMER2);
                            } else {
                                self.pcspeaker.selectGate(PC_SPEAKER_USE_DIRECT);
                            }
                            self.pcspeaker
                                .setGateState(PC_SPEAKER_GATE_DIRECT, (value >> 1) & 1 as u8);
                            if (value & 0x40 != 0) && (portB & 0x40) == 0 {
                                self.set_scancode(0xAA);
                            }
                            self.i8255.set_portB((value & 0xEF) | (portB & 0x10));
                        }
                        _ => {}
                    }
                    return;
                }
                PortsCalleeId::Pic8259Write => {
                    self.pic8259.write(portnum, value);
                    return;
                }
                PortsCalleeId::UartWritePort => {
                    let idx: usize = if portnum == 0x3F8 { 0 } else { 1 };
                    let (i8259_irq, uart_mcr) = self.uart[idx].writeport(portnum, value);
                    if let Some(irq) = i8259_irq {
                        self.pic8259.doirq(irq);
                    }
                    if let Some(value) = uart_mcr {
                        self.mouse.toggle_reset(value);
                    }
                    return;
                }
                PortsCalleeId::BlasterWrite => {
                    let res = self.blaster.write(portnum, value);
                    if res.needs_interval_update {
                        let samplerate = self.blaster.samplerate();
                        self.timing
                            .updateIntervalFreq(res.interval_timer_id, samplerate);
                    }
                    if res.do_irq {
                        let irq = self.blaster.irq();
                        self.pic8259.doirq(irq);
                    }
                    if res.needs_memory_fill {
                        let dmachan = self.blaster.dmachan();
                        let addr = self.i8237.next_address_w(dmachan);
                        self.write8(addr, res.write_value);
                    }
                    if let Some(t_req) = res.timer_request {
                        if t_req.enabled {
                            self.timing.timerEnable(t_req.id);
                        } else {
                            self.timing.timerDisable(t_req.id);
                        }
                    }
                    return;
                }
                PortsCalleeId::Opl3Write => {
                    self.opl3.write(portnum, value);
                    return;
                }
                PortsCalleeId::VgaWritePort => {
                    let timing_freq = self.timing.freq() as f64;
                    if let Some(req) = self.vga.writeport(timing_freq, portnum, value) {
                        self.timing.updateInterval(
                            req.interval_update_vals[0].0,
                            req.interval_update_vals[0].1,
                        );
                        self.timing.updateInterval(
                            req.interval_update_vals[1].0,
                            req.interval_update_vals[1].1,
                        );
                        assert!(req.timer_requests[0].enabled == true);
                        self.timing.timerEnable(req.timer_requests[0].id);
                        assert!(req.timer_requests[1].enabled == false);
                        self.timing.timerDisable(req.timer_requests[1].id);
                        if let Some((tnum, freq)) = req.intervalfreq_update_val {
                            self.timing.updateIntervalFreq(tnum, freq);
                        }
                    }
                    return;
                }
                _ => {}
            };
        }
    }

    pub fn write_ports16(&mut self, portnum: u16, value: u16) {
        let portnum = portnum & 0x0FFF;
        self.write_ports8(portnum, value as u8);
        self.write_ports8(portnum + 1, (value >> 8) as u8);
    }

    pub fn scancode(&self) -> u8 {
        self.scancode
    }

    fn segbase(x: u16) -> u32 {
        (x as u32) << 4
    }

    fn set_scancode(&mut self, code: u8) {
        self.scancode = code;
    }
}
