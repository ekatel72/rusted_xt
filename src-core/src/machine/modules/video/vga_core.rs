use std::ops::{Deref, DerefMut};

#[cfg(debug_assertions)]
#[allow(unused)]
use crate::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::{AtomicUsize, Ordering};

pub const X_TILESIZE: u16 = 16;
pub const Y_TILESIZE: u16 = 24;

const VRAM_SIZE: u32 = 0x40000;
const CHARMAP_SIZE: usize = 0x2000;

const CHARMAP_OFFSET: [u16; 8] = [
    0x0000, 0x4000, 0x8000, 0xc000, 0x2000, 0x6000, 0xa000, 0xe000,
];

const TEXT_SNAP_SIZE: [u32; 4] = [0x20000, 0x10000, 0x8000, 0x8000];

const CC_DATA: [[u8; 4]; 16] = [
    [0x00, 0x00, 0x00, 0x00],
    [0xff, 0x00, 0x00, 0x00],
    [0x00, 0xff, 0x00, 0x00],
    [0xff, 0xff, 0x00, 0x00],
    [0x00, 0x00, 0xff, 0x00],
    [0xff, 0x00, 0xff, 0x00],
    [0x00, 0xff, 0xff, 0x00],
    [0xff, 0xff, 0xff, 0x00],
    [0x00, 0x00, 0x00, 0xff],
    [0xff, 0x00, 0x00, 0xff],
    [0x00, 0xff, 0x00, 0xff],
    [0xff, 0xff, 0x00, 0xff],
    [0x00, 0x00, 0xff, 0xff],
    [0xff, 0x00, 0xff, 0xff],
    [0x00, 0xff, 0xff, 0xff],
    [0xff, 0xff, 0xff, 0xff],
];

#[derive(Default)]
struct CrtcParams {
    htotal: u16,
    vtotal: u16,
    vbstart: u16,
    vrstart: u16,
}

#[derive(Default)]
struct MiscOutput {
    color_emulation: bool, // 1=color emulation, base address = 3Dx
    // 0=mono emulation,  base address = 3Bx
    enable_ram: bool,       // enable CPU access to video memory if set
    clock_select: u8,       // 0=25Mhz 1=28Mhz
    select_high_bank: bool, // when in odd/even modes, select
    // high 64k bank if set
    horiz_sync_pol: bool, // bit6: negative if set
    vert_sync_pol: bool,  // bit7: negative if set
                          //   bit7,bit6 represent number of lines on display:
                          //   0 = reserved
                          //   1 = 400 lines
                          //   2 = 350 lines
                          //   3 - 480 lines
}

#[derive(Default)]
struct Crtc {
    address: u8,
    reg: [u8; 0x19],
    write_protect: bool,
    start_addr: u16,
    max_reg: u8, // for logging only (VGA 0x18 / modified by extension)
}

#[derive(Default)]
struct ModeCtrl {
    graphics_alpha: bool,
    display_type: bool,
    enable_line_graphics: bool,
    blink_intensity: bool,
    pixel_panning_compat: bool,
    pixel_clock_select: bool,
    internal_palette_size: bool,
}

#[derive(Default)]
struct AttributeCtrl {
    flip_flop: bool, /* 0 = address, 1 = data-write */
    address: u8,     /* register number */
    video_enabled: bool,
    palette_reg: [u8; 16],
    overscan_color: u8,
    color_plane_enable: u8,
    horiz_pel_panning: u8,
    color_select: u8,
    mode_ctrl: ModeCtrl,
}

#[derive(Default)]
struct PelData {
    red: u8,
    green: u8,
    blue: u8,
}

struct Pel {
    write_data_register: u8,
    write_data_cycle: u8, /* 0, 1, 2 */
    read_data_register: u8,
    read_data_cycle: u8, /* 0, 1, 2 */
    dac_state: u8,
    data: [PelData; 256],
    mask: u8,
}

impl Default for Pel {
    fn default() -> Self {
        Self {
            write_data_register: 0,
            write_data_cycle: 0,
            read_data_register: 0,
            read_data_cycle: 0,
            dac_state: 0,
            data: std::array::from_fn(|_| PelData::default()),
            mask: 0,
        }
    }
}

#[derive(Default)]
struct GraphicsCtrl {
    index: u8,
    set_reset: u8,
    enable_set_reset: u8,
    color_compare: u8,
    data_rotate: u8,
    raster_op: u8,
    read_map_select: u8,
    write_mode: u8,
    read_mode: u32,
    odd_even: bool,
    chain_odd_even: bool,
    shift_reg: u8,
    graphics_alpha: bool,
    memory_mapping: u8, /* 0 = use A0000-BFFFF
                         * 1 = use A0000-AFFFF EGA/VGA graphics modes
                         * 2 = use B0000-B7FFF Monochrome modes
                         * 3 = use B8000-BFFFF CGA modes
                         */
    color_dont_care: u8,
    bitmask: u8,
    latch: [u8; 4],
}

#[derive(Default)]
struct Sequencer {
    index: u8,
    map_mask: u8,
    reset1: bool,
    reset2: bool,
    reg1: u8,
    char_map_select: u8,
    extended_mem: bool,
    odd_even_dis: bool,
    chain_four: bool,
    clear_screen: bool,
}

struct Tile(pub [u8; X_TILESIZE as usize * Y_TILESIZE as usize * 4]);
impl Default for Tile {
    fn default() -> Self {
        Self([0u8; X_TILESIZE as usize * Y_TILESIZE as usize * 4])
    }
}
impl Deref for Tile {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Tile {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Debug, Clone, Copy)]
pub struct VgaCoreTimingParams {
    pub update_interval_usec: u32,
    pub update_mode_vsync: bool,
    pub vsync_intervals: [u32; 2],
}

#[derive(Clone)]
pub struct TileUpdate {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub data: [u8; X_TILESIZE as usize * Y_TILESIZE as usize * 4],
}

pub struct CharMap(pub [u8; CHARMAP_SIZE]);
impl Default for CharMap {
    fn default() -> Self {
        Self([0u8; CHARMAP_SIZE])
    }
}
impl Deref for CharMap {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for CharMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Default)]
struct StateInfo {
    misc_output: MiscOutput,
    feature_control: u8,
    crtc: Crtc,
    attribute_ctrl: AttributeCtrl,
    pel: Pel,
    graphics_ctrl: GraphicsCtrl,
    sequencer: Sequencer,
    vga_enabled: bool,
    vga_mem_updated: u8,
    line_offset: u16,
    line_compare: u16,
    vertical_display_end: u16,
    blink_counter: u32,
    vga_tile_updated: Vec<bool>,
    memory: Vec<u8>,
    memsize: u32,
    vgamem_mask: u32,
    text_buffer_update: bool,
    text_buffer: Vec<u8>,   // active text memory in legacy format
    text_snapshot: Vec<u8>, // current text snapshot
    tile: Tile,
    charmap_address1: u16,
    charmap_address2: u16,
    charmap: CharMap,
    x_dotclockdiv2: bool,
    y_doublescan: bool,
    vclk: [u32; 4],
    htotal_usec: u32,
    hbstart_usec: u32,
    hbend_usec: u32,
    vtotal_usec: u32,
    vblank_usec: u32,
    vrstart_usec: u32,
    vrend_usec: u32,
    display_start_usec: u64,
    display_current_usec: u64,
    cpu_time_usec: u64,
    cpu_time_at_tick_usec: u64,
    cpu_time_valid: bool,
    dac_shift: u8,
    last_xres: u16,
    last_yres: u16,
    last_bpp: u8,
    last_fw: u8,
    last_fh: u8,
    max_xres: u16,
    max_yres: u16,
    num_x_tiles: u16,
    num_y_tiles: u16,
}

#[derive(Default)]
pub struct VgaCore {
    s: StateInfo,
    vga_update_interval: u32,
    update_realtime: bool,
    update_mode_vsync: bool,
    vtimer_toggle: u8,
    vtimer_interval: [u32; 2],
    cs_visible: bool,
    cs_counter: u32,
    pending_tile_updates: Vec<TileUpdate>,
    text_update_needed: bool,
    palette_dirty: bool,
}

impl VgaCore {
    pub fn new() -> Self {
        Self {
            cs_counter: 1,
            pending_tile_updates: Vec::new(),
            text_update_needed: false,
            palette_dirty: false,
            ..Default::default()
        }
    }

    pub fn init(&mut self) {
        self.init_standard_vga();
        self.s.vgamem_mask = 0x3ffff;
        self.s.memory = vec![0u8; VRAM_SIZE as usize];
        self.s.memsize = VRAM_SIZE;
        self.init_gui();
        let max_xres = self.s.max_xres;
        let max_yres = self.s.max_yres;
        let num_x_tiles = max_xres / X_TILESIZE + ((max_xres % X_TILESIZE) > 0) as u16;
        let num_y_tiles = max_yres / Y_TILESIZE + ((max_yres % Y_TILESIZE) > 0) as u16;
        self.s.num_x_tiles = num_x_tiles;
        self.s.num_y_tiles = num_y_tiles;
        self.s.vga_tile_updated =
            vec![false; self.s.num_x_tiles as usize * self.s.num_y_tiles as usize];

        self.s.last_xres = 640;
        self.s.last_yres = 400;
        self.s.last_fw = 8;
        self.s.last_fh = 16;
        self.s.last_bpp = 8;
        let _ = self.init_system_timer();
    }

    pub fn after_restore_state(&mut self) {
        self.calculate_retrace_timing();
        self.s.text_buffer_update = true;
        self.s.last_xres = self.s.max_xres;
        self.s.last_yres = self.s.max_yres;
        self.redraw_area(0, 0, self.s.max_xres, self.s.max_yres);
    }

