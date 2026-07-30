#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_rp::{
    bind_interrupts,
    peripherals::TRNG,
    trng::{Config, InterruptHandler, Trng},
};
use panic_probe as _;

use crate::{
    driver::{ActiveLevel, Led, button::Button},
    game::{simon::Simon, traffic_light::TrafficLight},
};

mod driver;
mod game;
mod random;

bind_interrupts!(struct Irqs {
    TRNG_IRQ => InterruptHandler<TRNG>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let peripherals = embassy_rp::init(Default::default());

    let mut trng = Trng::new(peripherals.TRNG, Irqs, Config::default());
    let seed = trng.blocking_next_u32();

    // let mut game = TrafficLight::new(
    //     Led::new(peripherals.PIN_2, ActiveLevel::High),
    //     Led::new(peripherals.PIN_3, ActiveLevel::High),
    //     Led::new(peripherals.PIN_4, ActiveLevel::High),
    //     Button::new(peripherals.PIN_5, ActiveLevel::Low),
    // );

    let mut game = Simon::new(
        [
            Led::new(peripherals.PIN_2, ActiveLevel::High),
            Led::new(peripherals.PIN_3, ActiveLevel::High),
            Led::new(peripherals.PIN_4, ActiveLevel::High),
            Led::new(peripherals.PIN_5, ActiveLevel::High),
        ],
        [
            Button::new(peripherals.PIN_10, ActiveLevel::Low),
            Button::new(peripherals.PIN_11, ActiveLevel::Low),
            Button::new(peripherals.PIN_12, ActiveLevel::Low),
            Button::new(peripherals.PIN_13, ActiveLevel::Low),
        ],
        Led::new(peripherals.PIN_15, ActiveLevel::High),
        Led::new(peripherals.PIN_14, ActiveLevel::High),
        Button::new(peripherals.PIN_28, ActiveLevel::Low),
        seed,
    );

    game.run().await;
}
