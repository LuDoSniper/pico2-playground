use embassy_rp::{
    Peri,
    gpio::{Input, Level, Pin, Pull},
};
use embassy_time::{Duration, Timer};

use crate::driver::ActiveLevel;

pub struct Button {
    input: Input<'static>,
    pressed_level: Level,
}

impl Button {
    pub fn new(pin: Peri<'static, impl Pin>, active_level: ActiveLevel) -> Self {
        let pull: Pull;
        let pressed_level: Level;

        match active_level {
            ActiveLevel::High => {
                pull = Pull::Down;
                pressed_level = Level::High;
            }
            ActiveLevel::Low => {
                pull = Pull::Up;
                pressed_level = Level::Low;
            }
        };

        Self {
            input: Input::new(pin, pull),
            pressed_level,
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.input.get_level() == self.pressed_level
    }

    pub async fn wait_for_press(&mut self) {
        match self.pressed_level {
            Level::High => self.input.wait_for_high().await,
            Level::Low => self.input.wait_for_low().await,
        }
    }

    pub async fn wait_for_release(&mut self) {
        match self.pressed_level {
            Level::High => self.input.wait_for_low().await,
            Level::Low => self.input.wait_for_high().await,
        }
    }
}
