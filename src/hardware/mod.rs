use std::{cell::RefCell, sync::{Arc, Mutex}};

use crate::hardware::{lcd::{LCD, LCDFrame}, renderer::App};

pub mod lcd;
pub mod core;
pub mod renderer;

pub trait Peripheral {
    fn tick(&mut self);

    fn try_downcast_as_lcd(&mut self) -> Option<&mut LCD> {
        None
    }
}

pub struct Hardware {
    cores: Vec<core::cpu::Core>,
    app: App
}

impl Hardware {
    pub fn new(peripherals: Vec<Box<dyn Peripheral>>, cores: Vec<core::cpu::Core>) -> Self {
        // let mut perphs = Vec::with_capacity();

        // for &perph in peripherals {
        //     perphs.push(Arc::new(Mutex::new(perph)));
        // }

        // Self { peripherals: perphs, cores, app }

        Self { cores, app: App::new(peripherals.into_iter().map(|perph| Arc::new(Mutex::new(perph))).collect()) }
    }

    pub fn tick(&mut self) {
        for core in &mut self.cores {
            core.tick();
        }

        for peripheral in self.app.get_peripherals() {
            let Ok(mut peripheral) = peripheral.lock() else {
                eprintln!("Skipping a poisoned peripheral mutex");
                continue;
            };

            peripheral.tick();
        }
    }

    pub fn get_app(&mut self) -> &mut App {
        &mut self.app
    }
}