    pub fn update(&mut self) {
        let mut cs_toggle = false;

        self.cs_counter = self.cs_counter.wrapping_sub(1);
        /* no screen update necessary */
        if self.s.vga_mem_updated == 0 && self.cs_counter > 0 {
            return;
        }
        if self.cs_counter == 0 {
            self.cs_counter = self.s.blink_counter;
            if !self.s.graphics_ctrl.graphics_alpha
                || self.s.attribute_ctrl.mode_ctrl.blink_intensity
            {
                cs_toggle = true;
                self.cs_visible = !self.cs_visible;
            } else {
                if self.s.vga_mem_updated == 0 {
                    return;
                }
                cs_toggle = false;
                self.cs_visible = false;
            }
        }

        if self.s.graphics_ctrl.graphics_alpha {
            // Graphics mode
            let start_addr: u32 = self.s.crtc.start_addr as u32 & self.s.vgamem_mask;
            let (i_width, i_height) = self.determine_screen_dimensions();
            let dims_changed =
                i_width != self.s.last_xres || i_height != self.s.last_yres || self.s.last_bpp > 8;
            self.s.last_xres = i_width;
            self.s.last_yres = i_height;
            self.s.last_bpp = 8;
            if dims_changed {
                self.redraw_area(0, 0, i_width, i_height);
            }
            if self.skip_update() {
                return;
            }

            match self.s.graphics_ctrl.shift_reg {
                0 => {
                    if (self.s.crtc.reg[0x17] & 1) == 0 {
                        let mut line_compare = self.s.line_compare;
                        if self.s.y_doublescan {
                            line_compare >>= 1;
                        }
                        for (yti, yc) in (0..i_height).step_by(Y_TILESIZE as usize).enumerate() {
                            let yti = yti as u16;
                            for (xti, xc) in (0..i_width).step_by(X_TILESIZE as usize).enumerate() {
                                let xti = xti as u16;
                                if self.get_tile_updated(xti, yti) {
                                    for r in 0..Y_TILESIZE {
                                        let mut y = yc + r;
                                        if self.s.y_doublescan {
                                            y >>= 1;
                                        }
                                        let mut row_addr = (start_addr & 0xdfff)
                                            .wrapping_add((y as u32 & 1) << 13);
                                        row_addr = row_addr
                                            .wrapping_add((320u32 / 4).wrapping_mul(y as u32 / 2));
                                        for c in 0..X_TILESIZE {
                                            let x = xc + c;
                                            self.s.tile[(r * X_TILESIZE + c) as usize] = self
                                                .get_vga_pixel(
                                                    x,
                                                    y,
                                                    row_addr,
                                                    line_compare,
                                                    self.cs_visible,
                                                );
                                        }
                                    }
                                    self.set_tile_updated(xti, yti, false);
                                    self.pending_tile_updates.push(TileUpdate {
                                        x: xc,
                                        y: yc,
                                        width: X_TILESIZE,
                                        height: Y_TILESIZE,
                                        data: self.s.tile.0,
                                    });
                                }
                            }
                        }
                    } else {
                        let line_compare = self.s.line_compare;
                        let v_repeat = self.y_scan_repeat();
                        for (yti, yc) in (0..i_height).step_by(Y_TILESIZE as usize).enumerate() {
                            let yti = yti as u16;
                            for (xti, xc) in (0..i_width).step_by(X_TILESIZE as usize).enumerate() {
                                let xti = xti as u16;
                                if cs_toggle || self.get_tile_updated(xti, yti) {
                                    for r in 0..Y_TILESIZE {
                                        let phys_y = yc + r;
                                        let row_addr = if phys_y > line_compare {
                                            let vram_row = (phys_y - line_compare - 1) / v_repeat;
                                            (vram_row as u32)
                                                .wrapping_mul(self.s.line_offset as u32)
                                        } else {
                                            let vram_row = phys_y / v_repeat;
                                            start_addr.wrapping_add(
                                                (vram_row as u32)
                                                    .wrapping_mul(self.s.line_offset as u32),
                                            )
                                        };
                                        for c in 0..X_TILESIZE {
                                            let x = xc + c;
                                            self.s.tile[(r * X_TILESIZE + c) as usize] = self
                                                .get_vga_pixel(
                                                    x,
                                                    phys_y,
                                                    row_addr,
                                                    line_compare,
                                                    self.cs_visible,
                                                );
                                        }
                                    }
                                    self.set_tile_updated(xti, yti, false);
                                    self.pending_tile_updates.push(TileUpdate {
                                        x: xc,
                                        y: yc,
                                        width: X_TILESIZE,
                                        height: Y_TILESIZE,
                                        data: self.s.tile.0,
                                    });
                                }
                            }
                        }
                    }
                }
                1 => {
                    let start_addr = start_addr.wrapping_shl(1);
                    for (yti, yc) in (0..i_height).step_by(Y_TILESIZE as usize).enumerate() {
                        let yti = yti as u16;
                        for (xti, xc) in (0..i_width).step_by(X_TILESIZE as usize).enumerate() {
                            let xti = xti as u16;
                            if self.get_tile_updated(xti, yti) {
                                for r in 0..Y_TILESIZE {
                                    let mut y = yc + r;
                                    if self.s.y_doublescan {
                                        y >>= 1;
                                    }
                                    for c in 0..X_TILESIZE {
                                        let mut x = xc + c;
                                        if self.s.x_dotclockdiv2 {
                                            x >>= 1;
                                        }
                                        let mut byte_offset = (start_addr as usize).wrapping_add(
                                            (320usize / 4).wrapping_mul(y as usize / 2),
                                        );
                                        byte_offset = byte_offset.wrapping_add(x as usize / 4);
                                        byte_offset &= 0x1fff;
                                        byte_offset =
                                            byte_offset.wrapping_add((y as usize & 1) << 13);

                                        let attribute = 6 - 2 * (x % 4);
                                        byte_offset = ((byte_offset & !1).wrapping_shl(2))
                                            | (byte_offset & 1);
                                        let mut palette_reg_val =
                                            (self.s.memory[byte_offset]) >> attribute;
                                        palette_reg_val &= 3;
                                        let dac_regno = self.s.attribute_ctrl.palette_reg
                                            [palette_reg_val as usize];
                                        self.s.tile[(r * X_TILESIZE + c) as usize] = dac_regno;
                                    }
                                }
                                self.set_tile_updated(xti, yti, false);
                                self.pending_tile_updates.push(TileUpdate {
                                    x: xc,
                                    y: yc,
                                    width: X_TILESIZE,
                                    height: Y_TILESIZE,
                                    data: self.s.tile.0,
                                });
                            }
                        }
                    }
                }
                2 | 3 => {
                    let line_compare = self.s.line_compare;
                    let v_repeat = self.y_scan_repeat();
                    if (self.s.crtc.reg[0x14] & 0x40) != 0 {
                        if !self.s.misc_output.select_high_bank {
                            panic!("update: select_high_bank != 1");
                        }
                        let line_offset = self.s.line_offset as u32;
                        let start_addr = start_addr.wrapping_shl(2);

                        for (yti, yc) in (0..i_height).step_by(Y_TILESIZE as usize).enumerate() {
                            let yti = yti as u16;
                            for (xti, xc) in (0..i_width).step_by(X_TILESIZE as usize).enumerate() {
                                let xti = xti as u16;
                                if self.get_tile_updated(xti, yti) {
                                    for r in 0..Y_TILESIZE {
                                        let phys_y = yc + r;
                                        let row_addr = if phys_y > line_compare {
                                            let vram_row = (phys_y - line_compare - 1) / v_repeat;
                                            (vram_row as u32).wrapping_mul(line_offset)
                                        } else {
                                            let vram_row = phys_y / v_repeat;
                                            start_addr.wrapping_add(
                                                (vram_row as u32).wrapping_mul(line_offset),
                                            )
                                        };
                                        for c in 0..X_TILESIZE {
                                            let x = (xc + c) >> 1;
                                            let byte_offset = ((row_addr as usize)
                                                .wrapping_add(x as usize))
                                                & 0xffff;
                                            let color: u8 = self.s.memory[byte_offset];
                                            self.s.tile[(r * X_TILESIZE + c) as usize] = color;
                                        }
                                    }
                                    self.set_tile_updated(xti, yti, false);
                                    self.pending_tile_updates.push(TileUpdate {
                                        x: xc,
                                        y: yc,
                                        width: X_TILESIZE,
                                        height: Y_TILESIZE,
                                        data: self.s.tile.0,
                                    });
                                }
                            }
                        }
                    } else if (self.s.crtc.reg[0x17] & 0x40) != 0 {
                        let line_offset = (self.s.line_offset as u32).wrapping_shl(2);
                        let start_addr = start_addr.wrapping_shl(2);
                        for (yti, yc) in (0..i_height).step_by(Y_TILESIZE as usize).enumerate() {
                            let yti = yti as u16;
                            for (xti, xc) in (0..i_width).step_by(X_TILESIZE as usize).enumerate() {
                                let xti = xti as u16;
                                if self.get_tile_updated(xti, yti) {
                                    for r in 0..Y_TILESIZE {
                                        let phys_y = yc + r;
                                        let mut h_panning: u8 =
                                            self.s.attribute_ctrl.horiz_pel_panning / 2;
                                        let row_addr = if phys_y > line_compare {
                                            if self.s.attribute_ctrl.mode_ctrl.pixel_panning_compat
                                            {
                                                h_panning = 0;
                                            }
                                            let vram_row = (phys_y - line_compare - 1) / v_repeat;
                                            (vram_row as u32).wrapping_mul(line_offset)
                                        } else {
                                            let vram_row = phys_y / v_repeat;
                                            start_addr.wrapping_add(
                                                (vram_row as u32).wrapping_mul(line_offset),
                                            )
                                        };
                                        for c in 0..X_TILESIZE {
                                            let mut x = (xc.wrapping_add(c)) >> 1;
                                            x = x.wrapping_add(h_panning as u16);
                                            let byte_offset = ((row_addr as usize)
                                                .wrapping_add(x as usize))
                                                & 0x3ffff;
                                            let color = self.s.memory[byte_offset];
                                            self.s.tile[(r * X_TILESIZE + c) as usize] = color;
                                        }
                                    }
                                    self.set_tile_updated(xti, yti, false);
                                    self.pending_tile_updates.push(TileUpdate {
                                        x: xc,
                                        y: yc,
                                        width: X_TILESIZE,
                                        height: Y_TILESIZE,
                                        data: self.s.tile.0,
                                    });
                                }
                            }
                        }
                    } else {
                        log::trace!("256-color word mode untested");
                        let line_offset = self.s.line_offset as u32;
                        for (yti, yc) in (0..i_height).step_by(Y_TILESIZE as usize).enumerate() {
                            let yti = yti as u16;
                            for (xti, xc) in (0..i_width).step_by(X_TILESIZE as usize).enumerate() {
                                let xti = xti as u16;
                                if self.get_tile_updated(xti, yti) {
                                    for r in 0..Y_TILESIZE {
                                        let phys_y = yc + r;
                                        let vram_row = phys_y / v_repeat;
                                        let row_addr = start_addr.wrapping_add(
                                            (vram_row as u32).wrapping_mul(line_offset),
                                        );
                                        for c in 0..X_TILESIZE {
                                            let x = (xc + c) >> 1;
                                            let byte_offset = (((row_addr as usize)
                                                .wrapping_add((x as usize & !1).wrapping_shl(1)))
                                                | (x as usize & 1))
                                                & self.s.vgamem_mask as usize;
                                            let color = self.s.memory[byte_offset];
                                            self.s.tile[(r * X_TILESIZE + c) as usize] = color;
                                        }
                                    }
                                    self.set_tile_updated(xti, yti, false);
                                    self.pending_tile_updates.push(TileUpdate {
                                        x: xc,
                                        y: yc,
                                        width: X_TILESIZE,
                                        height: Y_TILESIZE,
                                        data: self.s.tile.0,
                                    });
                                }
                            }
                        }
                    }
                }
                _ => {
                    panic!("update: shift_reg == {}", self.s.graphics_ctrl.shift_reg);
                }
            }
            self.s.vga_mem_updated = 0;
            return;
        } else {
            // text mode
            if (self.s.crtc.reg[0x08] & 0x60) > 0 {
                log::error!("byte panning not implemented yet");
            }
            let vde: u32 = self.s.vertical_display_end as u32;
            let mut msl: u8 = self.s.crtc.reg[0x09] & 0x1f;
            let mut cols: u32 = (self.s.crtc.reg[1] as u32).wrapping_add(1);
            if (cols == 1) || (msl == 0) {
                cols = 80;
                msl = 15;
            }
            if (msl == 1) && (vde == 399) {
                msl = 3;
            }
            let mut c_width: u32 = if (self.s.sequencer.reg1 & 0x01) == 1 {
                8
            } else {
                9
            };
            if self.s.x_dotclockdiv2 {
                c_width = c_width.wrapping_shl(1);
            }
            let i_width = (c_width as u16).wrapping_mul(cols as u16);
            let i_height = vde.wrapping_add(1);
            if (i_width != self.s.last_xres)
                || (i_height != self.s.last_yres as u32)
                || (c_width != self.s.last_fw as u32)
                || ((msl + 1) != self.s.last_fh)
                || (self.s.last_bpp > 8)
            {
                self.s.last_xres = i_width;
                self.s.last_yres = i_height as u16;
                self.s.last_fw = c_width as u8;
                self.s.last_fh = msl.wrapping_add(1);
                self.s.last_bpp = 8;
            }
            if self.skip_update() {
                return;
            }
            if (self.s.vga_mem_updated & 4) > 0 {
                self.update_charmap();
            }
            if self.s.text_buffer_update {
                let size = TEXT_SNAP_SIZE[self.s.graphics_ctrl.memory_mapping as usize] as usize;
                for i in (0..size).step_by(2) {
                    self.s.text_buffer[i] = self.s.memory[i * 4];
                    self.s.text_buffer[i + 1] = self.s.memory[i * 4 + 1];
                }
                self.s.text_buffer_update = false;
            }
            self.text_update_needed = true;
            if self.s.vga_mem_updated > 0 {
                let size = TEXT_SNAP_SIZE[self.s.graphics_ctrl.memory_mapping as usize] as usize;
                let snap_len = self.s.text_snapshot.len();
                let copy_len = core::cmp::min(size, snap_len);
                self.s.text_snapshot[..copy_len].copy_from_slice(&self.s.text_buffer[..copy_len]);
                self.s.vga_mem_updated = 0;
            }
        }
    }

    pub fn read16(&mut self, address: u32) -> u16 {
        let ret = self.read(address) as u16;
        let ret = ret | (self.read(address.wrapping_add(1)) as u16) << 8;
        log::trace!("16-bit read from 0x{:04X} = 0x{:04X}", address, ret);
        ret
    }

