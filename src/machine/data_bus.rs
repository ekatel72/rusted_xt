use crate::{
    args::UartType,
    machine::{
        MACHINE_HW_BLASTER, MACHINE_HW_OPL, MACHINE_HW_RTC, MACHINE_HW_SKIP_BLASTER,
        MACHINE_HW_SKIP_OPL, MACHINE_HW_SKIP_RTC, MACHINE_HW_SKIP_UART0, MACHINE_HW_SKIP_UART1,
        chipset::pit8253::Pit8253Response,
        machine_definition::{
            MACHINE_HW_UART0_MOUSE, MACHINE_HW_UART0_NONE, MACHINE_HW_UART1_MOUSE,
            MACHINE_HW_UART1_NONE, MACHINE_MEM_RAM, MACHINE_MEM_ROM, MACHINE_ROM_ISNOTROM,
            MACHINE_ROM_REQUIRED, MACHINEMEM_t,
        },
        modules::{audio::blaster::BlasterResponse, input::mouse::MouseResponse},
        rtc_init,
    },
    sdlconsole::ConsoleEvent,
    types::{Timer, TimerCalleeId, TimerRequest},
};
use anyhow::Result;
use std::fs;

use super::{
    chipset::{i8237::I8237A, i8255::I8255, pic8259::Pic8259A, pit8253::Pit8253, uart::Uart},
    memory_map::MemoryMap,
    modules::{
        audio::{
            blaster::Blaster,
            nukedopl::Opl3,
            pcspeaker::{
                PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2, PcSpeaker,
            },
        },
        disk::biosdisk::{BiosDisk, BootDrive, DISK_t, DiskAccessError},
        input::mouse::Mouse,
        video::vga::Vga,
    },
    ports::{Ports, PortsCalleeId},
    rtc_read,
    timing::Timing,
};

pub struct DataBus {
    vga: Vga,
    memmap: MemoryMap,
    ports: Ports,
    bios_disk: BiosDisk,
    i8237: I8237A,
    i8255: I8255,
    pic8259: Pic8259A,
    pit8253: Pit8253,
    uart: [Uart; 2usize],
    pcspeaker: PcSpeaker,
    blaster: Blaster,
    opl3: Opl3,
    mouse: Mouse,
    timing: Timing,
    scancode: u8,
    mixOPL: u8,
    mixBlaster: u8,
    baudrate: u32,
}

impl DataBus {
    pub fn new() -> DataBus {
        DataBus {
            vga: Vga::new(),
            memmap: MemoryMap::new(),
            ports: Ports::new(),
            bios_disk: BiosDisk::new(),
            i8237: I8237A::new(),
            i8255: I8255::new(),
            pic8259: Pic8259A::new(),
            pit8253: Pit8253::new(),
            uart: [Uart::new(), Uart::new()],
            pcspeaker: PcSpeaker::new(),
            blaster: Blaster::new(),
            opl3: Opl3::new(),
            mouse: Mouse::new(),
            timing: Timing::new(),
            scancode: 0,
            mixOPL: 0,
            mixBlaster: 0,
            baudrate: 0,
        }
    }

    pub fn init(&mut self, hwflags: u64) {
        let arr = [
            MACHINEMEM_t {
                memtype: MACHINE_MEM_RAM,
                start: 0x00000,
                size: 0xA0000,
                required: MACHINE_ROM_ISNOTROM,
                filename: "",
            },
            MACHINEMEM_t {
                memtype: MACHINE_MEM_ROM,
                start: 0xD0000,
                size: 0x02000,
                required: MACHINE_ROM_REQUIRED,
                filename: "roms/disk/ide_xt.bin",
            },
            MACHINEMEM_t {
                memtype: MACHINE_MEM_ROM,
                start: 0xFE000,
                size: 0x02000,
                required: MACHINE_ROM_REQUIRED,
                filename: "roms/machine/generic_xt/pcxtbios.bin",
            },
        ];
        //Initialize machine memory map
        for mem in arr.iter() {
            let mut temp: Vec<u8> = vec![0; mem.size as usize];
            if mem.memtype == MACHINE_MEM_RAM {
                self.memmap.register_memory(temp, mem.start, false);
            } else if mem.memtype == MACHINE_MEM_ROM {
                if let Ok(buf) = fs::read(mem.filename) {
                    if buf.len() != mem.size as usize {
                        panic!("Mismatch! readed size:{} memsize: {}", buf.len(), mem.size);
                    }
                    temp = buf;
                } else if mem.required == MACHINE_ROM_REQUIRED {
                    panic!("Reading ROM failed");
                }
                self.memmap.register_memory(temp, mem.start, true);
            }
        }
        self.init_generic_xt(hwflags);
    }

