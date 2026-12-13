use crate::hardware::{Peripheral, core::via::PinRef};

pub enum LCDBus {
    Nybl([PinRef; 4]),
    Byte([PinRef; 8])
}

pub struct LCD {
    enable: PinRef,
    register_select: PinRef,
    read_write: PinRef,
    data: LCDBus,
    txt: [u8; 40]
}

impl LCD {
    pub fn new(
        enable: PinRef,
        register_select: PinRef,
        read_write: PinRef,
        data: LCDBus
    ) -> Self {
        Self { enable, register_select, read_write, data, txt: [0u8; 40] }
    }
}

impl Peripheral for LCD {
    fn tick(&mut self) {
        todo!()
    }
}