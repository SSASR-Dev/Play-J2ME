use super::*;
use crate::rt::{self, *};

pub static k_i_a: J<i32> = J::new(0);
pub static k_i_b: J<i32> = J::new(0);
pub static k_i_c: J<i32> = J::new(0);

pub fn init_statics() {
    k_i_a.set(device_config::SCREEN_WIDTH.get());
    k_i_b.set(device_config::SCREEN_WIDTH.get() >> 1);
    k_i_c.set(device_config::SCREEN_WIDTH.get() >> 1);
}

pub fn resize_statics() {
    k_i_a.set(device_config::SCREEN_WIDTH.get());
    k_i_b.set(device_config::SCREEN_WIDTH.get() >> 1);
    k_i_c.set(device_config::SCREEN_WIDTH.get() >> 1);
}