    pub fn update_timing(&mut self) -> Vec<TimerCalleeId> {
        self.timing.update()
    }

    pub fn render_vga(&mut self) {
        self.vga.render();
    }

    pub fn vga_texture_data(&mut self) -> Option<(&[u32], usize)> {
        self.vga.texture_data()
    }

    pub fn handle_mouse_event(&mut self, con_evt: ConsoleEvent) {
        self.mouse.action(con_evt);
    }

    pub fn scancode(&self) -> u8 {
        self.scancode
    }

    pub fn set_scancode(&mut self, code: u8) {
        self.scancode = code;
    }

    pub fn set_baudrate(&mut self, rate: u32) {
        self.baudrate = rate;
    }

    pub fn timing(&mut self) -> Timing {
        self.timing.clone()
    }

    pub fn timing_timer_enable(&mut self, tnum: u32) {
        self.timing.timerEnable(tnum);
    }

    pub fn timing_timer_disable(&mut self, tnum: u32) {
        self.timing.timerDisable(tnum);
    }

    pub fn vga_set_lock_fps(&mut self, fps: f64) {
        self.vga.set_lockFPS(fps);
    }

    pub fn vga_blinkCallback(&mut self) {
        self.vga.blinkCallback();
    }

    pub fn vga_drawCallback(&mut self) {
        self.vga.drawCallback();
    }

    pub fn vga_hblankCallback(&mut self) -> Option<TimerRequest> {
        self.vga.hblankCallback()
    }

    pub fn vga_hblankEndCallback(&mut self) -> Option<TimerRequest> {
        self.vga.hblankEndCallback()
    }

    pub fn mouse_tick(&mut self) -> MouseResponse {
        self.mouse.tick(&self.uart)
    }

    pub fn uart_rxdata(&mut self, idx: usize, value: u8) -> Option<u8> {
        self.uart[idx].rxdata(value)
    }

    pub fn pcspeaker_tick(&mut self) {
        self.pcspeaker.tick();
    }

    pub fn set_pcspeaker_gatestate(&mut self, gate: u8, value: u8) {
        self.pcspeaker.setGateState(gate, value);
    }

    pub fn set_blaster_sample(&mut self, value: i16) {
        self.blaster.set_sample(value);
    }

    pub fn blaster_irq(&self) -> u8 {
        self.blaster.irq()
    }

    pub fn blaster_dmachan(&self) -> u8 {
        self.blaster.dmachan()
    }

    pub fn blaster_tick(&mut self) -> BlasterResponse {
        self.blaster.tick()
    }

    pub fn i8255_tick(&mut self) {
        self.i8255.tick();
    }

    pub fn pit8253_tick(&mut self) -> Pit8253Response {
        self.pit8253.tick()
    }

    pub fn pic8259_irr(&self) -> u8 {
        self.pic8259.irr()
    }

    pub fn pic8259_imr(&self) -> u8 {
        self.pic8259.imr()
    }

    pub fn pic8259_nextintr(&mut self) -> u8 {
        self.pic8259.nextintr()
    }

    pub fn pic8259_doirq(&mut self, irq: u8) {
        self.pic8259.doirq(irq);
    }

    pub fn i8237_next_address_w(&mut self, ch: u8) -> u32 {
        self.i8237.next_address_w(ch)
    }

