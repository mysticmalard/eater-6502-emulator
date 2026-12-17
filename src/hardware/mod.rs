use std::{cell::RefCell, sync::Arc};

pub mod lcd;
pub mod core;

pub trait Peripheral {
    fn tick(&mut self);
}

type Peripherals = Vec<Arc<RefCell<Box<dyn Peripheral>>>>;

pub struct Hardware {
    peripherals: Peripherals,
    cores: Vec<core::cpu::Core>
}

impl Hardware {
    pub fn new<const LEN: usize>(peripherals: [Box<dyn Peripheral>; LEN], cores: Vec<core::cpu::Core>) -> Self {
        let mut perphs = Vec::with_capacity(LEN);

        for perph in peripherals {
            perphs.push(Arc::new(RefCell::new(perph)));
        }

        Self { peripherals: perphs, cores }
    }

    pub fn tick(&mut self) {
        for core in &mut self.cores {
            core.tick();
        }
        for peripheral in &mut self.peripherals {
            peripheral.borrow_mut().tick();
        }
    }
}