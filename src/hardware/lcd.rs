use std::sync::Arc;

use winit::window::Window;

use crate::hardware::{Peripheral, core::via::PinRef};

pub enum LCDBus {
    Nybl([PinRef; 4]),
    Byte([PinRef; 8])
}

const fn map_font(bytes: &'static [u8]) -> [[u8; 5]; 256] {
    let data: [u8; 1280] = * bytes.as_array().expect("Font must be exactly 1280 bytes");
    let x: [[u8; 5]; 256] = * data.as_chunks().0.as_array().unwrap();
    x
}

static FONT_1: [[u8; 5]; 256] = map_font(include_bytes!("atlas1.bin"));

enum LCDState {
    UNINITIALIZED,
    INITIALIZED,
    BUSY,
    MidCommandU4(u8),
}

enum LCDCommand {
    // 0000 0001
    CLEARDISPLAY,
    // 0000 001-
    RETURNHOME,
    // 0000 01DS
    EntryModeSet(bool, bool),
    // 0000 1DCB
    DisplayControl(bool, bool, bool),
    // 0001 SD--
    CursorOrDisplayShift(bool, bool),
    // 001L NF--
    FunctionSet(bool, bool, bool),
    // 01DD DDDD
    SetCGRAMAddress(u8),
    // 1DDD DDDD
    SetDDRAMAddress(u8),
}

pub struct LCDSettings {
    text_direction: bool,
    display_shift: bool,
    display_is_on: bool,
    cursor_or_square: bool,
    cursor_blink: bool,
    cursor_is_shown: bool,
}

impl LCDSettings {
    pub fn new() -> Self {
        Self {
            text_direction: false,
            display_shift: false,
            display_is_on: false,
            cursor_or_square: false,
            cursor_blink: false,
            cursor_is_shown: false,
        }
    }
}

pub struct LCD {
    enable: PinRef,
    register_select: PinRef,
    read_write: PinRef,
    data: LCDBus,
    txt: [u8; 80],
    state: LCDState,
    cursor_blink_state: bool,
    index: u8,
    settings: LCDSettings,
    cgram: [[u8; 5]; 8]
}

const MARGIN: usize = 20;
const P_SIZE: usize = 5;
const I_SPACE: usize = 1;
const E_SPACE: usize = 5;
const X_SIZE: usize = 5;
const Y_SIZE: usize = 8;

const LCD_SIZE: ((u32, u32), f32) = get_aspect_ratio(16, 2);
pub const LCD_WIDTH: u32 = LCD_SIZE.0.0;
pub const LCD_HEIGHT: u32 = LCD_SIZE.0.1;
pub const LCD_ASPECT_RATIO: f32 = LCD_SIZE.1;

struct Color(u8, u8, u8);

const P_COLOR: Color = Color(255, 255, 255);
const BG_COLOR: Color = Color(0, 50, 255);

const fn get_aspect_ratio(chars_x: usize, chars_y: usize) -> ((u32, u32), f32) {
    let char_width =
        (P_SIZE + I_SPACE) * 5 - I_SPACE + E_SPACE;
    let char_height =
        (P_SIZE + I_SPACE) * 8 - I_SPACE + E_SPACE;

    let width = chars_x * char_width - E_SPACE + (2 * MARGIN);
    let height = chars_y * char_height - E_SPACE + (2 * MARGIN);
    ((width as u32, height as u32), width as f32 / height as f32)
}

impl LCD {
    pub fn new(
        enable: PinRef,
        register_select: PinRef,
        read_write: PinRef,
        data: LCDBus
    ) -> Self {
        Self {
            enable,
            register_select,
            read_write,
            data,
            txt: [32u8; 80],
            state: LCDState::UNINITIALIZED,
            index: 0,
            cursor_blink_state: false,
            settings: LCDSettings::new(),
            cgram: [[0; 5]; 8],
        }
    }

    pub fn frame(&mut self) -> LCDFrame {
        LCDFrame {
            text: self.txt,
            display_is_on: self.settings.display_is_on,
            cursor_is_shown: self.settings.cursor_is_shown,
            cursor_blink_state: self.cursor_blink_state,
            cursor_index: self.index as usize,
        }
    }
}

impl Peripheral for LCD {
    fn tick(&mut self) {
        todo!()
    }

    fn try_downcast_as_lcd(&mut self) -> Option<&mut LCD> {
        Some(self)
    }
}

pub struct LCDFrame {
    pub text: [u8; 80],
    pub display_is_on: bool,
    pub cursor_is_shown: bool,
    pub cursor_blink_state: bool,
    pub cursor_index: usize,
}