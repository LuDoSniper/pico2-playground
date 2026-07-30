use embassy_futures::select::{Either, Either4, select, select4};
use embassy_time::{Duration, Timer};

use crate::{
    driver::{Led, button::Button},
    random::RandomGenerator,
};

const MAX_SEQUENCE_LEN: usize = 10;

pub struct Simon {
    leds: [Led; 4],
    buttons: [Button; 4],
    error_led: Led,
    success_led: Led,
    start_button: Button,
    sequence: [usize; MAX_SEQUENCE_LEN],
    sequence_len: usize,
    rng: RandomGenerator,
}

impl Simon {
    pub fn new(
        leds: [Led; 4],
        buttons: [Button; 4],
        error_led: Led,
        success_led: Led,
        start_button: Button,
        seed: u32,
    ) -> Self {
        Self {
            leds,
            buttons,
            error_led,
            success_led,
            start_button,
            sequence: [0; MAX_SEQUENCE_LEN],
            sequence_len: 0,
            rng: RandomGenerator::new(seed),
        }
    }

    async fn flash_led(&mut self, index: usize, duration: Duration) {
        self.leds[index].on();
        Timer::after(duration).await;
        self.leds[index].off();
    }

    async fn show_sequence(&mut self) {
        for i in 0..self.sequence_len {
            let index = self.sequence[i];

            self.flash_led(index, Duration::from_millis(500)).await;
            Timer::after(Duration::from_millis(250)).await;
        }
    }

    async fn wait_button(&mut self) -> usize {
        let [b0, b1, b2, b3] = &mut self.buttons;
        let index = match select4(
            b0.wait_for_press(),
            b1.wait_for_press(),
            b2.wait_for_press(),
            b3.wait_for_press(),
        )
        .await
        {
            Either4::First(_) => 0,
            Either4::Second(_) => 1,
            Either4::Third(_) => 2,
            Either4::Fourth(_) => 3,
        };

        self.leds[index].on();
        self.buttons[index].wait_for_release().await;
        self.leds[index].off();

        index
    }

    async fn check_sequence(&mut self) -> bool {
        for i in 0..self.sequence_len {
            let expected = self.sequence[i];

            let pressed = self.wait_button().await;
            if pressed != expected {
                return false;
            }
        }
        true
    }

    fn push_to_sequence(&mut self, value: usize) -> bool {
        if self.sequence_len < MAX_SEQUENCE_LEN {
            self.sequence[self.sequence_len] = value;
            self.sequence_len += 1;
            true
        } else {
            false
        }
    }

    pub async fn run(&mut self) {
        loop {
            self.wait_for_start().await;

            self.reset();

            loop {
                let color = self.next_color();
                if !self.push_to_sequence(color) {
                    self.victory().await;
                    break;
                }
                self.show_sequence().await;

                if !self.check_sequence().await {
                    self.error().await;
                    break;
                }

                self.success().await;
            }
        }
    }

    fn reset(&mut self) {
        self.sequence_len = 0;
    }

    async fn success(&mut self) {
        self.success_led.on();
        Timer::after(Duration::from_secs(1)).await;
        self.success_led.off();
    }

    async fn error(&mut self) {
        self.error_led.on();

        for _ in 0..3 {
            self.all_game_leds_on();
            Timer::after(Duration::from_millis(150)).await;

            self.all_game_leds_off();
            Timer::after(Duration::from_millis(150)).await;
        }

        self.error_led.off();
    }

    fn next_color(&mut self) -> usize {
        self.rng.next_range(0..4) as usize
    }

    async fn victory(&mut self) {
        self.success_led.on();

        for _ in 0..3 {
            for index in 0..4 {
                self.flash_led(index, Duration::from_millis(100)).await;
            }
        }

        for _ in 0..3 {
            self.flash_all_game_leds(Duration::from_millis(200)).await;
        }

        self.success_led.off();
        self.all_game_leds_off();

        Timer::after(Duration::from_millis(500)).await;
    }

    fn all_game_leds_on(&mut self) {
        for led in &mut self.leds {
            led.on();
        }
    }

    fn all_game_leds_off(&mut self) {
        for led in &mut self.leds {
            led.off();
        }
    }

    async fn flash_all_game_leds(&mut self, duration: Duration) {
        self.all_game_leds_on();
        Timer::after(duration).await;

        self.all_game_leds_off();
        Timer::after(duration).await;
    }

    async fn wait_for_start(&mut self) {
        let mut index = 0;

        // Animation jusqu'à l'appui sur Start
        loop {
            self.all_game_leds_off();
            self.leds[index].on();

            match select(
                self.start_button.wait_for_press(),
                Timer::after(Duration::from_millis(120)),
            )
            .await
            {
                Either::First(_) => {
                    // Petit anti-rebond
                    Timer::after(Duration::from_millis(25)).await;

                    if self.start_button.is_pressed() {
                        break;
                    }
                }

                Either::Second(_) => {
                    index = (index + 1) % self.leds.len();
                }
            }
        }

        // Le bouton est maintenu :
        // on continue l'animation jusqu'à son relâchement.
        loop {
            self.all_game_leds_off();
            self.leds[index].on();

            match select(
                self.start_button.wait_for_release(),
                Timer::after(Duration::from_millis(120)),
            )
            .await
            {
                Either::First(_) => {
                    // Petit anti-rebond sur le relâchement
                    Timer::after(Duration::from_millis(25)).await;

                    if !self.start_button.is_pressed() {
                        break;
                    }
                }

                Either::Second(_) => {
                    index = (index + 1) % self.leds.len();
                }
            }
        }

        self.all_game_leds_off();
    }
}
