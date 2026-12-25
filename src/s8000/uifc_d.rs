use super::*;
use crate::rt::{self, *};

pub static u_i_a: J<i32> = J::new(0);

pub fn init_statics() {
    u_i_a.set(device_config::SCREEN_WIDTH.get());
}

pub fn resize_statics() {
    u_i_a.set(device_config::SCREEN_WIDTH.get());
}
