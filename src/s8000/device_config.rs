use super::*;
use crate::rt::{self, *};

pub static SCREEN_WIDTH: J<i32> = J::new(800);
pub static SCREEN_HEIGHT: J<i32> = J::new(480);
pub const PAUSE_GAP_THRESHOLD_MS: i32 = 3000;
pub const TRANSLUCENT_FILL_TILE_SIZE: i32 = 16;
pub const KEY_SOFT_LEFT: i32 = -6;
pub const KEY_SOFT_RIGHT: i32 = -7;
pub const KEY_FIRE: i32 = -5;
pub const KEY_UP: i32 = -1;
pub const KEY_DOWN: i32 = -2;
pub const KEY_LEFT: i32 = -3;
pub const KEY_RIGHT: i32 = -4;
pub const FIXED_POINT_SHIFT: i32 = 12;
pub const ANGLE_SHIFT: i32 = 11;
pub const READ_SKIP_BUFFER_SIZE: i32 = 256;
pub const MAX_PALETTE_COUNT: i32 = 16;
pub static SPRITE_SCRATCH_BUFFER_SIZE: J<i32> = J::new(0x138e4);
pub const SPRITE_SECONDARY_SCRATCH_BUFFER_SIZE: i32 = 15000;
pub const WRAP_LINES_BUFFER_SIZE: i32 = 100;

pub fn init_statics() {}
