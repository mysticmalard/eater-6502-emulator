use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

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

    pub fn write(&self, mut data: u8, mut mask: u8) {
        for pin in self.0.iter() {
            if mask & 1 != 0 {
                let bit = data & 1 != 0;
                data >>= 1;
                pin.store(bit, Ordering::Release);
            }
            mask >>= 1;
        }
    }

    pub fn read(&self) -> u8 {
        let mut data = 0;

        for (i, pin) in self.0.iter().enumerate() {
            let x = pin.load(Ordering::Acquire) as u8;
            data |= x << i;
        }

        data
    }
}

#[derive(Debug, Clone)]
pub struct VIA {
    ports: [VIAPort; 2],
    ddr: [u8; 2],
    /* blah */
}

impl VIA {
    pub fn new() -> Self {
        Self { ports: [VIAPort::new(), VIAPort::new()], ddr: [0, 0] }
    }

    pub fn handout(&mut self) -> &[VIAPort; 2] {
        &self.ports
    }
}

impl MemIO for VIA {
    fn read(&mut self, addr: u16) -> u8 {
        match addr % 16 {
            i @ (0 | 1) => self.ports[i as usize].read(),
            i @ (2 | 3) => self.ddr[(i-2) as usize],
            _ => todo!()
        }
    }

    fn write(&mut self, addr: u16, data: u8) {
        match addr % 16 {
            i @ (0 | 1) => self.ports[i as usize].write(data, self.ddr[i as usize]),
            i @ (2 | 3) => { self.ddr[(i-2) as usize] = data },
            _ => todo!(),
        }
    }
}