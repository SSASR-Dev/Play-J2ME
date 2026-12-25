use super::*;
use crate::rt::{self, *};

pub static k_i_b: J<i32> = J::new(0);
pub static k_i_c: J<i32> = J::new(0);
pub static k_i_d: J<i32> = J::new(0);
pub static k_i_e: J<i32> = J::new(0);
pub static k_i_f: J<i32> = J::new(0);
pub static u_i_g: J<i32> = J::new(0);
pub static u_i_h: J<i32> = J::new(0);
pub static u_i_o: J<i32> = J::new(0);
pub static u_i_p: J<i32> = J::new(0);
pub static u_i_q: J<i32> = J::new(0);
pub static k_i_p: J<i32> = J::new(0);
pub static k_i_q: J<i32> = J::new(0);
pub static k_i_r: J<i32> = J::new(0);
pub static k_i_s: J<i32> = J::new(0);

pub fn init_statics() {
    k_i_b.set(120 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_c.set(110 * device_config::SCREEN_HEIGHT.get() / 320 - 15);
    k_i_d.set(15 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_e.set(225 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_f.set(100 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_g.set(55 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_h.set(140 * device_config::SCREEN_HEIGHT.get() / 320 + 70 - 200);
    u_i_o.set(190 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_p.set(14 * device_config::SCREEN_WIDTH.get() / 240);
    u_i_q.set(5 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_p.set(-616 + device_config::SCREEN_WIDTH.get() / 2);
    k_i_q.set(k_i_p.get() + device_config::SCREEN_WIDTH.get() / 2);
    k_i_r.set(k_i_q.get() + device_config::SCREEN_WIDTH.get() / 2);
    k_i_s.set(k_i_r.get() + device_config::SCREEN_WIDTH.get() / 2);
}

pub fn resize_statics() {
    k_i_b.set(120 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_c.set(110 * device_config::SCREEN_HEIGHT.get() / 320 - 15);
    k_i_d.set(15 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_e.set(225 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_f.set(100 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_g.set(55 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_h.set(140 * device_config::SCREEN_HEIGHT.get() / 320 + 70 - 200);
    u_i_o.set(190 * device_config::SCREEN_HEIGHT.get() / 320);
    u_i_p.set(14 * device_config::SCREEN_WIDTH.get() / 240);
    u_i_q.set(5 * device_config::SCREEN_WIDTH.get() / 240);
    k_i_p.set(-616 + device_config::SCREEN_WIDTH.get() / 2);
    k_i_q.set(k_i_p.get() + device_config::SCREEN_WIDTH.get() / 2);
    k_i_r.set(k_i_q.get() + device_config::SCREEN_WIDTH.get() / 2);
    k_i_s.set(k_i_r.get() + device_config::SCREEN_WIDTH.get() / 2);
}
