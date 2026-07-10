#[cfg(debug_assertions)]
use crate::{LOGGING_ENABLED, cpu_logger::Pic8259State};
use crate::{
    machine::{
        PortsPair,
        chipset::{i8255::I8255Response, pit8253::Pit8253Response},
        machine_definition::{MachineAttribute, MachineConfig, MemoryType},
        modules::{audio::blaster::BlasterResponse, input::mouse::MouseResponse},
        rtc_init,
    },
    sdlconsole::ConsoleEvent,
    types::{POST_PORT, Timer, TimerCalleeId, TimerRequest},
};
use anyhow::Result;
use std::{collections::VecDeque, fs};

#[cfg(debug_assertions)]
use std::sync::atomic::Ordering;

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
    scancode_fifo: VecDeque<u8>,
    mixOPL: u8,
    mixBlaster: u8,
    baudrate: u32,
    post_code: u8,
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
            scancode_fifo: VecDeque::new(),
            mixOPL: 0,
            mixBlaster: 0,
            baudrate: 0,
            post_code: 0,
        }
    }

    pub fn init(&mut self, config: &MachineConfig) {
        //Initialize machine memory map
        for mem_config in config.mem_configs.iter() {
            match mem_config.memtype {
                MemoryType::Ram => {
                    let temp: Vec<u8> = vec![0; mem_config.size as usize];
                    self.memmap.register_memory(temp, mem_config.start, false);
                }
                MemoryType::Rom => {
                    let path = mem_config.filename.clone().unwrap();
                    if let Ok(buf) = fs::read(path.as_str()) {
                        if buf.len() != mem_config.size as usize {
                            panic!(
                                "Mismatch! readed size:{} memsize: {}",
                                buf.len(),
                                mem_config.size
                            );
                        }
                        self.memmap.register_memory(buf, mem_config.start, true);
                    } else {
                        panic!("Reading ROM failed");
                    }
                }
                _ => {}
            }
        }
        self.init_generic_xt(config);
    }

    pub fn update_timing(&mut self, cycles_delta: u64) -> Vec<TimerCalleeId> {
        self.timing.update(cycles_delta)
    }

    pub fn render_vga(&mut self) {
        self.vga.render();
    }

    pub fn vga_texture_data(&mut self) -> Option<(&[u32], usize)> {
        self.vga.texture_data()
    }

    #[allow(unused)]
    pub fn handle_mouse_event(&mut self, con_evt: ConsoleEvent) {
        self.mouse.action(con_evt);
    }

    pub fn set_scancode(&mut self, code: u8) {
        self.scancode_fifo.push_back(code);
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

    pub fn speaker_sample(&self) -> i16 {
        self.pcspeaker.amplitude()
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
        match self.memmap.read(addr32) {
            Ok((value, is_vram)) => {
                if is_vram {
                    return self.vga.readmemory(addr32);
                }
                return value;
            }
            #[allow(unused)]
            Err(e) => {
                #[cfg(debug_assertions)]
                if LOGGING_ENABLED.load(Ordering::Relaxed) {
                    log::warn!("Memory read error at address 0x{:05X}: {:?}", addr32, e);
                }
                return 0xFF;
            }
        }
    }

    pub fn read16(&mut self, addr32: u32) -> u16 {
        let v1 = self.read8(addr32) as u16;
        let v2 = (self.read8(addr32 + 1) as u16) << 8;
        v1 | v2
    }

    pub fn write8(&mut self, addr32: u32, value: u8) {
        match self.memmap.write(addr32, value) {
            Ok(is_vram) => {
                if is_vram {
                    match self.vga.writememory(addr32 as u32, value) {
                        Ok(()) =>
                        {
                            #[cfg(debug_assertions)]
                            if LOGGING_ENABLED.load(Ordering::Relaxed) {
                                log::debug!("VRam address 0x{:05X}", addr32);
                            }
                        }
                        #[allow(unused)]
                        Err(e) =>
                        {
                            #[cfg(debug_assertions)]
                            if LOGGING_ENABLED.load(Ordering::Relaxed) {
                                log::warn!("{:?}", e);
                            }
                        }
                    }
                }
            }
            #[allow(unused)]
            Err(e) =>
            {
                #[cfg(debug_assertions)]
                if LOGGING_ENABLED.load(Ordering::Relaxed) {
                    log::warn!("Memory write error at address 0x{:05X}: {:?}", addr32, e);
                }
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
                PortsCalleeId::PostRead => return self.post_code,
                PortsCalleeId::I8237ReadPort => return self.i8237.readport(portnum),
                PortsCalleeId::I8237ReadPage => return self.i8237.readpage(portnum),
                PortsCalleeId::Pit8253Read => return self.pit8253.read(portnum),
                PortsCalleeId::I8255ReadPort => {
                    if let Some(v) = self.i8255.readport(portnum) {
                        return v;
                    }
                    if let Some(code) = self.scancode_fifo.pop_front() {
                        if !self.scancode_fifo.is_empty() {
                            self.pic8259_doirq(1);
                        }
                        return code;
                    }
                    return 0;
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
        if portnum == POST_PORT {
            return self.post_code as u16 | ((self.read_ports8(portnum + 1) as u16) << 8);
        }
        let lo = self.read_ports8(portnum) as u16;
        lo | ((self.read_ports8(portnum + 1) as u16) << 8)
    }

    pub fn write_ports8(&mut self, portnum: u16, value: u8) {
        if let Some(id) = self.ports.callee_id_w8(portnum) {
            match id {
                PortsCalleeId::PostWrite => {
                    self.post_code = value;
                    return;
                }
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
                    let responses = self.i8255.writeport(portnum, value);
                    for res in responses {
                        match res {
                            I8255Response::SetScancode(code) => self.set_scancode(code),
                            I8255Response::PcSpeakerGate(req) => {
                                if req.use_timer2 {
                                    self.pcspeaker.selectGate(PC_SPEAKER_USE_TIMER2);
                                } else {
                                    self.pcspeaker.selectGate(PC_SPEAKER_USE_DIRECT);
                                }
                                self.pcspeaker
                                    .setGateState(PC_SPEAKER_GATE_DIRECT, req.direct_gate);
                            }
                        }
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
        if portnum == POST_PORT {
            self.post_code = value as u8;
            self.write_ports8(portnum + 1, (value >> 8) as u8);
            return;
        }
        self.write_ports8(portnum, value as u8);
        self.write_ports8(portnum + 1, (value >> 8) as u8);
    }

    fn init_generic_xt(&mut self, config: &MachineConfig) {
        let mut timing = self.timing.clone();

        let (rp, wp) = Self::post_port_ranges();
        self.ports.reqister_ranges(rp, Some(wp));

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
        if config.attributes.contains(&MachineAttribute::HasBlaster) {
            self.blaster.init(timing.clone(), 1, 5);
            let (rp, wp) = Blaster::port_ranges(0x220);
            self.ports.reqister_ranges(rp, Some(wp));

            self.opl3.init();
            let (rp, wp) = Opl3::port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));
            self.mixBlaster = 1;
            self.mixOPL = 1;
        } else if config.attributes.contains(&MachineAttribute::HasOpl) {
            //else if because some games won't detect an SB without seeing the OPL, so if SB enabled then OPL already is
            self.opl3.init();
            let (rp, wp) = Opl3::port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));
            self.mixOPL = 1;
        }
        if config.attributes.contains(&MachineAttribute::HasRtc) {
            let read8_pair = rtc_init();
            self.ports.reqister_ranges(read8_pair, None);
        }

        let mut has_mouse = false;
        if config.attributes.contains(&MachineAttribute::HasMouseUart0) {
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
                hz: 0,
            };
            timing.addTimer(timer);
            has_mouse = true;
        } else {
            self.uart[0].init(4, false);
            let (rp, wp) = Uart::port_ranges(0x3F8);
            self.ports.reqister_ranges(rp, Some(wp));
        }
        if !has_mouse && config.attributes.contains(&MachineAttribute::HasMouseUart1) {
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
                hz: 0,
            };
            timing.addTimer(timer);
        } else {
            self.uart[1].init(3, false);
            let (rp, wp) = Uart::port_ranges(0x2F8);
            self.ports.reqister_ranges(rp, Some(wp));
        }

        self.vga.init(timing);
        let (rp, wp) = Vga::port_ranges();
        self.ports.reqister_ranges(rp, Some(wp));
        for mem_config in config.mem_configs.iter() {
            match mem_config.memtype {
                MemoryType::VideoRam => {
                    self.memmap
                        .register_vram_range(mem_config.start, mem_config.size);
                }
                MemoryType::VideoRom => {
                    let path = mem_config.filename.clone().unwrap();
                    if let Ok(buf) = fs::read(path.as_str()) {
                        if buf.len() == mem_config.size as usize {
                            self.memmap.register_memory(buf, mem_config.start, true);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn segbase(x: u16) -> u32 {
        (x as u32) << 4
    }

    fn post_port_ranges() -> (PortsPair, PortsPair) {
        let start: u16 = POST_PORT;
        let range = start..start + 1;
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::PostRead);
        let write8_pair: PortsPair = (range, PortsCalleeId::PostWrite);
        (read8_pair, write8_pair)
    }
}

#[allow(unused)]
#[cfg(debug_assertions)]
impl DataBus {
    pub fn post_code(&self) -> u8 {
        return self.post_code;
    }

    pub fn set_pic_state(&self, pic_state: &mut Pic8259State) {
        self.pic8259.set_state(pic_state);
    }

    pub fn dump_memory(&self, filename: &str) {
        if let Err(e) = self.memmap.dump_memory(filename) {
            if LOGGING_ENABLED.load(Ordering::Relaxed) {
                log::error!("dump_memory() failed: {:?}", e);
            }
        }
    }
}
