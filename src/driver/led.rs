use embassy_rp::{
    Peri,
    gpio::{Level, Output, Pin},
};

use super::ActiveLevel;

pub struct Led {
    output: Output<'static>,
    on_level: Level,
    off_level: Level,
}

impl Led {
    pub fn new(pin: Peri<'static, impl Pin>, active_level: ActiveLevel) -> Self {
        let (on_level, off_level) = match active_level {
            ActiveLevel::High => (Level::High, Level::Low),
            ActiveLevel::Low => (Level::Low, Level::High),
        };
        Self {
            output: Output::new(pin, off_level),
            on_level,
            off_level,
        }
    }

    pub fn on(&mut self) {
        self.output.set_level(self.on_level);
    }

    pub fn off(&mut self) {
        self.output.set_level(self.off_level);
    }

    pub fn toggle(&mut self) {
        self.output.toggle()
    }
}
