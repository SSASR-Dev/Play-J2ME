use super::*;
use crate::rt::{self, *};

pub const u_i_h: i32 = 40;
pub const u_i_i: i32 = 1;
pub static u_i_j: J<i32> = J::new(0);
pub static u_i_k: J<i32> = J::new(0);
pub static u_z_b: J<bool> = J::new(false);
pub static u_aab_a: J<Arr<Arr<i8>>> = J::new(Arr::<Arr<i8>>::NULL);
pub static u_ai_a: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_aplayer_a: J<Arr<Player>> = J::new(Arr::<Player>::NULL);
pub static u_ai_b: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_c: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_d: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_e: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_f: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_g: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_h: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_i: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_j: J<Arr<i32>> = J::new(Arr::<i32>::NULL);

pub fn init_statics() {}

#[derive(Default)]
pub struct SoundManager {
    pub x: J<i32>,
    pub y: J<i32>,
    pub draw_flags: J<i32>,
    pub sprite: J<Ref<animated_sprite::AnimatedSprite>>,
    pub u_i_d: J<i32>,
    pub u_i_e: J<i32>,
    pub u_i_f: J<i32>,
    pub u_i_g: J<i32>,
    pub u_z_a: J<bool>,
}

impl SoundManager {
    pub fn alloc() -> Ref<SoundManager> {
        Ref::from(SoundManager::default())
    }
}

pub fn wrap_ring_index(mut var0: i32) -> i32 {
    while var0 >= 7 {
        var0 -= 7;
    }
    while var0 < 0 {
        var0 += 7;
    }
    return var0;
}

pub fn ring_offset(var0: i32, var1: i32) -> i32 {
    return var0 * 7 * 5 + var1 * 5;
}

pub fn enqueue_command(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32, var5: i32) {
    if u_z_b.get() {
        let mut var6: i32 = u_ai_h.at(var0);
        let var7: i32 = u_ai_i.at(var0);
        var6 = wrap_ring_index(var6 + var7);
        for var8 in 0..var7 {
            let mut var9: i32 = wrap_ring_index(var6 - var8 - 1);
            var9 = ring_offset(var0, var9);
            if u_ai_g.at(var9) == var1 && (var1 != 3 && var1 != 1 || u_ai_g.at(var9 + 2) >= var3) {
                u_ai_g.put(var9, 0);
            }
        }
        let var10: i32 = ring_offset(var0, var6);
        u_ai_g.put(var10, var1);
        u_ai_g.put(var10 + 1, var2);
        u_ai_g.put(var10 + 2, var3);
        u_ai_g.put(var10 + 3, var4);
        u_ai_g.put(var10 + 4, var5);
        u_ai_i.inc_at(var0);
    }
}

pub fn enqueue_command_sync(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32, var5: i32) {
    enqueue_command(var0, var1, var2, var3, var4, var5);
}

pub fn dequeue_command(var0: i32, ints: Arr<i32>) {
    ints.put(5, u_ai_i.at(var0));
    if u_ai_i.at(var0) > 0 {
        let var2: i32 = ring_offset(var0, u_ai_h.at(var0));
        arraycopy(&u_ai_g.get(), var2, &ints, 0, 5);
        u_ai_h.get().put(var0, wrap_ring_index(u_ai_h.at(var0) + 1));
        u_ai_i.dec_at(var0);
    }
}

pub fn um_b_246(var0: i32) {
    u_aplayer_a.set(Arr::<Player>::new(u_i_i));
    u_ai_b.set(Arr::<i32>::new(u_i_i));
    u_ai_c.set(Arr::<i32>::new(u_i_i));
    u_ai_d.set(Arr::<i32>::new(u_i_i));
    u_ai_e.set(Arr::<i32>::new(u_i_i));
    u_ai_f.set(Arr::<i32>::new(u_i_i));
    u_ai_g.set(Arr::<i32>::new(35));
    u_ai_h.set(Arr::<i32>::new(u_i_i));
    u_ai_i.set(Arr::<i32>::new(u_i_i));
    u_ai_j.set(Arr::<i32>::new(6));
    for var1 in 0..u_i_i {
        u_ai_b.put(var1, -1);
        u_ai_h.put(var1, 0);
        u_ai_i.put(var1, 0);
    }
    u_i_k.set(hd::sound_count());
    u_aab_a.set(Arr::<Arr<i8>>::new(u_i_k.get()));
    u_ai_a.set(Arr::<i32>::new(u_i_k.get()));
    u_i_j.set(100);
    u_z_b.set(true);
}

pub fn um_a_201(bytes: Arr<i8>, var1: i32, var2: i32, var3: bool) {
    if u_z_b.get() {
        u_aab_a.put(var2, bytes.clone());
        u_ai_a.put(var2, var1);
    }
}

