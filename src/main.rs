#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use panic_probe as _;

use crate::{
    driver::{ActiveLevel, Led, button::Button},
    game::traffic_light::TrafficLight,
};

mod driver;
mod game;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let peripherals = embassy_rp::init(Default::default());

    let mut game = TrafficLight::new(
        Led::new(peripherals.PIN_2, ActiveLevel::High),
        Led::new(peripherals.PIN_3, ActiveLevel::High),
        Led::new(peripherals.PIN_4, ActiveLevel::High),
        Button::new(peripherals.PIN_5, ActiveLevel::Low),
    );

    game.run().await;
}