    pub fn read(&mut self, address: u32) -> u8 {
        if (address >= 0x03b0) && (address <= 0x03bf) && self.s.misc_output.color_emulation {
            let ret = 0xff;
            log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, ret);
            return ret;
        }
        if (address >= 0x03d0) && (address <= 0x03df) && !self.s.misc_output.color_emulation {
            let ret = 0xff;
            log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, ret);
            return ret;
        }

        match address {
            0x03ca => {
                /* Feature Control */
                let ret = self.s.feature_control;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, ret);
                return ret;
            }
            0x03ba | 0x03da => {
                /* Input Status 1 (monochrome) | (color) */
                let mut retval = 0;
                let display_usec = self.display_usec_interp() % self.s.vtotal_usec.max(1) as u64;
                if (display_usec >= self.s.vrstart_usec as u64)
                    && (display_usec <= self.s.vrend_usec as u64)
                {
                    retval |= 0x08;
                }
                if display_usec >= self.s.vblank_usec as u64 {
                    retval |= 0x01;
                } else {
                    let line_usec = display_usec % self.s.htotal_usec.max(1) as u64;
                    if (line_usec >= self.s.hbstart_usec as u64)
                        && (line_usec <= self.s.hbend_usec as u64)
                    {
                        retval |= 0x01;
                    }
                }
                self.s.attribute_ctrl.flip_flop = false;
                return retval;
            }
            0x03c0 => {
                return if !self.s.attribute_ctrl.flip_flop {
                    let vid_enabled = self.s.attribute_ctrl.video_enabled as u8;
                    let retval = vid_enabled << 5 | self.s.attribute_ctrl.address;
                    log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                    retval
                } else {
                    log::error!("io read: 0x3c0: flip_flop != false");
                    0
                };
            }
            0x03c1 => {
                return match self.s.attribute_ctrl.address {
                    0x00 | 0x01 | 0x02 | 0x03 | 0x04 | 0x05 | 0x06 | 0x07 | 0x08 | 0x09 | 0x0a
                    | 0x0b | 0x0c | 0x0d | 0x0e | 0x0f => {
                        let retval = self.s.attribute_ctrl.palette_reg
                            [self.s.attribute_ctrl.address as usize];
                        log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                        retval
                    }
                    0x10 => {
                        /* mode control register */
                        let retval = (self.s.attribute_ctrl.mode_ctrl.graphics_alpha as u8) << 0
                            | (self.s.attribute_ctrl.mode_ctrl.display_type as u8) << 1
                            | (self.s.attribute_ctrl.mode_ctrl.enable_line_graphics as u8) << 2
                            | (self.s.attribute_ctrl.mode_ctrl.blink_intensity as u8) << 3
                            | (self.s.attribute_ctrl.mode_ctrl.pixel_panning_compat as u8) << 5
                            | (self.s.attribute_ctrl.mode_ctrl.pixel_clock_select as u8) << 6
                            | (self.s.attribute_ctrl.mode_ctrl.internal_palette_size as u8) << 7;
                        log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                        retval
                    }
                    0x11 => {
                        /* overscan color register */
                        let retval = self.s.attribute_ctrl.overscan_color;
                        log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                        retval
                    }
                    0x12 => {
                        /* color plane enable */
                        let retval = self.s.attribute_ctrl.color_plane_enable;
                        log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                        retval
                    }
                    0x13 => {
                        /* horizontal PEL panning register */
                        let retval = self.s.attribute_ctrl.horiz_pel_panning;
                        log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                        retval
                    }
                    0x14 => {
                        /* color select register */
                        let retval = self.s.attribute_ctrl.color_select;
                        log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                        retval
                    }
                    _ => {
                        log::info!(
                            "io read: 0x3c1: unknown register 0x{:02X}",
                            self.s.attribute_ctrl.address
                        );
                        0
                    }
                };
            }
            0x03c3 => {
                /* VGA Enable Register */
                let retval = self.s.vga_enabled as u8;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03c4 => {
                /* Sequencer Index Register */
                let retval = self.s.sequencer.index;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03c5 => {
                /* Sequencer Registers 00..04 */
                let retval = match self.s.sequencer.index {
                    0 => {
                        /* sequencer: reset */
                        log::trace!("io read 0x3c5: sequencer reset");
                        self.s.sequencer.reset1 as u8 | (self.s.sequencer.reset2 as u8) << 1
                    }
                    1 => {
                        /* sequencer: clocking mode */
                        log::trace!("io read 0x3c5: sequencer clocking mode");
                        self.s.sequencer.reg1
                    }
                    2 => {
                        /* sequencer: map mask register */
                        self.s.sequencer.map_mask
                    }
                    3 => {
                        /* sequencer: character map select register */
                        self.s.sequencer.char_map_select
                    }
                    4 => {
                        /* sequencer: memory mode register */
                        ((self.s.sequencer.extended_mem as u16) << 1
                            | (self.s.sequencer.odd_even_dis as u16) << 2
                            | (self.s.sequencer.chain_four as u16) << 3)
                            as u8
                    }
                    _ => {
                        log::debug!("io read 0x3c5: index {} unhandled", self.s.sequencer.index);
                        0
                    }
                };
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03c6 => {
                /* PEL mask ??? */
                let retval = self.s.pel.mask;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03c7 => {
                /* DAC state, read = 11b, write = 00b */
                let retval = self.s.pel.dac_state;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03c8 => {
                /* PEL address write mode */
                let retval = self.s.pel.write_data_register;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03c9 => {
                /* PEL Data Register, colors 00..FF */
                let retval = if self.s.pel.dac_state == 0x03 {
                    let retval = match self.s.pel.read_data_cycle {
                        0 => self.s.pel.data[self.s.pel.read_data_register as usize].red,
                        1 => self.s.pel.data[self.s.pel.read_data_register as usize].green,
                        2 => self.s.pel.data[self.s.pel.read_data_register as usize].blue,
                        _ => 0,
                    };
                    self.s.pel.read_data_cycle += 1;
                    if self.s.pel.read_data_cycle >= 3 {
                        self.s.pel.read_data_cycle = 0;
                        self.s.pel.read_data_register =
                            self.s.pel.read_data_register.wrapping_add(1);
                    }
                    retval
                } else {
                    0x3f
                };
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03cc => {
                /* Miscellaneous Output / Graphics 1 Position ??? */
                let retval = (self.s.misc_output.color_emulation as u8) << 0
                    | (self.s.misc_output.enable_ram as u8) << 1
                    | (self.s.misc_output.clock_select & 0x03) << 2
                    | (self.s.misc_output.select_high_bank as u8) << 5
                    | (self.s.misc_output.horiz_sync_pol as u8) << 6
                    | (self.s.misc_output.vert_sync_pol as u8) << 7;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03ce => {
                /* Graphics Controller Index Register */
                let retval = self.s.graphics_ctrl.index;
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03cf => {
                /* Graphics Controller Registers 00..08 */
                let retval: u8 = match self.s.graphics_ctrl.index {
                    0 => self.s.graphics_ctrl.set_reset,        /* Set/Reset */
                    1 => self.s.graphics_ctrl.enable_set_reset, /* Enable Set/Reset */
                    2 => self.s.graphics_ctrl.color_compare,    /* Color Compare */
                    3 => {
                        /* Data Rotate */
                        (self.s.graphics_ctrl.raster_op & 0x03) << 3
                            | (self.s.graphics_ctrl.data_rotate & 0x07) << 0
                    }
                    4 => self.s.graphics_ctrl.read_map_select, /* Read Map Select */
                    5 => {
                        /* Mode */
                        let retval = (self.s.graphics_ctrl.shift_reg & 0x03) << 5
                            | (self.s.graphics_ctrl.odd_even as u8) << 4
                            | ((self.s.graphics_ctrl.read_mode & 0x01) as u8) << 3
                            | (self.s.graphics_ctrl.write_mode & 0x03) << 0;

                        #[cfg(debug_assertions)]
                        if self.s.graphics_ctrl.odd_even || self.s.graphics_ctrl.shift_reg != 0 {
                            log::trace!("io read 0x3cf: reg 05 = 0x{:02X}", retval);
                        }
                        retval
                    }
                    6 => {
                        /* Miscellaneous */
                        (self.s.graphics_ctrl.memory_mapping & 0x03) << 2
                            | (self.s.graphics_ctrl.chain_odd_even as u8) << 1
                            | (self.s.graphics_ctrl.graphics_alpha as u8) << 0
                    }
                    7 => {
                        /* Color Don't Care */
                        self.s.graphics_ctrl.color_dont_care
                    }
                    8 => {
                        /* Bit Mask */
                        self.s.graphics_ctrl.bitmask
                    }
                    _ => {
                        log::debug!(
                            "io read: 0x3cf: index {} unhandled",
                            self.s.graphics_ctrl.index
                        );
                        0
                    }
                };
                log::trace!("8-bit read from 0x{:04X} = 0x{:02X}", address, retval);
                return retval;
            }
            0x03d4 => {
                /* CRTC Index Register (color) */
                return self.s.crtc.address;
            }
            0x03b5 | 0x03d5 => {
                /* CRTC Registers (monochrome) | (color) */
                if self.s.crtc.address == 0x22 {
                    return self.s.graphics_ctrl.latch
                        [self.s.graphics_ctrl.read_map_select as usize];
                }
                if self.s.crtc.address > 0x18 {
                    log::trace!(
                        "io read: invalid CRTC register 0x{:02X}",
                        self.s.crtc.address
                    );
                    return 0;
                }
                return self.s.crtc.reg[self.s.crtc.address as usize];
            }
            _ => {
                log::info!("io read from vga port 0x{:04X}", address);
                return 0;
            }
        }
    }

    pub fn write16(&mut self, address: u32, value: u16) {
        log::trace!("16-bit write to 0x{:04X} = 0x{:04X}", address, value);
        self.write(address, (value & 0xff) as u8);
        self.write(address.wrapping_add(1), ((value >> 8) & 0xff) as u8);
    }

    pub fn write(&mut self, address: u32, value: u8) {
        log::trace!("8-bit write to 0x{:04X} = 0x{:02X}", address, value);
        if address >= 0x03b0 && address <= 0x03bf && self.s.misc_output.color_emulation {
            return;
        }
        if address >= 0x03d0 && address <= 0x03df && !self.s.misc_output.color_emulation {
            return;
        }

        let mut needs_update = false;
        match address {
            0x03c0 => {
                /* Attribute Controller */
                if !self.s.attribute_ctrl.flip_flop {
                    /* address mode */
                    let prev_video_enabled = self.s.attribute_ctrl.video_enabled;
                    self.s.attribute_ctrl.video_enabled = ((value >> 5) & 0x01) != 0;
                    self.s.attribute_ctrl.address = value & 0x1f;
                    if !self.s.attribute_ctrl.video_enabled && prev_video_enabled {
                    } else if self.s.attribute_ctrl.video_enabled && !prev_video_enabled {
                        needs_update = true;
                    }
                } else {
                    /* data-write mode */
                    let ctrl_addr = self.s.attribute_ctrl.address as usize;
                    match ctrl_addr {
                        0x00 | 0x01 | 0x02 | 0x03 | 0x04 | 0x05 | 0x06 | 0x07 | 0x08 | 0x09
                        | 0x0a | 0x0b | 0x0c | 0x0d | 0x0e | 0x0f => {
                            if value != self.s.attribute_ctrl.palette_reg[ctrl_addr] {
                                self.s.attribute_ctrl.palette_reg[ctrl_addr] = value;
                                self.palette_dirty = true;
                                needs_update = true;
                            }
                        }
                        0x10 => {
                            // mode control register
                            let prev_line_graphics =
                                self.s.attribute_ctrl.mode_ctrl.enable_line_graphics;
                            let prev_int_pal_size =
                                self.s.attribute_ctrl.mode_ctrl.internal_palette_size;
                            self.s.attribute_ctrl.mode_ctrl.graphics_alpha =
                                ((value >> 0) & 0x01) != 0;
                            self.s.attribute_ctrl.mode_ctrl.display_type =
                                ((value >> 1) & 0x01) != 0;
                            self.s.attribute_ctrl.mode_ctrl.enable_line_graphics =
                                ((value >> 2) & 0x01) != 0;
                            self.s.attribute_ctrl.mode_ctrl.blink_intensity =
                                ((value >> 3) & 0x01) != 0;
                            self.s.attribute_ctrl.mode_ctrl.pixel_panning_compat =
                                ((value >> 5) & 0x01) != 0;
                            self.s.attribute_ctrl.mode_ctrl.pixel_clock_select =
                                ((value >> 6) & 0x01) != 0;
                            self.s.attribute_ctrl.mode_ctrl.internal_palette_size =
                                ((value >> 7) & 0x01) != 0;
                            if (((value >> 2) & 0x01) != 0) != prev_line_graphics {
                                self.s.vga_mem_updated |= 4;
                            }
                            if (((value >> 7) & 0x01) != 0) != prev_int_pal_size {
                                self.palette_dirty = true;
                                needs_update = true;
                            }
                        }
                        0x11 => {
                            // Overscan Color Register
                            self.s.attribute_ctrl.overscan_color = value & 0x3f;
                        }
                        0x12 => {
                            // Color Plane Enable Register
                            self.s.attribute_ctrl.color_plane_enable = value & 0x0f;
                            needs_update = true;
                        }
                        0x13 => {
                            // Horizontal Pixel Panning Register
                            self.s.attribute_ctrl.horiz_pel_panning = value & 0x0f;
                            needs_update = true;
                        }
                        0x14 => {
                            // Color Select Register
                            self.s.attribute_ctrl.color_select = value & 0x0f;
                            self.palette_dirty = true;
                            needs_update = true;
                        }
                        _ => {
                            log::debug!(
                                "io write 0x3c0: data-write mode 0x{:02X}",
                                self.s.attribute_ctrl.address
                            );
                        }
                    }
                }
                self.s.attribute_ctrl.flip_flop = !self.s.attribute_ctrl.flip_flop;
            }
            0x03c2 => {
                // Miscellaneous Output Register
                self.s.misc_output.color_emulation = ((value >> 0) & 0x01) != 0;
                self.s.misc_output.enable_ram = ((value >> 1) & 0x01) != 0;
                self.s.misc_output.clock_select = ((value >> 2) & 0x03) as u8;
                self.s.misc_output.select_high_bank = ((value >> 5) & 0x01) != 0;
                self.s.misc_output.horiz_sync_pol = ((value >> 6) & 0x01) != 0;
                self.s.misc_output.vert_sync_pol = ((value >> 7) & 0x01) != 0;
                self.calculate_retrace_timing();
            }
            0x03c3 => {
                // VGA enable
                let enabled = (value & 0x01) != 0;
                self.s.vga_enabled = enabled;
            }
            0x03c4 => {
                /* Sequencer Index Register */
                #[cfg(debug_assertions)]
                if value > 4 {
                    log::debug!("io write 3c4: value > 4");
                }
                self.s.sequencer.index = value;
            }
            0x03c5 => {
                /* Sequencer Registers 00..04 */
                match self.s.sequencer.index {
                    0 => {
                        /* sequencer: reset */
                        if self.s.sequencer.reset1 && ((value & 0x01) == 0) {
                            self.s.sequencer.char_map_select = 0;
                            self.s.charmap_address1 = 0;
                            self.s.charmap_address2 = 0;
                            self.s.vga_mem_updated |= 4;
                        }
                        self.s.sequencer.reset1 = ((value >> 0) & 0x01) != 0;
                        self.s.sequencer.reset2 = ((value >> 1) & 0x01) != 0;
                    }
                    1 => {
                        /* sequencer: clocking mode */
                        if ((value ^ self.s.sequencer.reg1) & 0x29) != 0 {
                            self.s.x_dotclockdiv2 = (value & 0x08) > 0;
                            self.s.sequencer.clear_screen = (value & 0x20) > 0;
                            self.calculate_retrace_timing();
                            needs_update = true;
                        }
                        self.s.sequencer.reg1 = value & 0x3d;
                    }
                    2 => {
                        /* sequencer: map mask register */
                        self.s.sequencer.map_mask = value & 0x0f;
                    }
                    3 => {
                        /* sequencer: character map select register */
                        self.s.sequencer.char_map_select = value & 0x3f;
                        let mut charmap1 = value & 0x13;
                        if charmap1 > 3 {
                            charmap1 = (charmap1 & 3) + 4;
                        }
                        let mut charmap2 = (value & 0x2C) >> 2;
                        if charmap2 > 3 {
                            charmap2 = (charmap2 & 3) + 4;
                        }
                        if self.s.crtc.reg[0x09] > 0 {
                            self.s.charmap_address1 = CHARMAP_OFFSET[charmap1 as usize];
                            self.s.charmap_address2 = CHARMAP_OFFSET[charmap2 as usize];
                            self.s.vga_mem_updated |= 4;
                        }
                    }
                    4 => {
                        /* sequencer: memory mode register */
                        self.s.sequencer.extended_mem = ((value >> 1) & 0x01) != 0;
                        self.s.sequencer.odd_even_dis = ((value >> 2) & 0x01) != 0;
                        self.s.sequencer.chain_four = ((value >> 3) & 0x01) != 0;
                    }
                    _ => {
                        log::debug!(
                            "io write 0x3c5: index 0x{:02X} unhandled",
                            self.s.sequencer.index
                        );
                    }
                }
            }
            0x03c6 => {
                /* PEL mask */
                if value != self.s.pel.mask {
                    self.s.pel.mask = value;
                    self.palette_dirty = true;
                    needs_update = true;
                }
            }
            0x03c7 => {
                // PEL address, read mode
                self.s.pel.read_data_register = value;
                self.s.pel.read_data_cycle = 0;
                self.s.pel.dac_state = 0x03;
            }
            0x03c8 => {
                /* PEL address write mode */
                self.s.pel.write_data_register = value;
                self.s.pel.write_data_cycle = 0;
                self.s.pel.dac_state = 0x00;
            }
            0x03c9 => {
                /* PEL Data Register, colors 00..FF */
                let idx = self.s.pel.write_data_register as usize;
                match self.s.pel.write_data_cycle {
                    0 => self.s.pel.data[idx].red = value,
                    1 => self.s.pel.data[idx].green = value,
                    2 => {
                        self.s.pel.data[idx].blue = value;
                        self.palette_dirty = true;
                        let _red = self.s.pel.data[idx].red << self.s.dac_shift;
                        let _green = self.s.pel.data[idx].green << self.s.dac_shift;
                        let _blue = self.s.pel.data[idx].blue << self.s.dac_shift;
                    }
                    _ => {}
                }
                self.s.pel.write_data_cycle += 1;
                if self.s.pel.write_data_cycle >= 3 {
                    self.s.pel.write_data_cycle = 0;
                    self.s.pel.write_data_register = self.s.pel.write_data_register.wrapping_add(1);
                }
            }
            0x03ca => {} /* Graphics 2 Position (EGA) */
            0x03cc => {} /* Graphics 1 Position (EGA) */
            0x03cd => {
                log::debug!("io write to 0x3cd = 0x{:02X}", value);
            }
            0x03ce => {
                /* Graphics Controller Index Register */
                #[cfg(debug_assertions)]
                if value > 0x08 {
                    log::debug!("io write: 0x3ce: value > 8");
                }
                self.s.graphics_ctrl.index = value;
            }
            0x03cf => {
                /* Graphics Controller Registers 00..08 */
                match self.s.graphics_ctrl.index {
                    0 => self.s.graphics_ctrl.set_reset = value & 0x0f, /* Set/Reset */
                    1 => self.s.graphics_ctrl.enable_set_reset = value & 0x0f, /* Enable Set/Reset */
                    2 => self.s.graphics_ctrl.color_compare = value & 0x0f,    /* Color Compare */
                    3 => {
                        /* Data Rotate */
                        self.s.graphics_ctrl.data_rotate = value & 0x07;
                        self.s.graphics_ctrl.raster_op = (value >> 3) & 0x03;
                    }
                    4 => self.s.graphics_ctrl.read_map_select = value & 0x03, /* Read Map Select */
                    5 => {
                        /* Mode */
                        self.s.graphics_ctrl.write_mode = value & 0x03;
                        self.s.graphics_ctrl.read_mode = ((value >> 3) & 0x01) as u32;
                        self.s.graphics_ctrl.odd_even = ((value >> 4) & 0x01) != 0;
                        self.s.graphics_ctrl.shift_reg = (value >> 5) & 0x03;
                        #[cfg(debug_assertions)]
                        {
                            if self.s.graphics_ctrl.odd_even {
                                log::debug!("io write: 0x3cf: mode reg: value = 0x{:02X}", value);
                            }
                            if self.s.graphics_ctrl.shift_reg != 0 {
                                log::debug!("io write: 0x3cf: mode reg: value = 0x{:02X}", value);
                            }
                        }
                    }
                    6 => {
                        /* Miscellaneous */
                        let prev_graphics_alpha = self.s.graphics_ctrl.graphics_alpha;
                        let prev_memory_mapping = self.s.graphics_ctrl.memory_mapping;
                        self.s.graphics_ctrl.graphics_alpha = (value & 0x01) != 0;
                        self.s.graphics_ctrl.chain_odd_even = ((value >> 1) & 0x01) != 0;
                        self.s.graphics_ctrl.memory_mapping = (value >> 2) & 0x03;
                        if prev_memory_mapping != self.s.graphics_ctrl.memory_mapping {
                            needs_update = true;
                        }
                        if prev_graphics_alpha != self.s.graphics_ctrl.graphics_alpha {
                            needs_update = true;
                            self.s.text_buffer_update = true;
                            self.s.last_xres = 0;
                            self.s.last_yres = 0;
                        }
                    }
                    7 => self.s.graphics_ctrl.color_dont_care = value & 0x0f, /* Color Don't Care */
                    8 => self.s.graphics_ctrl.bitmask = value,                /* Bit Mask */
                    _ => {
                        log::debug!(
                            "io write: 0x3cf: index {} unhandled",
                            self.s.graphics_ctrl.index
                        );
                    }
                }
            }
            0x03b4 | 0x03d4 => {
                /* CRTC Index Register (monochrome) | (color) */
                self.s.crtc.address = value & 0x3f;
                #[cfg(debug_assertions)]
                if self.s.crtc.address > self.s.crtc.max_reg {
                    log::debug!(
                        "write: invalid CRTC register 0x{:02X} selected",
                        self.s.crtc.address
                    );
                }
            }
            0x03b5 | 0x03d5 => {
                /* CRTC Registers (monochrome) | (color) */
                let crtc_addr = self.s.crtc.address as usize;
                if crtc_addr > 0x18 {
                    log::debug!(
                        "write: invalid CRTC register 0x{:02X} ignored",
                        self.s.crtc.address
                    );
                    return;
                }
                if self.s.crtc.write_protect && (self.s.crtc.address < 0x08) {
                    if self.s.crtc.address == 0x07 {
                        self.s.crtc.reg[crtc_addr] &= !0x10;
                        self.s.crtc.reg[crtc_addr] |= value & 0x10;
                        self.s.line_compare &= 0x2ff;
                        if (self.s.crtc.reg[0x07] & 0x10) != 0 {
                            self.s.line_compare |= 0x100;
                        }
                        needs_update = true;
                    } else {
                        return;
                    }
                } else {
                    if value != self.s.crtc.reg[crtc_addr] {
                        self.s.crtc.reg[crtc_addr] = value;
                        match crtc_addr {
                            0x00 | 0x02 | 0x03 | 0x05 | 0x06 | 0x10 => {
                                if (self.s.crtc.reg[0x03] & 0x60) > 0 {
                                    log::error!("CRTC: display enable skew not supported");
                                }
                                self.calculate_retrace_timing();
                            }
                            0x07 => {
                                self.s.vertical_display_end &= 0xff;
                                if (self.s.crtc.reg[0x07] & 0x02) != 0 {
                                    self.s.vertical_display_end |= 0x100;
                                }
                                if (self.s.crtc.reg[0x07] & 0x40) != 0 {
                                    self.s.vertical_display_end |= 0x200;
                                }
                                self.s.line_compare &= 0x2ff;
                                if (self.s.crtc.reg[0x07] & 0x10) != 0 {
                                    self.s.line_compare |= 0x100;
                                }
                                self.calculate_retrace_timing();
                                needs_update = true;
                            }
                            0x08 => {
                                // Vertical pel panning change
                                if self.s.graphics_ctrl.graphics_alpha
                                    && ((self.s.crtc.reg[0x08] & 0x1f) > 0)
                                {
                                    log::error!(
                                        "CRTC: vertical pel panning in graphics mode not supported"
                                    );
                                }
                                if (self.s.crtc.reg[0x08] & 0x60) > 0 {
                                    log::error!("CRTC: byte panning not implemented yet");
                                }
                                needs_update = true;
                            }
                            0x09 => {
                                self.s.y_doublescan = (value & 0x9f) > 0;
                                self.s.line_compare &= 0x1ff;
                                if (self.s.crtc.reg[0x09] & 0x40) != 0 {
                                    self.s.line_compare |= 0x200;
                                }
                                self.s.vga_mem_updated |= 4;
                                needs_update = true;
                            }
                            0x0A | 0x0B | 0x0E | 0x0F => {
                                // Cursor size / location change
                                self.s.vga_mem_updated |= 1;
                            }
                            0x0C | 0x0D => {} // Start address change handled in vertical_timer()
                            0x11 => {
                                self.s.crtc.write_protect = (self.s.crtc.reg[0x11] & 0x80) > 0;
                                self.calculate_retrace_timing();
                            }
                            0x12 => {
                                self.s.vertical_display_end &= 0x300;
                                self.s.vertical_display_end |= self.s.crtc.reg[0x12] as u16;
                                self.calculate_retrace_timing();
                            }
                            0x13 | 0x14 | 0x17 => {
                                // Line offset change
                                self.s.line_offset = (self.s.crtc.reg[0x13] as u16) << 1;
                                if (self.s.crtc.reg[0x14] & 0x40) != 0 {
                                    self.s.line_offset <<= 2;
                                } else if (self.s.crtc.reg[0x17] & 0x40) == 0 {
                                    self.s.line_offset <<= 1;
                                }
                                needs_update = true;
                            }
                            0x18 => {
                                self.s.line_compare &= 0x300;
                                self.s.line_compare |= self.s.crtc.reg[0x18] as u16;
                                needs_update = true;
                            }
                            _ => {}
                        }
                    }
                }
            }
            0x03ba | 0x03da => {
                /* Feature Control (monochrome) | (color) */
                self.s.feature_control = value & 0x08;
                log::debug!("io write: 3da: ignoring: feature ctrl & vert sync");
            }
            _ => {
                log::debug!(
                    "unsupported io write to port 0x{:04X}, val=0x{:02X}",
                    address,
                    value
                );
            }
        }

        if needs_update {
            // Mark all video as updated so the changes will go through
            self.redraw_area(0, 0, self.s.last_xres, self.s.last_yres);
        }
    }

    pub fn mem_read(&mut self, addr: u32) -> u8 {
        if !self.s.misc_output.enable_ram {
            return 0xff;
        }
        let mut read_map_select = self.s.graphics_ctrl.read_map_select;
        let offset = if addr >= 0xA0000 {
            match self.s.graphics_ctrl.memory_mapping {
                1 => {
                    // 0xA0000 .. 0xAFFFF
                    if addr > 0xAFFFF {
                        return 0xff;
                    }
                    addr & 0xFFFF
                }
                2 => {
                    // 0xB0000 .. 0xB7FFF
                    if (addr < 0xB0000) || (addr > 0xB7FFF) {
                        return 0xff;
                    }
                    addr & 0x7FFF
                }
                3 => {
                    // 0xB8000 .. 0xBFFFF
                    if addr < 0xB8000 {
                        return 0xff;
                    }
                    addr & 0x7FFF
                }
                _ => {
                    // 0xA0000 .. 0xBFFFF
                    addr & 0x1FFFF
                }
            }
        } else {
            addr
        };
        let offset: usize = (offset & self.s.vgamem_mask) as usize;
        if self.s.sequencer.chain_four {
            // Mode 13h: 320 x 200 256 color mode: chained pixel representation
            return self.s.memory[offset];
        }

        match self.s.graphics_ctrl.read_mode {
            0 => {
                /* read mode 0 */
                if !self.s.sequencer.odd_even_dis {
                    let base = (offset & !1usize).wrapping_shl(2) & self.s.vgamem_mask as usize;
                    self.s.graphics_ctrl.latch[0] = self.s.memory[base];
                    self.s.graphics_ctrl.latch[1] = self.s.memory[base.wrapping_add(1)];
                    self.s.graphics_ctrl.latch[2] = self.s.memory[base.wrapping_add(2)];
                    self.s.graphics_ctrl.latch[3] = self.s.memory[base.wrapping_add(3)];
                    read_map_select = (read_map_select & 2) | (offset as u8 & 1);
                } else {
                    let base = offset.wrapping_shl(2) & self.s.vgamem_mask as usize;
                    self.s.graphics_ctrl.latch[0] = self.s.memory[base];
                    self.s.graphics_ctrl.latch[1] = self.s.memory[base.wrapping_add(1)];
                    self.s.graphics_ctrl.latch[2] = self.s.memory[base.wrapping_add(2)];
                    self.s.graphics_ctrl.latch[3] = self.s.memory[base.wrapping_add(3)];
                }
                return self.s.graphics_ctrl.latch[read_map_select as usize];
            }
            1 => {
                /* read mode 1 */
                let color_compare = (self.s.graphics_ctrl.color_compare & 0x0f) as usize;
                let color_dont_care = (self.s.graphics_ctrl.color_dont_care & 0x0f) as usize;
                let base = offset.wrapping_shl(2) & self.s.vgamem_mask as usize;
                let mut latch0 = self.s.memory[base];
                self.s.graphics_ctrl.latch[0] = latch0;
                let mut latch1 = self.s.memory[base.wrapping_add(1)];
                self.s.graphics_ctrl.latch[1] = latch1;
                let mut latch2 = self.s.memory[base.wrapping_add(2)];
                self.s.graphics_ctrl.latch[2] = latch2;
                let mut latch3 = self.s.memory[base.wrapping_add(3)];
                self.s.graphics_ctrl.latch[3] = latch3;

                latch0 ^= CC_DATA[color_compare][0];
                latch1 ^= CC_DATA[color_compare][1];
                latch2 ^= CC_DATA[color_compare][2];
                latch3 ^= CC_DATA[color_compare][3];
                latch0 &= CC_DATA[color_dont_care][0];
                latch1 &= CC_DATA[color_dont_care][1];
                latch2 &= CC_DATA[color_dont_care][2];
                latch3 &= CC_DATA[color_dont_care][3];

                return !(latch0 | latch1 | latch2 | latch3);
            }
            _ => {
                return 0;
            }
        }
    }

    pub fn mem_write(&mut self, addr: u32, value: u8) {
        if !self.s.misc_output.enable_ram {
            return;
        }

        let sequ_map_mask = self.s.sequencer.map_mask & 0x0f;
        let offset = if addr >= 0xA0000 {
            match self.s.graphics_ctrl.memory_mapping {
                1 => {
                    // 0xA0000 .. 0xAFFFF
                    if (addr < 0xA0000) || (addr > 0xAFFFF) {
                        return;
                    }
                    addr & 0xFFFF
                }
                2 => {
                    // 0xB0000 .. 0xB7FFF
                    if (addr < 0xB0000) || (addr > 0xB7FFF) {
                        return;
                    }
                    addr & 0x7FFF
                }
                3 => {
                    // 0xB8000 .. 0xBFFFF
                    if (addr < 0xB8000) || (addr > 0xBFFFF) {
                        return;
                    }
                    addr & 0x7FFF
                }
                _ => {
                    // 0xA0000 .. 0xBFFFF
                    if (addr < 0xA0000) || (addr > 0xBFFFF) {
                        return;
                    }
                    addr & 0x1FFFF
                }
            }
        } else {
            addr
        };

        let mut start_addr = self.s.crtc.start_addr;
        let offset = (offset & self.s.vgamem_mask) as u32;

        if self.s.sequencer.chain_four {
            // 320 x 200 256 color mode: chained pixel representation
            self.s.memory[offset as usize] = value;
            self.s.vga_mem_updated |= (1 << (offset % 4)) as u8;
            if self.s.graphics_ctrl.graphics_alpha {
                if (self.s.crtc.reg[0x14] & 0x40) != 0 {
                    start_addr = start_addr.wrapping_shl(2);
                }
                if self.s.line_offset > 0 {
                    let v_repeat = self.y_scan_repeat() as u32;
                    if self.s.line_compare < self.s.vertical_display_end {
                        let x_tileno =
                            (offset % self.s.line_offset as u32) / (X_TILESIZE as u32 / 2);
                        let vram_row = offset / self.s.line_offset as u32;
                        let phys_y0 = (self.s.line_compare as u32)
                            .saturating_add(1)
                            .saturating_add(vram_row.saturating_mul(v_repeat));
                        self.mark_scanline_span_tiles(x_tileno, phys_y0, v_repeat);
                    }
                    if offset >= start_addr as u32 {
                        let offset = offset.wrapping_sub(start_addr as u32);
                        let x_tileno =
                            (offset % self.s.line_offset as u32) / (X_TILESIZE as u32 / 2);
                        let vram_row = offset / self.s.line_offset as u32;
                        let phys_y0 = vram_row.saturating_mul(v_repeat);
                        self.mark_scanline_span_tiles(x_tileno, phys_y0, v_repeat);
                    }
                }
            }
            return;
        }

        let max_offset = offset.wrapping_mul(4).wrapping_add(3);
        if max_offset >= self.s.memsize {
            return; // out of bounds
        }

        let mut new_val: [u8; 4] = [0, 0, 0, 0];
        match self.s.graphics_ctrl.write_mode {
            0 => {
                /* write mode 0 */
                let bitmask = self.s.graphics_ctrl.bitmask;
                let set_reset = self.s.graphics_ctrl.set_reset;
                let enable_set_reset = self.s.graphics_ctrl.enable_set_reset;
                /* perform rotate on CPU data in case its needed */
                let value = if self.s.graphics_ctrl.data_rotate != 0 {
                    (value >> self.s.graphics_ctrl.data_rotate)
                        | (value << (8 - self.s.graphics_ctrl.data_rotate))
                } else {
                    value
                };
                new_val[0] = self.s.graphics_ctrl.latch[0] & !bitmask;
                new_val[1] = self.s.graphics_ctrl.latch[1] & !bitmask;
                new_val[2] = self.s.graphics_ctrl.latch[2] & !bitmask;
                new_val[3] = self.s.graphics_ctrl.latch[3] & !bitmask;
                match self.s.graphics_ctrl.raster_op {
                    0 => {
                        // replace
                        let v = if (enable_set_reset & 1) != 0 {
                            if (set_reset & 1) != 0 {
                                bitmask
                            } else {
                                0
                            }
                        } else {
                            value & bitmask
                        };
                        new_val[0] |= v;
                        let v = if (enable_set_reset & 2) != 0 {
                            if (set_reset & 2) != 0 {
                                bitmask
                            } else {
                                0
                            }
                        } else {
                            value & bitmask
                        };
                        new_val[1] |= v;
                        let v = if (enable_set_reset & 4) != 0 {
                            if (set_reset & 4) != 0 {
                                bitmask
                            } else {
                                0
                            }
                        } else {
                            value & bitmask
                        };
                        new_val[2] |= v;
                        let v = if (enable_set_reset & 8) != 0 {
                            if (set_reset & 8) != 0 {
                                bitmask
                            } else {
                                0
                            }
                        } else {
                            value & bitmask
                        };
                        new_val[3] |= v;
                    }
                    1 => {
                        // AND
                        let v = if (enable_set_reset & 1) != 0 {
                            if (set_reset & 1) != 0 {
                                self.s.graphics_ctrl.latch[0] & bitmask
                            } else {
                                0
                            }
                        } else {
                            (value & self.s.graphics_ctrl.latch[0]) & bitmask
                        };
                        new_val[0] |= v;
                        let v = if (enable_set_reset & 2) != 0 {
                            if (set_reset & 2) != 0 {
                                self.s.graphics_ctrl.latch[1] & bitmask
                            } else {
                                0
                            }
                        } else {
                            (value & self.s.graphics_ctrl.latch[1]) & bitmask
                        };
                        new_val[1] |= v;
                        let v = if (enable_set_reset & 4) != 0 {
                            if (set_reset & 4) != 0 {
                                self.s.graphics_ctrl.latch[2] & bitmask
                            } else {
                                0
                            }
                        } else {
                            (value & self.s.graphics_ctrl.latch[2]) & bitmask
                        };
                        new_val[2] |= v;
                        let v = if (enable_set_reset & 8) != 0 {
                            if (set_reset & 8) != 0 {
                                self.s.graphics_ctrl.latch[3] & bitmask
                            } else {
                                0
                            }
                        } else {
                            (value & self.s.graphics_ctrl.latch[3]) & bitmask
                        };
                        new_val[3] |= v;
                    }
                    2 => {
                        // OR
                        let v = if (enable_set_reset & 1) != 0 {
                            if (set_reset & 1) != 0 {
                                bitmask
                            } else {
                                self.s.graphics_ctrl.latch[0] & bitmask
                            }
                        } else {
                            (value | self.s.graphics_ctrl.latch[0]) & bitmask
                        };
                        new_val[0] = v;
                        let v = if (enable_set_reset & 2) != 0 {
                            if (set_reset & 2) != 0 {
                                bitmask
                            } else {
                                self.s.graphics_ctrl.latch[1] & bitmask
                            }
                        } else {
                            (value | self.s.graphics_ctrl.latch[1]) & bitmask
                        };
                        new_val[1] = v;
                        let v = if (enable_set_reset & 4) != 0 {
                            if (set_reset & 4) != 0 {
                                bitmask
                            } else {
                                self.s.graphics_ctrl.latch[2] & bitmask
                            }
                        } else {
                            (value | self.s.graphics_ctrl.latch[2]) & bitmask
                        };
                        new_val[2] = v;
                        let v = if (enable_set_reset & 8) != 0 {
                            if (set_reset & 8) != 0 {
                                bitmask
                            } else {
                                self.s.graphics_ctrl.latch[3] & bitmask
                            }
                        } else {
                            (value | self.s.graphics_ctrl.latch[3]) & bitmask
                        };
                        new_val[3] = v;
                    }
                    3 => {
                        // XOR
                        let v = if (enable_set_reset & 1) != 0 {
                            if (set_reset & 1) != 0 {
                                !self.s.graphics_ctrl.latch[0] & bitmask
                            } else {
                                self.s.graphics_ctrl.latch[0] & bitmask
                            }
                        } else {
                            (value ^ self.s.graphics_ctrl.latch[0]) & bitmask
                        };
                        new_val[0] = v;
                        let v = if (enable_set_reset & 2) != 0 {
                            if (set_reset & 2) != 0 {
                                !self.s.graphics_ctrl.latch[1] & bitmask
                            } else {
                                self.s.graphics_ctrl.latch[1] & bitmask
                            }
                        } else {
                            (value ^ self.s.graphics_ctrl.latch[1]) & bitmask
                        };
                        new_val[1] = v;
                        let v = if (enable_set_reset & 4) != 0 {
                            if (set_reset & 4) != 0 {
                                !self.s.graphics_ctrl.latch[2] & bitmask
                            } else {
                                self.s.graphics_ctrl.latch[2] & bitmask
                            }
                        } else {
                            (value ^ self.s.graphics_ctrl.latch[2]) & bitmask
                        };
                        new_val[2] = v;
                        let v = if (enable_set_reset & 8) != 0 {
                            if (set_reset & 8) != 0 {
                                !self.s.graphics_ctrl.latch[3] & bitmask
                            } else {
                                self.s.graphics_ctrl.latch[3] & bitmask
                            }
                        } else {
                            (value ^ self.s.graphics_ctrl.latch[3]) & bitmask
                        };
                        new_val[3] = v;
                    }
                    _ => {
                        panic!(
                            "vga_mem_write: write mode 0: op = {}",
                            self.s.graphics_ctrl.raster_op
                        );
                    }
                }
            }
            1 => {
                /* write mode 1 */
                for i in 0..4 {
                    new_val[i] = self.s.graphics_ctrl.latch[i];
                }
            }
            2 => {
                /* write mode 2 */
                let bitmask = self.s.graphics_ctrl.bitmask;
                new_val[0] = self.s.graphics_ctrl.latch[0] & !bitmask;
                new_val[1] = self.s.graphics_ctrl.latch[1] & !bitmask;
                new_val[2] = self.s.graphics_ctrl.latch[2] & !bitmask;
                new_val[3] = self.s.graphics_ctrl.latch[3] & !bitmask;
                match self.s.graphics_ctrl.raster_op {
                    0 => {
                        // write
                        new_val[0] |= if (value & 1) != 0 { bitmask } else { 0 };
                        new_val[1] |= if (value & 2) != 0 { bitmask } else { 0 };
                        new_val[2] |= if (value & 4) != 0 { bitmask } else { 0 };
                        new_val[3] |= if (value & 8) != 0 { bitmask } else { 0 };
                    }
                    1 => {
                        // AND
                        new_val[0] |= if (value & 1) != 0 {
                            self.s.graphics_ctrl.latch[0] & bitmask
                        } else {
                            0
                        };
                        new_val[1] |= if (value & 2) != 0 {
                            self.s.graphics_ctrl.latch[1] & bitmask
                        } else {
                            0
                        };
                        new_val[2] |= if (value & 4) != 0 {
                            self.s.graphics_ctrl.latch[2] & bitmask
                        } else {
                            0
                        };
                        new_val[3] |= if (value & 8) != 0 {
                            self.s.graphics_ctrl.latch[3] & bitmask
                        } else {
                            0
                        };
                    }
                    2 => {
                        // OR
                        new_val[0] |= if (value & 1) != 0 {
                            bitmask
                        } else {
                            self.s.graphics_ctrl.latch[0] & bitmask
                        };
                        new_val[1] |= if (value & 2) != 0 {
                            bitmask
                        } else {
                            self.s.graphics_ctrl.latch[1] & bitmask
                        };
                        new_val[2] |= if (value & 4) != 0 {
                            bitmask
                        } else {
                            self.s.graphics_ctrl.latch[2] & bitmask
                        };
                        new_val[3] |= if (value & 8) != 0 {
                            bitmask
                        } else {
                            self.s.graphics_ctrl.latch[3] & bitmask
                        };
                    }
                    3 => {
                        // XOR
                        new_val[0] |= if (value & 1) != 0 {
                            !self.s.graphics_ctrl.latch[0] & bitmask
                        } else {
                            self.s.graphics_ctrl.latch[0] & bitmask
                        };
                        new_val[1] |= if (value & 2) != 0 {
                            !self.s.graphics_ctrl.latch[1] & bitmask
                        } else {
                            self.s.graphics_ctrl.latch[1] & bitmask
                        };
                        new_val[2] |= if (value & 4) != 0 {
                            !self.s.graphics_ctrl.latch[2] & bitmask
                        } else {
                            self.s.graphics_ctrl.latch[2] & bitmask
                        };
                        new_val[3] |= if (value & 8) != 0 {
                            !self.s.graphics_ctrl.latch[3] & bitmask
                        } else {
                            self.s.graphics_ctrl.latch[3] & bitmask
                        };
                    }
                    _ => {}
                }
            }
            3 => {
                /* write mode 3 */
                let value = if self.s.graphics_ctrl.data_rotate != 0 {
                    value >> self.s.graphics_ctrl.data_rotate
                        | value << (8 - self.s.graphics_ctrl.data_rotate)
                } else {
                    value
                };

                let bitmask: u8 = self.s.graphics_ctrl.bitmask & value;
                let set_reset: u8 = self.s.graphics_ctrl.set_reset;
                new_val[0] = self.s.graphics_ctrl.latch[0] & !bitmask;
                new_val[1] = self.s.graphics_ctrl.latch[1] & !bitmask;
                new_val[2] = self.s.graphics_ctrl.latch[2] & !bitmask;
                new_val[3] = self.s.graphics_ctrl.latch[3] & !bitmask;
                let value = value & bitmask;

                match self.s.graphics_ctrl.raster_op {
                    0 => {
                        // write
                        new_val[0] |= if (set_reset & 1) != 0 { value } else { 0 };
                        new_val[1] |= if (set_reset & 2) != 0 { value } else { 0 };
                        new_val[2] |= if (set_reset & 4) != 0 { value } else { 0 };
                        new_val[3] |= if (set_reset & 8) != 0 { value } else { 0 };
                    }
                    1 => {
                        // AND
                        new_val[0] |= (if (set_reset & 1) != 0 { value } else { 0 })
                            & self.s.graphics_ctrl.latch[0];
                        new_val[1] |= (if (set_reset & 2) != 0 { value } else { 0 })
                            & self.s.graphics_ctrl.latch[1];
                        new_val[2] |= (if (set_reset & 4) != 0 { value } else { 0 })
                            & self.s.graphics_ctrl.latch[2];
                        new_val[3] |= (if (set_reset & 8) != 0 { value } else { 0 })
                            & self.s.graphics_ctrl.latch[3];
                    }
                    2 => {
                        // OR
                        new_val[0] |= (if (set_reset & 1) != 0 { value } else { 0 })
                            | self.s.graphics_ctrl.latch[0];
                        new_val[1] |= (if (set_reset & 2) != 0 { value } else { 0 })
                            | self.s.graphics_ctrl.latch[1];
                        new_val[2] |= (if (set_reset & 4) != 0 { value } else { 0 })
                            | self.s.graphics_ctrl.latch[2];
                        new_val[3] |= (if (set_reset & 8) != 0 { value } else { 0 })
                            | self.s.graphics_ctrl.latch[3];
                    }
                    3 => {
                        // XOR
                        new_val[0] |= (if (set_reset & 1) != 0 { value } else { 0 })
                            ^ self.s.graphics_ctrl.latch[0];
                        new_val[1] |= (if (set_reset & 2) != 0 { value } else { 0 })
                            ^ self.s.graphics_ctrl.latch[1];
                        new_val[2] |= (if (set_reset & 4) != 0 { value } else { 0 })
                            ^ self.s.graphics_ctrl.latch[2];
                        new_val[3] |= (if (set_reset & 8) != 0 { value } else { 0 })
                            ^ self.s.graphics_ctrl.latch[3];
                    }
                    _ => {}
                }
            }
            _ => {
                panic!(
                    "vga_mem_write: write mode {} ?",
                    self.s.graphics_ctrl.write_mode
                );
            }
        }

        if !self.s.sequencer.odd_even_dis {
            let plane = (offset & 1) as u8;
            let mask = sequ_map_mask & (0x05 << plane);
            if mask > 0 {
                if (mask & 0x03) != 0 {
                    let value = new_val[plane as usize];
                    let idx = ((offset & !1u32).wrapping_shl(2) | (plane as u32)) as usize;
                    self.s.memory[idx] = value;
                    self.s.vga_mem_updated |= 1 << plane;
                } else {
                    let value = new_val[plane as usize + 2];
                    let idx = ((offset & !1u32).wrapping_shl(2) | (plane as u32 + 2)) as usize;
                    self.s.memory[idx] = value;
                    self.s.vga_mem_updated |= 4 << plane;
                }
                if self.s.graphics_ctrl.graphics_alpha {
                    if (self.s.crtc.reg[0x17] & 1) == 0 {
                        // MAP13 (CGA 320x200x4
                        if (self.s.crtc.reg[0x17] & 0x40) == 0 {
                            start_addr = start_addr.wrapping_shl(1);
                        }
                        let offset = offset.wrapping_sub(start_addr as u32);
                        let (yc, mut xc) = if offset >= 0x2000 {
                            (
                                (((offset - 0x2000) / (320 / 4)) << 1) + 1,
                                ((offset - 0x2000) % (320 / 4)) << 2,
                            )
                        } else {
                            ((offset / (320 / 4)) << 1, (offset % (320 / 4)) << 2)
                        };
                        if (self.s.graphics_ctrl.shift_reg == 0) || self.s.x_dotclockdiv2 {
                            xc <<= 1;
                        }
                        let x_tileno = xc / X_TILESIZE as u32;
                        let y_tileno = if self.s.y_doublescan {
                            yc / (Y_TILESIZE as u32 / 2)
                        } else {
                            yc / Y_TILESIZE as u32
                        };
                        self.set_tile_updated(x_tileno as u16, y_tileno as u16, true);
                    }
                } else {
                    // Write to text buffer in legacy format (simplifies text update)
                    let mem_mask = TEXT_SNAP_SIZE[self.s.graphics_ctrl.memory_mapping as usize] - 1;
                    self.s.text_buffer[(offset & mem_mask) as usize] = value;
                }
            }
            return;
        }

        if (sequ_map_mask & 0x0f) != 0 {
            self.s.vga_mem_updated |= sequ_map_mask & 0x0f;
            if (sequ_map_mask & 0x01) != 0 {
                let idx = (offset.wrapping_shl(2)) as usize;
                self.s.memory[idx] = new_val[0];
            }
            if (sequ_map_mask & 0x02) != 0 {
                let idx = offset.wrapping_shl(2).wrapping_add(1) as usize;
                self.s.memory[idx] = new_val[1];
            }
            if (sequ_map_mask & 0x04) != 0 {
                let idx = offset.wrapping_shl(2).wrapping_add(2) as usize;
                self.s.memory[idx] = new_val[2];
            }
            if (sequ_map_mask & 0x08) != 0 {
                let idx = offset.wrapping_shl(2).wrapping_add(3) as usize;
                self.s.memory[idx] = new_val[3];
            }

            if self.s.graphics_ctrl.graphics_alpha {
                if (self.s.crtc.reg[0x17] & 1) == 0 {
                    // MAP13 (CGA 320x200x4 / 640x200x2)
                    if (self.s.crtc.reg[0x17] & 0x40) == 0 {
                        start_addr = start_addr.wrapping_shl(1);
                    }
                    let offset = offset.wrapping_sub(start_addr as u32);
                    let (yc, mut xc) = if offset >= 0x2000 {
                        (
                            (((offset - 0x2000) / (320 / 4)) << 1) + 1,
                            ((offset - 0x2000) % (320 / 4)) << 2,
                        )
                    } else {
                        ((offset / (320 / 4)) << 1, (offset % (320 / 4)) << 2)
                    };
                    if (self.s.graphics_ctrl.shift_reg == 0) || self.s.x_dotclockdiv2 {
                        xc <<= 1;
                    }
                    let x_tileno = xc / X_TILESIZE as u32;
                    let y_tileno = if self.s.y_doublescan {
                        yc / (Y_TILESIZE as u32 / 2)
                    } else {
                        yc / Y_TILESIZE as u32
                    };
                    self.set_tile_updated(x_tileno as u16, y_tileno as u16, true);
                } else if self.s.graphics_ctrl.shift_reg == 2 {
                    if self.s.line_offset == 0 {
                        // CRTC offset register 0x13 programmed to 0
                        return;
                    }
                    let v_repeat = self.y_scan_repeat() as u32;
                    if self.s.line_compare < self.s.vertical_display_end {
                        let x_tileno =
                            (offset % self.s.line_offset as u32) * 4 / (X_TILESIZE as u32 / 2);
                        let vram_row = offset / self.s.line_offset as u32;
                        let phys_y0 = (self.s.line_compare as u32)
                            .saturating_add(1)
                            .saturating_add(vram_row.saturating_mul(v_repeat));
                        self.mark_scanline_span_tiles(x_tileno, phys_y0, v_repeat);
                    }
                    if offset >= start_addr as u32 {
                        let offset = offset.wrapping_sub(start_addr as u32);
                        let x_tileno =
                            (offset % self.s.line_offset as u32) * 4 / (X_TILESIZE as u32 / 2);
                        let vram_row = offset / self.s.line_offset as u32;
                        let phys_y0 = vram_row.saturating_mul(v_repeat);
                        self.mark_scanline_span_tiles(x_tileno, phys_y0, v_repeat);
                    }
                } else {
                    if self.s.line_offset > 0 {
                        let v_repeat = self.y_scan_repeat() as u32;
                        if self.s.line_compare < self.s.vertical_display_end {
                            let x_tileno = if self.s.x_dotclockdiv2 {
                                (offset % self.s.line_offset as u32) / (X_TILESIZE as u32 / 16)
                            } else {
                                (offset % self.s.line_offset as u32) / (X_TILESIZE as u32 / 8)
                            };
                            let vram_row = offset / self.s.line_offset as u32;
                            let phys_y0 = (self.s.line_compare as u32)
                                .saturating_add(1)
                                .saturating_add(vram_row.saturating_mul(v_repeat));
                            self.mark_scanline_span_tiles(x_tileno, phys_y0, v_repeat);
                        }
                        if offset >= start_addr as u32 {
                            let offset = offset.wrapping_sub(start_addr as u32);
                            let x_tileno = if self.s.x_dotclockdiv2 {
                                (offset % self.s.line_offset as u32) / (X_TILESIZE as u32 / 16)
                            } else {
                                (offset % self.s.line_offset as u32) / (X_TILESIZE as u32 / 8)
                            };
                            let vram_row = offset / self.s.line_offset as u32;
                            let phys_y0 = vram_row.saturating_mul(v_repeat);
                            self.mark_scanline_span_tiles(x_tileno, phys_y0, v_repeat);
                        }
                    }
                }
            }
        }
    }

    pub fn take_tile_updates(&mut self) -> Vec<TileUpdate> {
        core::mem::take(&mut self.pending_tile_updates)
    }

    pub fn take_text_update_needed(&mut self) -> bool {
        core::mem::replace(&mut self.text_update_needed, false)
    }

    pub fn tick(&mut self, now_usec: u64, cpu_time_usec: Option<u64>) {
        self.s.display_current_usec = now_usec;
        match cpu_time_usec {
            Some(t) => {
                self.s.cpu_time_usec = t;
                self.s.cpu_time_at_tick_usec = t;
                self.s.cpu_time_valid = true;
            }
            None => {
                self.s.cpu_time_valid = false;
            }
        }
    }

    pub fn set_cpu_time_usec(&mut self, usec: u64) {
        self.s.cpu_time_usec = usec;
    }

    pub fn display_usec_interp(&self) -> u64 {
        if self.s.cpu_time_valid {
            self.s.display_current_usec.saturating_add(
                self.s
                    .cpu_time_usec
                    .saturating_sub(self.s.cpu_time_at_tick_usec),
            )
        } else {
            self.s.display_current_usec
        }
    }

    pub fn reset_display_start(&mut self) {
        self.s.display_start_usec = self.s.display_current_usec;
    }

    pub fn text_cursor_address(&self) -> u16 {
        let cursor_loc = ((self.s.crtc.reg[0x0E] as u16) << 8) | (self.s.crtc.reg[0x0F] as u16);
        let mut cursor_address = cursor_loc.wrapping_mul(2);
        let start_address = self.s.crtc.start_addr.wrapping_shl(1);
        let line_offset = self.s.line_offset;
        let vde = self.s.vertical_display_end as u32;
        let msl = self.s.crtc.reg[0x09] & 0x1f;
        let rows = if msl == 0 {
            1
        } else {
            (vde.wrapping_add(1)) / ((msl as u32).wrapping_add(1))
        };
        if cursor_address < start_address
            || cursor_address > start_address.wrapping_add(line_offset.wrapping_mul(rows as u16))
        {
            cursor_address = 0x7fff;
        }
        cursor_address
    }

    pub fn text_mode_layout(&self) -> (usize, usize, usize) {
        let vde = self.s.vertical_display_end as usize;
        let mut msl = (self.s.crtc.reg[0x09] & 0x1f) as usize;
        let mut cols = (self.s.crtc.reg[1] as usize).wrapping_add(1);
        if cols == 1 || msl == 0 {
            cols = 80;
            msl = 15;
        }
        if msl == 1 && vde == 399 {
            msl = 3;
        }
        let rows = (vde + 1) / (msl + 1);
        let stride = if self.s.line_offset >= 2 {
            (self.s.line_offset / 2) as usize
        } else {
            cols
        };
        (cols, stride, rows)
    }

    pub fn resolve_color(&self, dac_regno: u8) -> (u8, u8, u8) {
        let idx = (dac_regno & self.s.pel.mask) as usize;
        let shift = self.s.dac_shift;
        let pel = &self.s.pel.data[idx];
        let r = if shift == 0 {
            pel.red
        } else {
            (pel.red << shift) | (pel.red >> (6 - shift))
        };
        let g = if shift == 0 {
            pel.green
        } else {
            (pel.green << shift) | (pel.green >> (6 - shift))
        };
        let b = if shift == 0 {
            pel.blue
        } else {
            (pel.blue << shift) | (pel.blue >> (6 - shift))
        };
        (r, g, b)
    }

    pub fn resolve_ega_color(&self, attribute: u8) -> u8 {
        let attr = (attribute & 0x0F) & self.s.attribute_ctrl.color_plane_enable;
        let palette_reg_val = self.s.attribute_ctrl.palette_reg[attr as usize];
        let mut dac_regno = if self.s.attribute_ctrl.mode_ctrl.internal_palette_size {
            (palette_reg_val & 0x0f) | (self.s.attribute_ctrl.color_select << 4)
        } else {
            (palette_reg_val & 0x3f) | ((self.s.attribute_ctrl.color_select & 0x0c) << 4)
        };
        dac_regno &= self.s.pel.mask;
        dac_regno
    }

    pub fn blink_cursor(&mut self) {
        self.cs_visible = !self.cs_visible;
        self.cs_counter = self.s.blink_counter;
    }

    pub fn crtc_reg(&self, index: u8) -> u8 {
        if index <= 0x18 {
            self.s.crtc.reg[index as usize]
        } else {
            0
        }
    }

    pub fn crtc_address(&self) -> u8 {
        self.s.crtc.address
    }

    pub fn sequencer_reg(&self, index: u8) -> u8 {
        match index {
            0 => self.s.sequencer.reset1 as u8 | (self.s.sequencer.reset2 as u8) << 1,
            1 => self.s.sequencer.reg1,
            2 => self.s.sequencer.map_mask,
            3 => self.s.sequencer.char_map_select,
            4 => {
                ((self.s.sequencer.extended_mem as u16) << 1
                    | (self.s.sequencer.odd_even_dis as u16) << 2
                    | (self.s.sequencer.chain_four as u16) << 3) as u8
            }
            _ => 0,
        }
    }

    pub fn sequencer_clocking_mode(&self) -> u8 {
        self.s.sequencer.reg1
    }

    pub fn misc_output_clock_select(&self) -> u8 {
        self.s.misc_output.clock_select
    }

    pub fn misc_output_color_emulation(&self) -> bool {
        self.s.misc_output.color_emulation
    }

    pub fn attribute_address(&self) -> u8 {
        self.s.attribute_ctrl.address
    }

    pub fn graphics_ctrl_reg(&mut self, index: u8) -> u8 {
        match index {
            0 => self.s.graphics_ctrl.set_reset,
            1 => self.s.graphics_ctrl.enable_set_reset,
            2 => self.s.graphics_ctrl.color_compare,
            3 => {
                (self.s.graphics_ctrl.raster_op & 0x03) << 3
                    | (self.s.graphics_ctrl.data_rotate & 0x07)
            }
            4 => self.s.graphics_ctrl.read_map_select,
            5 => {
                (self.s.graphics_ctrl.shift_reg & 0x03) << 5
                    | (self.s.graphics_ctrl.odd_even as u8) << 4
                    | ((self.s.graphics_ctrl.read_mode & 0x01) as u8) << 3
                    | (self.s.graphics_ctrl.write_mode & 0x03)
            }
            6 => {
                (self.s.graphics_ctrl.memory_mapping & 0x03) << 2
                    | (self.s.graphics_ctrl.chain_odd_even as u8) << 1
                    | (self.s.graphics_ctrl.graphics_alpha as u8)
            }
            7 => self.s.graphics_ctrl.color_dont_care,
            8 => self.s.graphics_ctrl.bitmask,
            _ => 0,
        }
    }

    pub fn graphics_ctrl_index(&self) -> u8 {
        self.s.graphics_ctrl.index
    }

    pub fn feature_control(&self) -> u8 {
        self.s.feature_control
    }

    pub fn vga_enabled(&self) -> bool {
        self.s.vga_enabled
    }

    /// Returns whether the VGA output is currently enabled for rendering.
    /// Port 0x3C3 (`vga_enabled`) is intentionally not gated here because ISA
    /// cards such as ET4000 use 0x46E8 and clear 0x3C3 during POST (matching
    /// DOSBox-X, 86Box, and MAME).
    pub fn is_display_active(&self) -> bool {
        self.s.attribute_ctrl.video_enabled
            && self.s.sequencer.reset1
            && self.s.sequencer.reset2
            && (self.s.sequencer.reg1 & 0x20) == 0
    }

    pub fn pel_mask(&self) -> u8 {
        self.s.pel.mask
    }

    pub fn pel_state(&self) -> u8 {
        self.s.pel.dac_state
    }

    pub fn pel_write_address(&self) -> u8 {
        self.s.pel.write_data_register
    }

    pub fn pel_read_address(&self) -> u8 {
        self.s.pel.read_data_register
    }

    pub fn pel_data(&self, index: u8, component: u8) -> u8 {
        let idx = index as usize;
        if idx >= self.s.pel.data.len() {
            return 0;
        }
        match component {
            0 => self.s.pel.data[idx].red,
            1 => self.s.pel.data[idx].green,
            2 => self.s.pel.data[idx].blue,
            _ => 0,
        }
    }

    pub fn timing_params_usec(&self) -> VgaCoreTimingParams {
        VgaCoreTimingParams {
            update_interval_usec: self.vga_update_interval,
            update_mode_vsync: self.update_mode_vsync,
            vsync_intervals: self.vtimer_interval,
        }
    }

    pub fn update_start_addr(&mut self) {
        let old = self.s.crtc.start_addr;
        self.s.crtc.start_addr =
            ((self.s.crtc.reg[0x0C] as u16) << 8) | (self.s.crtc.reg[0x0D] as u16);
        if self.s.crtc.start_addr != old {
            if self.s.graphics_ctrl.graphics_alpha {
                self.redraw_area(0, 0, self.s.last_xres, self.s.last_yres);
            } else {
                self.s.vga_mem_updated |= 1;
            }
        }
    }

    pub fn hblank_interval_usec(&self) -> u32 {
        self.s.hbend_usec.saturating_sub(self.s.hbstart_usec)
    }

    pub fn refresh_rate_hz(&self) -> f64 {
        if self.s.vtotal_usec == 0 {
            60.0
        } else {
            1_000_000.0 / self.s.vtotal_usec as f64
        }
    }

    pub fn vblank_start_scanline(&self) -> u16 {
        self.s.crtc.reg[0x10] as u16
            | ((self.s.crtc.reg[0x07] as u16 & 0x04) << 6)
            | ((self.s.crtc.reg[0x07] as u16 & 0x80) << 2)
    }

    pub fn vblank_end_scanline(&self) -> u16 {
        self.s.crtc.reg[0x06] as u16
            | ((self.s.crtc.reg[0x07] as u16 & 0x01) << 8)
            | ((self.s.crtc.reg[0x07] as u16 & 0x20) << 4)
    }

    pub fn hblank_start_char(&self) -> u16 {
        self.s.crtc.reg[0x02] as u16
    }

    pub fn hblank_end_char(&self) -> u16 {
        (self.s.crtc.reg[0x03] as u16 & 0x1f) | ((self.s.crtc.reg[0x05] as u16 & 0x80) >> 2)
    }

    pub fn htotal_usec(&self) -> u32 {
        self.s.htotal_usec
    }

    pub fn vtotal_usec(&self) -> u32 {
        self.s.vtotal_usec
    }

    pub fn take_palette_dirty(&mut self) -> bool {
        core::mem::replace(&mut self.palette_dirty, false)
    }

    pub fn screen_dimensions(&self) -> (u16, u16) {
        (self.s.last_xres, self.s.last_yres)
    }

    pub fn font_dimensions(&self) -> (u8, u8) {
        (self.s.last_fw, self.s.last_fh)
    }

    pub fn is_graphics_mode(&self) -> bool {
        self.s.graphics_ctrl.graphics_alpha || self.s.attribute_ctrl.mode_ctrl.graphics_alpha
    }

    pub fn cursor_visible(&self) -> bool {
        self.cs_visible
    }

    pub fn cursor_shape(&self) -> (u8, u8) {
        (self.s.crtc.reg[0x0A], self.s.crtc.reg[0x0B])
    }

    pub fn text_buffer(&self) -> &[u8] {
        &self.s.text_buffer
    }

    pub fn text_snapshot(&self) -> &[u8] {
        &self.s.text_snapshot
    }

    pub fn request_redraw(&mut self, x0: u16, y0: u16, width: u16, height: u16) {
        self.redraw_area(x0, y0, width, height);
    }

    pub fn charmap(&self) -> &CharMap {
        &self.s.charmap
    }

    pub fn blink_enabled(&self) -> bool {
        self.s.attribute_ctrl.mode_ctrl.blink_intensity
    }

    pub fn latch(&self) -> [u8; 4] {
        self.s.graphics_ctrl.latch
    }

    pub fn start_addr(&self) -> u16 {
        self.s.crtc.start_addr
    }

    pub fn line_compare(&self) -> u16 {
        self.s.line_compare
    }

    fn redraw_area(&mut self, x0: u16, y0: u16, width: u16, height: u16) {
        if width == 0 || height == 0 {
            return;
        }
        self.s.vga_mem_updated |= 0x07;

        if self.s.graphics_ctrl.graphics_alpha {
            // graphics mode
            let xmax = self.s.last_xres;
            let ymax = self.s.last_yres;
            if xmax == 0 || ymax == 0 {
                return;
            }
            let xt0 = x0 / X_TILESIZE;
            let yt0 = y0 / Y_TILESIZE;
            let x1 = (x0 as u32).wrapping_add(width as u32).wrapping_sub(1);
            let y1 = (y0 as u32).wrapping_add(height as u32).wrapping_sub(1);
            let xt1 = if x0 < xmax {
                (x1 as u16) / X_TILESIZE
            } else {
                (xmax - 1) / X_TILESIZE
            };
            let yt1 = if y0 < ymax {
                (y1 as u16) / Y_TILESIZE
            } else {
                (ymax - 1) / Y_TILESIZE
            };
            for yti in yt0..=yt1 {
                for xti in xt0..=xt1 {
                    self.set_tile_updated(xti, yti, true);
                }
            }
        } else {
            // text mode
            let size = TEXT_SNAP_SIZE[self.s.graphics_ctrl.memory_mapping as usize] as usize;
            if self.s.text_snapshot.len() < size {
                self.s.text_snapshot.resize(size, 0);
            } else {
                self.s.text_snapshot[..size].fill(0);
            }
            self.s.text_buffer_update = true;
        }
    }

    fn init_standard_vga(&mut self) {
        self.s.vga_enabled = true;
        self.s.misc_output.color_emulation = true;
        self.s.misc_output.enable_ram = true;
        self.s.misc_output.horiz_sync_pol = true;
        self.s.misc_output.vert_sync_pol = true;
        self.s.feature_control = 0;
        self.s.attribute_ctrl.mode_ctrl.enable_line_graphics = true;
        self.s.line_offset = 80;
        self.s.line_compare = 1023;
        self.s.vertical_display_end = 399;
        self.s.attribute_ctrl.video_enabled = true;
        self.s.attribute_ctrl.color_plane_enable = 0x0f;
        self.s.pel.dac_state = 0x01;
        self.s.pel.mask = 0xff;
        self.s.graphics_ctrl.memory_mapping = 2; // monochrome text mode
        self.s.sequencer.reset1 = true;
        self.s.sequencer.reset2 = true;
        self.s.sequencer.extended_mem = true; // display mem greater than 64K
        self.s.sequencer.odd_even_dis = true; // use sequential addressing mode
        self.s.crtc.max_reg = 0x18;
        self.s.dac_shift = 2;
        self.s.last_bpp = 8;
        self.s.vclk[0] = 25175000;
        self.s.vclk[1] = 28322000;
        self.s.vclk[2] = 25175000;
        self.s.vclk[3] = 28322000;
        self.s.htotal_usec = 31;
        self.s.vtotal_usec = 14268;
        self.s.vrend_usec = 13155;
        self.s.max_xres = 640;
        self.s.max_yres = 480;
        if self.s.text_buffer.is_empty() {
            self.s.text_buffer = vec![0; 0x20000];
        }
        if self.s.text_snapshot.is_empty() {
            self.s.text_snapshot = vec![0; 0x20000];
        }
        let _timing_params = self.init_system_timer();
    }

    fn init_gui(&mut self) {}

    fn init_system_timer(&mut self) -> VgaCoreTimingParams {
        self.update_mode_vsync = true;
        let mut update_interval = self.s.vtotal_usec;
        if update_interval < 8000 || update_interval > 200000 {
            update_interval = 100000;
        }
        // VGA text mode cursor blink frequency 1.875 Hz
        if update_interval < 266666 {
            self.s.blink_counter = 266666 / update_interval;
        } else {
            self.s.blink_counter = 1;
        }
        self.vga_update_interval = update_interval;

        self.vtimer_toggle = 0;
        self.vtimer_interval[0] = self.s.vrend_usec;
        self.vtimer_interval[1] = self.s.vtotal_usec.saturating_sub(self.s.vrend_usec);

        #[cfg(debug_assertions)]
        {
            let mode = if self.update_realtime {
                "realtime"
            } else {
                "standard"
            };
            log::debug!("VSYNC using {} mode", mode);
        }
        VgaCoreTimingParams {
            update_interval_usec: update_interval,
            update_mode_vsync: self.update_mode_vsync,
            vsync_intervals: self.vtimer_interval,
        }
    }

    fn calculate_retrace_timing(&mut self) {
        let (crtcp, vclock) = self.get_crtc_params();
        if vclock == 0 {
            return;
        }
        log::trace!("Using video clock {:.3} MHz", vclock as f32 / 1000000.0);
        let c_width: u32 = if (self.s.sequencer.reg1 & 0x01) == 1 {
            8
        } else {
            9
        };
        let hfreq: f32 = vclock as f32 / (crtcp.htotal as f32 * c_width as f32);
        let f_htotal_usec: f32 = 1000000.0 / hfreq;
        self.s.htotal_usec = f_htotal_usec as u32;
        let hbstart: u32 = self.s.crtc.reg[2] as u32;
        self.s.hbstart_usec =
            ((1000000.0 * hbstart as f32 * c_width as f32) / vclock as f32) as u32;
        let mut hbend: u32 =
            (self.s.crtc.reg[3] as u32 & 0x1f) + ((self.s.crtc.reg[5] as u32 & 0x80) >> 2);
        hbend = hbstart + ((hbend.wrapping_sub(hbstart)) & 0x3f);
        self.s.hbend_usec = ((1000000.0 * hbend as f32 * c_width as f32) / vclock as f32) as u32;

        // Vertical Retrace End is built from the upper bits of Vertical
        // Retrace Start and the lower 4 bits of CRTC reg 0x11.
        let vrstart = crtcp.vrstart as u32;
        let vrend = (vrstart & !0x0f) | (self.s.crtc.reg[17] as u32 & 0x0f);

        let vfreq: f32 = hfreq / crtcp.vtotal as f32;
        self.s.vtotal_usec = (1000000.0 / vfreq) as u32;
        log::trace!(
            "hfreq = {:.1} kHz / vfreq = {:.1} Hz",
            (hfreq / 1000.0),
            vfreq
        );
        if self.s.vtotal_usec < 8000 {
            self.s.vtotal_usec = 14268;
        }

        let vtotal = self.s.vtotal_usec;
        let last_usec = vtotal.saturating_sub(1);
        self.s.vblank_usec = ((f_htotal_usec * crtcp.vbstart as f32) as u32).min(last_usec);
        self.s.vrstart_usec = ((f_htotal_usec * crtcp.vrstart as f32) as u32).min(last_usec);
        self.s.vrend_usec = ((f_htotal_usec * vrend as f32) as u32).min(last_usec);

        // The vertical retrace interval must not be empty. If the computed
        // end is before the start, extend it to the end of the frame so that
        // 0x3DA bit3 can actually be observed.
        if self.s.vrend_usec < self.s.vrstart_usec {
            self.s.vrend_usec = last_usec;
        }
        // Fallback for completely bogus values.
        if self.s.vrend_usec < 7000 {
            self.s.vrend_usec = vtotal.saturating_sub(1113);
        }

        self.vtimer_toggle = 0;
        self.vtimer_interval[0] = self.s.vrend_usec;
        self.vtimer_interval[1] = vtotal.saturating_sub(self.s.vrend_usec);
        if self.update_mode_vsync {
            let mut usec = self.s.vtotal_usec;
            if usec < 8000 || usec > 200000 {
                usec = 100000;
            }
            self.vga_update_interval = usec;
        }
    }

    fn set_tile_updated(&mut self, xtile: u16, ytile: u16, value: bool) {
        if xtile < self.s.num_x_tiles && ytile < self.s.num_y_tiles {
            let index = (xtile + ytile * self.s.num_x_tiles) as usize;
            if index < self.s.vga_tile_updated.len() {
                self.s.vga_tile_updated[index] = value;
            }
        }
    }

    fn get_tile_updated(&self, xtile: u16, ytile: u16) -> bool {
        if xtile < self.s.num_x_tiles && ytile < self.s.num_y_tiles {
            let index: usize = (xtile + ytile * self.s.num_x_tiles) as usize;
            self.s.vga_tile_updated[index]
        } else {
            false
        }
    }

    #[inline]
    fn y_scan_repeat(&self) -> u16 {
        let reg09 = self.s.crtc.reg[0x09];
        let msl = (reg09 & 0x1f) as u16;
        let repeat = msl + 1;
        if (reg09 & 0x80) != 0 {
            repeat << 1
        } else {
            repeat
        }
    }

    #[inline]
    fn mark_scanline_span_tiles(&mut self, x_tileno: u32, phys_y0: u32, v_repeat: u32) {
        let vde = self.s.vertical_display_end as u32;
        if phys_y0 > vde {
            return;
        }
        let phys_y1 = phys_y0.saturating_add(v_repeat - 1).min(vde);
        let yt0 = phys_y0 / Y_TILESIZE as u32;
        let yt1 = phys_y1 / Y_TILESIZE as u32;
        for y_tileno in yt0..=yt1 {
            self.set_tile_updated(x_tileno as u16, y_tileno as u16, true);
        }
    }

    fn determine_screen_dimensions(&mut self) -> (u16, u16) {
        let mut h = (self.s.crtc.reg[1] as u16).wrapping_add(1).wrapping_mul(8);
        let mut v = (self.s.crtc.reg[18] as u16
            | ((self.s.crtc.reg[7] as u16 & 0x02) << 7)
            | ((self.s.crtc.reg[7] as u16 & 0x40) << 3))
            .wrapping_add(1);
        let vb = (self.s.crtc.reg[21] as u16
            | ((self.s.crtc.reg[7] as u16 & 0x08) << 5)
            | ((self.s.crtc.reg[9] as u16 & 0x20) << 4))
            .wrapping_add(1);

        if vb < v {
            v = vb;
        }
        if self.s.x_dotclockdiv2 {
            h <<= 1;
        }
        (h, v)
    }

    fn skip_update(&mut self) -> bool {
        if self.s.sequencer.clear_screen {
            self.s.sequencer.clear_screen = false;
        }
        if !self.s.attribute_ctrl.video_enabled
            || (!self.s.sequencer.reset2 || !self.s.sequencer.reset1)
            || ((self.s.sequencer.reg1 & 0x20) != 0)
        {
            return true;
        }
        if !self.update_mode_vsync {
            let display_usec = self
                .s
                .display_current_usec
                .wrapping_sub(self.s.display_start_usec)
                % self.s.vtotal_usec as u64;
            if display_usec > self.s.vrstart_usec as u64 && display_usec < self.s.vrend_usec as u64
            {
                return true;
            }
        }
        false
    }

    fn get_vga_pixel(&mut self, mut x: u16, y: u16, raddr: u32, lc: u16, bs: bool) -> u8 {
        if self.s.x_dotclockdiv2 {
            x >>= 1;
        }
        if y <= lc || !self.s.attribute_ctrl.mode_ctrl.pixel_panning_compat {
            x += self.s.attribute_ctrl.horiz_pel_panning as u16;
        }
        let bit_no = 7 - (x % 8);
        let byte_offset = (raddr as usize)
            .wrapping_add(x as usize / 8)
            .wrapping_shl(2)
            & self.s.vgamem_mask as usize;
        let vga_mem = &self.s.memory;
        let mut attribute = (((vga_mem[byte_offset] >> bit_no) & 0x01) << 0)
            | (((vga_mem[byte_offset + 1] >> bit_no) & 0x01) << 1)
            | (((vga_mem[byte_offset + 2] >> bit_no) & 0x01) << 2)
            | (((vga_mem[byte_offset + 3] >> bit_no) & 0x01) << 3);

        attribute &= self.s.attribute_ctrl.color_plane_enable;
        if self.s.attribute_ctrl.mode_ctrl.blink_intensity {
            if bs {
                attribute |= 0x08;
            } else {
                attribute ^= 0x08;
            }
        }
        let palette_reg_val = self.s.attribute_ctrl.palette_reg[attribute as usize];
        let mut dac_regno = if self.s.attribute_ctrl.mode_ctrl.internal_palette_size {
            (palette_reg_val & 0x0f) | (self.s.attribute_ctrl.color_select << 4)
        } else {
            (palette_reg_val & 0x3f) | ((self.s.attribute_ctrl.color_select & 0x0c) << 4)
        };
        dac_regno &= self.s.pel.mask;
        dac_regno
    }

    fn get_crtc_params(&self) -> (CrtcParams, u32) {
        let mut vclock = self.s.vclk[self.s.misc_output.clock_select as usize];
        if self.s.x_dotclockdiv2 {
            vclock >>= 1;
        }
        let htotal: u16 = self.s.crtc.reg[0] as u16 + 5;
        let vtotal: u16 = self.s.crtc.reg[6] as u16
            + ((self.s.crtc.reg[7] as u16 & 0x01) << 8)
            + ((self.s.crtc.reg[7] as u16 & 0x20) << 4)
            + 2;
        let vbstart: u16 = self.s.crtc.reg[21] as u16
            + ((self.s.crtc.reg[7] as u16 & 0x08) << 5)
            + ((self.s.crtc.reg[9] as u16 & 0x20) << 4);
        let vrstart: u16 = self.s.crtc.reg[16] as u16
            + ((self.s.crtc.reg[7] as u16 & 0x04) << 6)
            + ((self.s.crtc.reg[7] as u16 & 0x80) << 2);
        (
            CrtcParams {
                htotal,
                vtotal,
                vbstart,
                vrstart,
            },
            vclock,
        )
    }

    fn update_charmap(&mut self) {
        let mut addr: usize = (self.s.charmap_address1 as usize) << 2;
        for i in 0..CHARMAP_SIZE {
            self.s.charmap[i] = self.s.memory[(addr + 2) & self.s.vgamem_mask as usize];
            addr += 4;
        }
        if self.s.charmap_address2 != self.s.charmap_address1 {
            addr = (self.s.charmap_address2 << 2) as usize + 2;
            for i in 0..CHARMAP_SIZE {
                self.s.charmap[i] = self.s.memory[addr & self.s.vgamem_mask as usize];
                addr += 4;
            }
        }
    }
}
