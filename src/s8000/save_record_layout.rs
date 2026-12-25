use super::*;
use crate::rt::{self, *};

pub static NEW_CUP_FLAGS_OFFSET: J<i32> = J::new(0);
pub static VIBRATION_FLAG_OFFSET: J<i32> = J::new(0);
pub static RECORD_SIZE: J<i32> = J::new(0);

pub fn init_statics() {
    NEW_CUP_FLAGS_OFFSET.set(47 + (racing_game::CUP_MEDAL_FLAGS.len() << 2));
    VIBRATION_FLAG_OFFSET.set(NEW_CUP_FLAGS_OFFSET.get() + 4);
    RECORD_SIZE.set(VIBRATION_FLAG_OFFSET.get() + 1);
}
