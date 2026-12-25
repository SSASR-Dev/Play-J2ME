use super::*;
use crate::rt::{self, *};

pub static u_i_a: J<i32> = J::new(0);

pub fn init_statics() {
    u_i_a.set(device_config::SPRITE_SCRATCH_BUFFER_SIZE.get() / 240);
}
