use super::*;
use crate::rt::{self, *};

pub static u_i_aN: J<i32> = J::new(0);
pub static u_i_aO: J<i32> = J::new(0);
pub static k_i_fk: J<i32> = J::new(0);
pub static u_i_n: J<i32> = J::new(0);
pub static u_i_o: J<i32> = J::new(0);
pub static u_i_p: J<i32> = J::new(0);
pub static u_i_aU: J<i32> = J::new(0);
pub static u_i_aV: J<i32> = J::new(0);

pub fn init_statics() {
    u_i_aN.set(80 * hd::hud_height() / 320);
    u_i_aO.set(hd::hud_height() >> 2);
    k_i_fk.set(168 * device_config::SCREEN_WIDTH.get() / 240);
    u_i_n.set(80 * device_config::SCREEN_WIDTH.get() / 240 + 30 + 31);
    u_i_o.set(100 * device_config::SCREEN_WIDTH.get() / 240);
    u_i_p.set(150 * device_config::SCREEN_HEIGHT.get() / 320 - 10);
    u_i_aU.set(87 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_aV.set(47 * device_config::SCREEN_HEIGHT.get() / 320 + 15);
}

pub fn resize_statics() {
    k_i_fk.set(168 * device_config::SCREEN_WIDTH.get() / 240);
    u_i_n.set(80 * device_config::SCREEN_WIDTH.get() / 240 + 30 + 31);
    u_i_o.set(100 * device_config::SCREEN_WIDTH.get() / 240);
    u_i_p.set(150 * device_config::SCREEN_HEIGHT.get() / 320 - 10);
    u_i_aU.set(87 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_aV.set(47 * device_config::SCREEN_HEIGHT.get() / 320 + 15);
}