    pub fn i8237_next_address_r(&mut self, ch: u8) -> u32 {
        self.i8237.next_address_r(ch)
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

    pub fn set_bios_disk_boot_drive(&mut self, drive: BootDrive) {
        self.bios_disk.set_boot(drive);
    }

    pub fn bios_disk_disk_ref(&self, disk_idx: usize) -> &DISK_t {
        self.bios_disk.disk_ref(disk_idx)
    }

    pub fn bios_disk_num_hdds(&mut self) -> u8 {
        self.bios_disk.num_hdds()
    }

    pub fn bios_disk_inserted(&self, curdisk: usize) -> bool {
        self.bios_disk.inserted(curdisk)
    }

    pub fn bios_disk_insert(
        &mut self,
        drivenum: usize,
        filename: &str,
    ) -> Result<Option<(u32, u8)>> {
        self.bios_disk.insert(drivenum, filename)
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

    pub fn init_uart(&mut self, idx: usize, base: u16, irq: u8, baudrate: u32, type_: &UartType) {
        let mut timing = self.timing();
        match type_ {
            UartType::Mouse => {
                self.uart[idx].init(irq, true);
                let (rp, wp) = Uart::port_ranges(base);
                self.ports.reqister_ranges(rp, Some(wp));

                self.mouse.init(idx);
                let timer = Timer {
                    interval: (baudrate as f64 / 9.0) as u64,
                    previous: 0,
                    callee_id: TimerCalleeId::Mouse,
                    enabled: true,
                };
                timing.addTimer(timer);
            }
            UartType::None => {
                self.uart[idx].init(irq, false);
                let (rp, wp) = Uart::port_ranges(base);
                self.ports.reqister_ranges(rp, Some(wp));
            }
        }
    }

    fn init_generic_xt(&mut self, hwflags: u64) {
        let mut timing = self.timing.clone();

        self.pic8259.init();
        let (rp, wp) = Pic8259A::port_ranges();
        self.ports.reqister_ranges(rp, Some(wp));

        self.pit8253.init(timing.clone());
        let (rp, wp) = Pit8253::port_ranges();
        self.ports.reqister_ranges(rp, Some(wp));

        self.i8237.init();
        let ((rp1, wp1), (rp2, wp2)) = I8237A::port_ranges();
        self.ports.reqister_ranges(rp1, Some(wp1));
        self.ports.reqister_ranges(rp2, Some(wp2));

        self.i8255.init(timing.clone());
        let (rp, wp) = I8255::port_ranges();
        self.ports.reqister_ranges(rp, Some(wp));

        self.pcspeaker.init(timing.clone());

        //check machine HW flags and init devices accordingly
        if (hwflags & MACHINE_HW_BLASTER) != 0 && (hwflags & MACHINE_HW_SKIP_BLASTER) == 0 {
            self.blaster.init(timing.clone(), 1, 5);
            let (rp, wp) = Blaster::port_ranges(0x220);
            self.ports.reqister_ranges(rp, Some(wp));

            self.opl3.init();
            let (rp, wp) = Opl3::port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));
            self.mixBlaster = 1;
            self.mixOPL = 1;
        } else if (hwflags & MACHINE_HW_OPL) != 0 && (hwflags & MACHINE_HW_SKIP_OPL) == 0 {
            //else if because some games won't detect an SB without seeing the OPL, so if SB enabled then OPL already is
            self.opl3.init();
            let (rp, wp) = Opl3::port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));
            self.mixOPL = 1;
        }
        if (hwflags & MACHINE_HW_RTC) != 0 && (hwflags & MACHINE_HW_SKIP_RTC) == 0 {
            let read8_pair = rtc_init();
            self.ports.reqister_ranges(read8_pair, None);
        }

        if (hwflags & MACHINE_HW_UART0_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0 {
            self.uart[0].init(4, false);
            let (rp, wp) = Uart::port_ranges(0x3F8);
            self.ports.reqister_ranges(rp, Some(wp));
        } else if (hwflags & MACHINE_HW_UART0_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART0) == 0
        {
            self.uart[0].init(4, true);
            let (rp, wp) = Uart::port_ranges(0x3F8);
            self.ports.reqister_ranges(rp, Some(wp));

            self.mouse.init(0);
            let baudrate = self.baudrate;
            let timer = Timer {
                interval: (baudrate as f64 / 9.0) as u64,
                previous: 0,
                callee_id: TimerCalleeId::Mouse,
                enabled: true,
            };
            timing.addTimer(timer);
        }

        if (hwflags & MACHINE_HW_UART1_NONE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0 {
            self.uart[1].init(3, false);
            let (rp, wp) = Uart::port_ranges(0x2F8);
            self.ports.reqister_ranges(rp, Some(wp));
        } else if (hwflags & MACHINE_HW_UART1_MOUSE) != 0 && (hwflags & MACHINE_HW_SKIP_UART1) == 0
        {
            self.uart[1].init(3, true);
            let (rp, wp) = Uart::port_ranges(0x2F8);
            self.ports.reqister_ranges(rp, Some(wp));

            self.mouse.init(1);
            let baudrate = self.baudrate;
            let timer = Timer {
                interval: (baudrate as f64 / 9.0) as u64,
                previous: 0,
                callee_id: TimerCalleeId::Mouse,
                enabled: true,
            };
            timing.addTimer(timer);
        }
        self.vga.init(timing);
        let (rp, wp) = Vga::port_ranges();
        self.ports.reqister_ranges(rp, Some(wp));
        let (start, len) = Vga::vram_range();
        self.memmap.register_vram_range(start, len);
        if let Ok((rom, start_addr)) = Vga::vrom() {
            self.memmap.register_memory(rom, start_addr, true);
        }
    }

    fn segbase(x: u16) -> u32 {
        (x as u32) << 4
    }
}
