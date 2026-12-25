use super::*;
use crate::rt::{self, *};

pub static u_i_e: J<i32> = J::new(0);
pub static u_i_f: J<i32> = J::new(0);
pub static k_i_h: J<i32> = J::new(0);
pub static k_i_i: J<i32> = J::new(0);
pub static k_i_j: J<i32> = J::new(0);
pub static k_i_k: J<i32> = J::new(0);
pub static LOSE_PICTURE_X: J<i32> = J::new(0);
pub static LOSE_PICTURE_Y: J<i32> = J::new(0);

pub fn init_statics() {
    u_i_e.set(racing_game::milli_to_fixed(200));
    u_i_f.set(racing_game::milli_to_fixed(4000));
    k_i_h.set(120 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_i.set(170 * device_config::SCREEN_HEIGHT.get() / 320);
    k_i_j.set(device_config::SCREEN_WIDTH.get() >> 1);
    k_i_k.set(device_config::SCREEN_HEIGHT.get() >> 1);
    LOSE_PICTURE_X.set(device_config::SCREEN_WIDTH.get() >> 1);
    LOSE_PICTURE_Y.set(device_config::SCREEN_HEIGHT.get() >> 1);
}

pub fn resize_statics() {
    k_i_h.set(120 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_i.set(170 * device_config::SCREEN_HEIGHT.get() / 320);
    k_i_j.set(device_config::SCREEN_WIDTH.get() >> 1);
    k_i_k.set(device_config::SCREEN_HEIGHT.get() >> 1);
    LOSE_PICTURE_X.set(device_config::SCREEN_WIDTH.get() >> 1);
    LOSE_PICTURE_Y.set(device_config::SCREEN_HEIGHT.get() >> 1);
}
