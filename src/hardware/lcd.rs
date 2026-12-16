use crate::hardware::{Peripheral, core::via::PinRef};

pub enum LCDBus {
    Nybl([PinRef; 4]),
    Byte([PinRef; 8])
}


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
    txt: [u8; 40],
    state: LCDState,
    cursor_blink_state: bool,
    index: u8,
    settings: LCDSettings,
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
            txt: [32u8; 40],
            state: LCDState::UNINITIALIZED,
            index: 0,
            cursor_blink_state: false,
            settings: LCDSettings::new(),
        }
    }
}

impl Peripheral for LCD {
    fn tick(&mut self) {
        todo!()
    }
}