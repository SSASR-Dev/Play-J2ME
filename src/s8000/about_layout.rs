use super::*;
use crate::rt::{self, *};

pub static TEXT_AREA_HEIGHT: J<i32> = J::new(0);

pub fn init_statics() {
    TEXT_AREA_HEIGHT.set(device_config::SCREEN_HEIGHT.get() - 160);
}

pub fn resize_statics() {
    TEXT_AREA_HEIGHT.set(device_config::SCREEN_HEIGHT.get() - 160);
}