pub fn post_release(var0: i32) {
    enqueue_command_sync(0, 2, -1, -1, -1, -1);
}

pub fn um_a_89(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32) {
    if var1 < 0 {
        return;
    }
    enqueue_command_sync(var0, 3, var1, var4, 100, 1);
}

pub fn um_d_303(var0: i32) {
    {
        let var1: i32 = 4;
        enqueue_command_sync(var0, 4, -1, -1, -1, -1);
    }
}

pub fn um_a_81(var0: i32, var1: i32, var2: i32) {
    if u_ai_d.at(var0) != 2 || u_ai_c.at(var0) >= var2 {
        if u_ai_b.at(var0) != var1 || u_ai_d.at(var0) == 0 {
            release_channel(var0);
            if u_aplayer_a.at(var0).is_null() {
                if u_aab_a.at(var1).is_null() {
                    return;
                }
                u_aplayer_a.get().put(
                    var0,
                    rt::manager_create_player_2(
                        ByteArrayInputStream::new_1(u_aab_a.at(var1)),
                        game_engine::get_mime_type(u_ai_a.at(var1)),
                    ),
                );
            }
            if !u_aplayer_a.at(var0).is_null() {
                u_aplayer_a.at(var0).realize();
                u_aplayer_a.at(var0).prefetch();
                u_ai_d.put(var0, 1);
                u_ai_b.put(var0, var1);
            }
        }
    }
}

pub fn um_e_320(var0: i32) {
    if u_z_b.get() {
        u_i_j.set(100);
    }
}

pub fn um_b_241() {
    um_e_317();
}

pub fn um_e_317() {
    if u_z_b.get() {
        for var0 in 0..u_i_i {
            let mut ints: Arr<i32> = u_ai_j.get();
            dequeue_command(var0, ints.clone());
            if u_ai_j.at(5) > 0 {
                if u_ai_d.at(var0) == 2 {
                    let mut var2: bool = false;
                    if attempt(|| {
                        var2 = um_a_73(var0);
                    })
                    .is_err()
                    {
                        var2 = false;
                    }
                    if !var2 {
                        u_ai_d.put(var0, 1);
                    }
                }
                while u_ai_j.at(5) > 0 {
                    if attempt(|| match u_ai_j.at(0) {
                        1 => {
                            um_a_81(var0, u_ai_j.at(1), u_ai_j.at(2));
                        }
                        2 => {
                            release_channel(var0);
                        }
                        3 => {
                            let var4: i32 = u_ai_j.at(1);
                            let var5: i32 = u_ai_j.at(2);
                            let var6: i32 = u_ai_j.at(4);
                            let var7: i32 = u_ai_j.at(3);
                            let var8: i32 = var6;
                            let var9: i32 = var5;
                            let var10: i32 = var4;
                            let var11: i32 = var0;
                            if !game_engine::IS_PAUSED.get() {
                                um_a_81(var11, var10, var9);
                                if !game_engine::IS_PAUSED.get() && u_ai_d.at(var11) == 1 && !u_aplayer_a.at(var11).is_null() {
                                    if var8 == 0 {
                                        u_aplayer_a.at(var11).set_loop_count(-1);
                                    } else {
                                        u_aplayer_a.at(var11).set_loop_count(var8);
                                    }
                                    u_aplayer_a.at(var11).start();
                                    u_ai_d.put(var11, 2);
                                    u_ai_e.put(var11, var7);
                                    u_ai_f.put(var11, var8);
                                    u_ai_c.put(var11, var9);
                                    u_ai_b.put(var11, var10);
                                }
                            }
                        }
                        4 => {
                            let var12: i32 = var0;
                            if !u_aplayer_a.at(var12).is_null() {
                                u_aplayer_a.at(var12).stop();
                                u_ai_d.put(var12, 1);
                                release_channel(var12);
                            }
                        }
                        5 => {
                            let var13: i32 = var0;
                            if u_ai_d.at(var13) == 2 && !u_aplayer_a.at(var13).is_null() {
                                u_aplayer_a.at(var13).stop();
                                u_ai_d.put(var13, 3);
                            }
                        }
                        6 => {
                            let var14: i32 = var0;
                            if u_ai_d.at(var14) == 3 && !u_aplayer_a.at(var14).is_null() {
                                u_aplayer_a.at(var14).start();
                                u_ai_d.put(var14, 2);
                            }
                        }
                        _ => {}
                    })
                    .is_err()
                    {}
                    ints = u_ai_j.get();
                    dequeue_command(var0, ints.clone());
                }
            }
        }
    }
}

