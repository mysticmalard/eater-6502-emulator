use std::{ops::Range, sync::{Arc, atomic::AtomicBool}};

use crate::hardware::core::cpu::MemIO;


pub type PinRef = Arc<AtomicBool>;

#[derive(Debug, Clone)]
pub struct VIAPort([PinRef; 8]);

impl VIAPort {
    pub fn new() -> Self {
        let v: Vec<PinRef> = Vec::with_capacity(8);
        Self(v.as_array().unwrap().clone())
    }

    pub fn slice<const n: usize>(&self, start: usize) -> [PinRef; n] {
        let mut v: Vec<PinRef> = Vec::new();
        v.clone_from_slice(&self.0.as_slice()[start..(start+n)]);
        v.as_array().unwrap().clone()
    }

    pub fn nth(&self, n: usize) -> PinRef {
        self.0.as_ref()[n].clone()
    }
}

#[derive(Debug, Clone)]
pub struct VIA {
    ports: [VIAPort; 2]
    /* blah */
}

impl VIA {
    pub fn new() -> Self {
        Self { ports: [VIAPort::new(), VIAPort::new()] }
    }

    pub fn handout(&mut self) -> &[VIAPort; 2] {
        &self.ports
    }
}

impl MemIO for VIA {
    fn read(&mut self, addr: u16) -> u8 {
        todo!()
    }

    fn write(&mut self, addr: u16, data: u8) {
        todo!()
    }
}