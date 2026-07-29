use embassy_time::{Duration, Timer};

use crate::driver::{Led, button::Button};

pub enum TrafficLightState {
    Off,
    Red,
    Orange,
    Green,
}

pub struct TrafficLight {
    red_led: Led,
    orange_led: Led,
    green_led: Led,
    pedestrian_button: Button,
}

impl TrafficLight {
    pub fn new(red_led: Led, orange_led: Led, green_led: Led, pedestrian_button: Button) -> Self {
        let mut traffic_light = Self {
            red_led,
            orange_led,
            green_led,
            pedestrian_button,
        };
        traffic_light.set_state(TrafficLightState::Off);

        traffic_light
    }

    pub fn set_state(&mut self, state: TrafficLightState) {
        match state {
            TrafficLightState::Off => {
                self.red_led.off();
                self.orange_led.off();
                self.green_led.off();
            }
            TrafficLightState::Red => {
                self.red_led.on();
                self.orange_led.off();
                self.green_led.off();
            }
            TrafficLightState::Orange => {
                self.red_led.off();
                self.orange_led.on();
                self.green_led.off();
            }
            TrafficLightState::Green => {
                self.red_led.off();
                self.orange_led.off();
                self.green_led.on();
            }
        }
    }

    pub async fn run(&mut self) {
        loop {
            // Commencer avec le feu vert
            self.set_state(TrafficLightState::Green);

            // Attendre que le bouton soit pressé
            self.pedestrian_button.wait_for_press().await;
            self.pedestrian_button.wait_for_release().await;

            // Le temps de voir le feu vert avant de passer au feu orange
            Timer::after(Duration::from_secs(1)).await;

            // Activer le feu rouge progressivement
            self.set_state(TrafficLightState::Orange);
            Timer::after(Duration::from_secs(1)).await;
            self.set_state(TrafficLightState::Red);
            Timer::after(Duration::from_secs(5)).await;
        }
    }
}
