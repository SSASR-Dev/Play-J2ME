use super::*;
use crate::rt::{self, *};

pub static SUN_GLARE_OFFSETS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);

pub fn init_statics() {
    SUN_GLARE_OFFSETS.set(Arr::of(vec![0, 25, 55, 100]));
}