pub fn um_a_73(var0: i32) -> bool {
    if !u_z_b.get() {
        return false;
    } else {
        return if var0 < u_i_i && !u_aplayer_a.at(var0).is_null() { u_aplayer_a.at(var0).get_state() == 400 } else { false };
    }
    unreachable!()
}

pub fn release_channel(var0: i32) {
    if u_z_b.get() {
        if !u_aplayer_a.at(var0).is_null() {
            u_aplayer_a.at(var0).stop();
            u_aplayer_a.at(var0).deallocate();
            u_aplayer_a.at(var0).close();
            u_aplayer_a.put(var0, Player::NULL);
        }
        u_ai_d.put(var0, 0);
        u_ai_b.put(var0, -1);
    }
}

pub fn get_channel_sound_id(var0: i32) -> i32 {
    if !u_z_b.get() {
        return -1;
    } else {
        return if !u_ai_b.get().is_null() { u_ai_b.at(var0) } else { -1 };
    }
    unreachable!()
}

pub fn um_c_277() {
    match attempt(|| {
        for var0 in 0..u_i_i {
            um_d_303(var0);
        }
        um_e_317();
        return Some(());
    }) {
        Ok(Some(v_)) => return,
        Ok(None) => {}
        Err(_) => {}
    }
}

impl Ref<SoundManager> {
    pub fn init_3(&self, mut sprite2: Ref<animated_sprite::AnimatedSprite>, var1: i32, var2: i32) {
        self.reset();
        self.x.set(var1);
        self.y.set(var2);
        sprite2 = sprite2.clone();
        let var3: Ref<SoundManager> = self.clone();
        self.sprite.set(sprite2.clone());
        var3.um_a_78(-1, -1);
    }

    pub fn reset(&self) {
        self.x.set(0);
        self.y.set(0);
        self.u_i_d.set(-1);
        self.u_i_e.set(0);
        self.sprite.set(Ref::<animated_sprite::AnimatedSprite>::NULL);
        self.draw_flags.set(0);
        self.u_i_f.set(0);
        self.u_i_g.set(1);
        self.u_z_a.set(true);
    }

    pub fn um_a_78(&self, var0: i32, var1: i32) {
        if self.u_z_a.get() || var0 != self.u_i_d.get() {
            self.u_i_d.set(var0);
            let mut var2: i32 = 0;
            let var3: Ref<SoundManager> = self.clone();
            if self.u_i_d.get() < 0 {
                let var4: i32 = -1;
            } else {
                let var5: Ref<SoundManager> = var3.clone();
                let var6: i32 = if var3.u_i_d.get() >= 0 { var5.sprite.get().um_a_67(var5.u_i_d.get()) } else { -1 };
                while var2 > var6 {
                    var2 -= var6;
                }
                var3.u_i_e.set(var2);
                var3.u_i_f.set(0);
            }
            self.u_i_g.set(var1 - 1);
            self.u_z_a.set(false);
        }
    }

    pub fn get_frame_duration_ms(&self) -> i32 {
        return if self.u_i_d.get() >= 0 { self.sprite.get().um_a_77(self.u_i_d.get(), self.u_i_e.get()) * u_i_h } else { 0 };
    }

    pub fn is_animation_finished(&self) -> bool {
        if self.u_i_d.get() < 0 {
            return true;
        } else {
            return if self.u_i_g.get() < 0 { false } else { self.u_z_a.get() };
        }
        unreachable!()
    }

    pub fn um_a_63(&self) {
        if self.u_i_d.get() >= 0 {
            if !self.u_z_a.get() {
                self.sprite.get().um_a_164(
                    game_engine::GRAPHICS.get(),
                    self.u_i_d.get(),
                    self.u_i_e.get(),
                    self.x.get(),
                    self.y.get(),
                    0,
                    0,
                    0,
                );
            }
        }
    }

    pub fn um_a_72(&self, mut var0: i32) {
        if !self.u_z_a.get() && self.u_i_d.get() >= 0 {
            var0 = self.get_frame_duration_ms();
            if var0 != 0 {
                while self.u_i_f.get() >= var0 {
                    self.u_i_f.set(self.u_i_f.get() - var0);
                    if self.u_i_e.get() < self.sprite.get().um_a_67(self.u_i_d.get()) - 1 {
                        self.u_i_e.inc();
                    } else {
                        if self.u_i_g.get() == 0 {
                            self.u_z_a.set(true);
                            break;
                        }
                        if self.u_i_g.get() > 0 {
                            self.u_i_g.dec();
                        }
                        self.u_i_e.set(0);
                    }
                    var0 = self.get_frame_duration_ms();
                    if var0 == 0 {
                        break;
                    }
                }
                self.u_i_f.set(self.u_i_f.get() + 50);
            }
        }
    }
}
