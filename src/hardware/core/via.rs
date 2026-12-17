use std::sync::{Arc, atomic::AtomicBool};

use crate::hardware::core::cpu::MemIO;


pub type PinRef = Arc<AtomicBool>;

#[derive(Debug, Clone)]
pub struct VIAPort([PinRef; 8]);

impl VIAPort {
    pub fn new() -> Self {
        Self(std::array::from_fn(|_| PinRef::default()))
    }

    pub fn slice<const N: usize>(&self, start: usize) -> [PinRef; N] {
        // let mut v: Vec<PinRef> = Vec::new();
        // v.clone_from_slice(&self.0.as_slice()[start..(start+N)]);
        // v.as_array().unwrap().clone()

        let x: &[PinRef; N] = &self.0[start..(start+N)].as_array().unwrap();
        x.clone()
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

    fn write_port_b(&mut self, data: u8) {
        todo!()
    }
}

impl MemIO for VIA {
    fn read(&mut self, addr: u16) -> u8 {
        match addr % 16 {
            // 16.. => unreachable!(),
            0 => todo!(),
            1 => todo!(),
            _ => todo!(),
        }
    }

    fn write(&mut self, addr: u16, data: u8) {
        match addr % 16 {
            2 => self.write_port_b(data),
            _ => todo!(),
        }
    }
}