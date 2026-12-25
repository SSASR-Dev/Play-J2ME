use super::*;
use crate::rt::{self, *};

pub static u_i_b: J<i32> = J::new(0);
pub static u_i_d: J<i32> = J::new(0);
pub static u_i_e: J<i32> = J::new(0);

pub fn init_statics() {
    u_i_b.set(device_config::SCREEN_HEIGHT.get() - 60);
    u_i_d.set(230 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_e.set(35 * device_config::SCREEN_HEIGHT.get() / 320);
}

pub fn resize_statics() {
    u_i_b.set(device_config::SCREEN_HEIGHT.get() - 60);
    u_i_d.set(230 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_e.set(35 * device_config::SCREEN_HEIGHT.get() / 320);
}
