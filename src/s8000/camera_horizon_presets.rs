use super::*;
use crate::rt::{self, *};

pub static MODE0_VALUE: J<i32> = J::new(0);
pub static MODE1_VALUE: J<i32> = J::new(0);
pub static MODE2_VALUE: J<i32> = J::new(0);
pub static MODE3_VALUE: J<i32> = J::new(0);

pub fn init_statics() {
    MODE0_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 120 - 50 - 55 + 32);
    MODE1_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 110 - 50 - 55 + 32);
    MODE2_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 100 - 55 + 32);
    MODE3_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 120);
}

pub fn resize_statics() {
    MODE0_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 120 - 50 - 55 + 32);
    MODE1_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 110 - 50 - 55 + 32);
    MODE2_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 100 - 55 + 32);
    MODE3_VALUE.set(device_config::SCREEN_HEIGHT.get() - hd::lift() - 120);
}
