use super::*;
use crate::rt::{self, *};

pub fn init_statics() {}

#[derive(Default)]
pub struct SpriteAnimator {
    pub sprite_id: J<i32>,
    pub animation_id: J<i32>,
    pub use_second_bank: J<bool>,
    pub palette_index: J<i32>,
    pub maybe_draw_flag: J<bool>,
    pub fade: J<i32>,
    pub elapsed_time: J<i32>,
    pub duration: J<i32>,
    pub loop_count: J<i32>,
    pub loops_left: J<i32>,
    pub is_stopped: J<bool>,
}

impl SpriteAnimator {
    pub fn alloc() -> Ref<SpriteAnimator> {
        Ref::from(SpriteAnimator::default())
    }
}

impl Ref<SpriteAnimator> {
    pub fn init(&self, var0: bool) {
        self.is_stopped.set(true);
        self.sprite_id.set(-1);
        self.animation_id.set(-1);
        self.palette_index.set(0);
        self.maybe_draw_flag.set(false);
        self.fade.set(-1);
        self.elapsed_time.set(0);
        self.duration.set(0);
        self.loops_left.set(0);
        self.use_second_bank.set(false);
    }

    pub fn init_5(&self, var0: i32, var1: i32, var2: i32, var3: i32, var4: bool) {
        self.is_stopped.set(false);
        self.sprite_id.set(53);
        self.animation_id.set(0);
        self.palette_index.set(0);
        self.maybe_draw_flag.set(false);
        self.fade.set(-1);
        self.elapsed_time.set(0);
        self.duration.set(var2);
        self.loop_count.set(1);
        if self.loop_count.get() == 0 {
            self.loop_count.set(1);
        }
        self.loops_left.set(self.loop_count.get());
        self.use_second_bank.set(false);
    }

    pub fn um_a_85(&self, var0: i32, var1: i32, var2: i32, var3: i32) {
        self.is_stopped.set(false);
        self.sprite_id.set(var0);
        self.animation_id.set(var1);
        self.elapsed_time.set(0);
        self.duration.set(var2);
        self.loop_count.set(var3);
        if self.loop_count.get() == 0 {
            self.loop_count.set(1);
        }
        self.loops_left.set(self.loop_count.get());
    }

    pub fn um_a_72(&self, var0: i32) {
        if !self.is_stopped.get() {
            self.elapsed_time.set(self.elapsed_time.get() + var0);
            if self.elapsed_time.get() > self.duration.get() && self.loops_left.get() > 1 {
                self.elapsed_time.set(self.elapsed_time.get() - self.duration.get());
                self.loops_left.dec();
                return;
            }
            if self.elapsed_time.get() > self.duration.get() && self.loops_left.get() == 1 {
                self.um_a_63();
                return;
            }
            if self.elapsed_time.get() > self.duration.get() && self.loops_left.get() == -1 {
                self.elapsed_time.set(self.elapsed_time.get() - self.duration.get());
            }
        }
    }

    pub fn um_b_254(&self, mut var0: i32, mut var1: i32, mut var2: i32, mut var3: i32) {
        let var4: bool = false;
        var3 = var3;
        var2 = var2;
        var1 = var1;
        var0 = var0;
        let var5: i32 = 255;
        let var6: bool = false;
        var3 = var3;
        var2 = var2;
        var1 = var1;
        var0 = var0;
        if !self.is_stopped.get() {
            kcls_v::km_a_162(0, false, self.fade.get());
            kcls_v::km_a_129(
                self.sprite_id.get(),
                self.animation_id.get(),
                var2,
                var0,
                var1,
                var3,
                self.elapsed_time.get(),
                self.duration.get(),
                self.use_second_bank.get(),
                var6,
            );
            kcls_v::km_b_407();
        }
    }

    pub fn um_a_63(&self) {
        self.is_stopped.set(true);
        self.elapsed_time.set(0);
    }

    pub fn um_b_241(&self) {
        self.is_stopped.set(false);
        self.elapsed_time.set(0);
        self.loops_left.set(self.loop_count.get());
    }
}
