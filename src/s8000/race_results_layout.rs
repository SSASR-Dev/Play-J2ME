use super::*;
use crate::rt::{self, *};

pub static FIRST_ROW_Y: J<i32> = J::new(0);

pub fn init_statics() {
    FIRST_ROW_Y.set(35 * hd::hud_width() / 240);
}
