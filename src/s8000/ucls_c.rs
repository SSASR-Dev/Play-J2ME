use super::*;
use crate::rt::{self, *};

pub static u_z_b: J<bool> = J::new(false);
pub static u_hashtable_a: J<Hashtable> = J::new(Hashtable::NULL);
pub static u_i_c: J<i32> = J::new(0);
pub static u_z_c: J<bool> = J::new(false);
pub static u_i_d: J<i32> = J::new(0);

pub fn init_statics() {}

#[derive(Default)]
pub struct UCls_c {
    pub u_i_a: J<i32>,
    pub u_ai_a: J<Arr<i32>>,
    pub u_ab_a: J<Arr<i8>>,
    pub u_aai_a: J<Arr<Arr<i32>>>,
    pub u_aaimage_a: J<Arr<Arr<Image>>>,
    pub u_as_a: J<Arr<i16>>,
    pub u_as_b: J<Arr<i16>>,
    pub u_i_b: J<i32>,
    pub u_z_a: J<bool>,
}

impl UCls_c {
    pub fn alloc() -> Ref<UCls_c> {
        Ref::from(UCls_c::default())
    }
}

pub fn um_a_188(var0: bool) {
    if !u_hashtable_a.get().is_null() {
        um_a_138(Integer::NULL, 3);
    } else {
        u_hashtable_a.set(Hashtable::new_0());
        u_z_b.set(false);
    }
}

pub fn um_a_139(var0: Integer, var1: Ref<UCls_c>) {
    if u_hashtable_a.get().is_null() {
        um_a_138(Integer::NULL, 0);
    } else if var1.is_null() {
        um_a_138(var0.clone(), 1);
    } else {
        if !u_hashtable_a.get().put(var0.clone(), var1.clone()).is_null() {
            um_a_138(var0.clone(), 2);
        }
    }
}

pub fn um_a_136(var0: Integer) -> Ref<UCls_c> {
    if u_hashtable_a.get().is_null() {
        um_a_138(Integer::NULL, 0);
        return Ref::<UCls_c>::NULL;
    } else {
        return u_hashtable_a.get().get(var0.clone().into()).cast::<Ref<UCls_c>>();
    }
    unreachable!()
}

pub fn um_b_265(var0: Integer) -> Ref<UCls_c> {
    if u_hashtable_a.get().is_null() {
        um_a_138(Integer::NULL, 0);
        return Ref::<UCls_c>::NULL;
    } else {
        return u_hashtable_a.get().remove(var0.clone().into()).cast::<Ref<UCls_c>>();
    }
    unreachable!()
}

pub fn um_a_110(mut var0: i32, var1: i32, var2: bool, var3: bool) -> Integer {
    var0 = (var0 << 10) + var1 + ((if var2 { 1 } else { 0 }) << 30) + ((if var3 { 1 } else { 0 }) << 31);
    return Integer::new_1(var0);
}

pub fn um_a_138(var0: Integer, var1: i32) {
    if !var0.is_null() {}
}

pub fn um_a_132(var0: Ref<UCls_c>, var1: i32, var2: i32, param3: bool) -> i32 {
    let mut var3: i32 = if param3 { 1 } else { 0 };
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    if var3 != 0 {
        sprite = racing_game::u_aol_b.at(var1);
    } else {
        sprite = racing_game::MENU_SPRITES.at(var1);
    }
    if var0.u_aai_a.get().is_null() {
        var0.u_aai_a.set(Arr::<Arr<i32>>::new(sprite.palette_count.get()));
    }
    var3 = 0;
    if var2 >= 0 && var2 < var0.u_aai_a.len() && var0.u_aai_a.at(var2).is_null() {
        if var0.u_aai_a.at(var2).is_null() {
            var0.u_aai_a.put(var2, Arr::<i32>::new(sprite.palettes.at(var2).len()));
            arraycopy(&sprite.palettes.at(var2), 0, &var0.u_aai_a.at(var2), 0, sprite.palettes.at(var2).len());
        }
        {
            let mut var5: i32 = 0;
            while var5 < sprite.palettes.at(var2).len() {
                if sprite.palettes.at(var2).at(var5) & -16777216 == 0 {
                    var3 = var5;
                    break;
                }
                var5 += 1;
            }
        }
    }
    return var3;
}

pub fn um_b_261(var0: i32, var1: i32, ints: Arr<i32>, var3: bool, var4: bool) {
    let mut var5: Ref<UCls_c> = Ref::<UCls_c>::NULL;
    if ({
        var5 = um_a_136(um_a_110(var0, var1, false, var3));
        var5.clone()
    })
    .is_null()
    {
        ({
            var5 = {
                let o_ = UCls_c::alloc();
                o_.init(var4);
                o_
            };
            var5.clone()
        })
        .u_i_a
        .set(-1);
    }
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    if var3 {
        sprite = racing_game::u_aol_b.at(var0);
    } else {
        sprite = racing_game::MENU_SPRITES.at(var0);
    }
    let mut var7: i32 = 0;
    if !sprite.u_ab_g.get().is_null() {
        if ints.is_null() {
            {
                let mut var8: i32 = 0;
                while var8 < sprite.palette_count.get() {
                    var7 = um_a_132(var5.clone(), var0, var8, var3);
                    var8 += 1;
                }
            }
        } else {
            for var9 in 0..ints.len() {
                var7 = um_a_132(var5.clone(), var0, ints.at(var9), var3);
            }
        }
    }
    let mut var10: i32 = 0;
    let mut ints2: Arr<i32> = Arr::<i32>::new(4);
    sprite.um_a_211(ints2.clone(), var1, 0, 0, 0);
    let var12: i32 = ints2.at(0);
    let var13: i32 = ints2.at(1);
    let var14: i32 = ints2.at(2) - ints2.at(0);
    let var15: i32 = ints2.at(3) - ints2.at(1);
    ints2 = Arr::<i32>::new(var14 * var15);
    for var16 in 0..ints2.len() {
        ints2.put(var16, var7);
    }
    let var17: i32 = sprite.u_ab_c.at(var1) as i32;
    let mut var18: i32 = sprite.u_as_c.at(var1) as i32;
    for var19 in 0..var17 {
        let mut var20: i32 = sprite.u_ab_d.at(var18) as i32 & 255;
        if sprite.u_ab_h.at(var20) as i32 == 0 {
            let var21: i32 = sprite.u_as_d.at(var18) as i32 - var12;
            let var22: i32 = sprite.u_as_e.at(var18) as i32 - var13;
            let mut var23: i32 = sprite.u_ab_e.at(var18) as i32;
            let mut var24: i32 = 0;
            let mut var25: i32 = 0;
            var24 = sprite.u_as_a.at(var20) as i32;
            var25 = sprite.u_as_b.at(var20) as i32;
            let var26: bool = var23 & 1 != 0;
            let mut var27: i32 = var23 & 2;
            if !sprite.u_ab_g.get().is_null() {
                var23 = var20;
                let sprite2: Ref<animated_sprite::AnimatedSprite> = sprite.clone();
                let mut var29: i32 = var23;
                var10 = sprite.u_ai_b.at(var29);
                var29 = sprite2.um_b_243(var23);
                var23 = sprite2.um_c_279(var23);
                let bytes: Arr<i8> = sprite2.u_ab_g.get();
                let mut var31: i32 = 0;
                let mut var32: i32 = 0;
                if ({
                    var32 = var29 * var23;
                    var32
                }) > racing_game::u_ai_r.len()
                {}
                let ints3: Arr<i32> = racing_game::u_ai_r.get();
                if sprite2.u_s_a.get() as i32 == 25840 {
                    while var31 < var32 {
                        let var34: i32 = ({
                            var29 = bytes.at(post_inc(&mut var10)) as i32 & 255;
                            var29
                        }) & sprite2.u_i_e.get();
                        var29 >>= sprite2.u_i_f.get();
                        while post_dec(&mut var29) >= 0 {
                            ints3.put(post_inc(&mut var31), var34);
                        }
                    }
                } else if sprite2.u_s_a.get() as i32 == 10225 {
                    while var31 < var32 {
                        if ({
                            var29 = bytes.at(post_inc(&mut var10)) as i32 & 255;
                            var29
                        }) > 127
                        {
                            let var35: i32 = bytes.at(post_inc(&mut var10)) as i32 & 255;
                            var29 -= 128;
                            while post_dec(&mut var29) > 0 {
                                ints3.put(post_inc(&mut var31), var35);
                            }
                        } else {
                            ints3.put(post_inc(&mut var31), var29);
                        }
                    }
                } else if sprite2.u_s_a.get() as i32 == 22258 {
                    while var31 < var32 {
                        if ({
                            var29 = bytes.at(post_inc(&mut var10)) as i32 & 255;
                            var29
                        }) > 127
                        {
                            var29 -= 128;
                            while post_dec(&mut var29) > 0 {
                                ints3.put(post_inc(&mut var31), bytes.at(post_inc(&mut var10)) as i32 & 255);
                            }
                        } else {
                            let var36: i32 = bytes.at(post_inc(&mut var10)) as i32 & 255;
                            while post_dec(&mut var29) > 0 {
                                ints3.put(post_inc(&mut var31), var36);
                            }
                        }
                    }
                } else if sprite2.u_s_a.get() as i32 == 5632 {
                    while var31 < var32 {
                        let var37: i32 = bytes.at(post_inc(&mut var10)) as i32;
                        ints3.put(post_inc(&mut var31), var37 >> 4 & 15);
                        ints3.put(post_inc(&mut var31), var37 & 15);
                    }
                } else if sprite2.u_s_a.get() as i32 == 1024 {
                    while var31 < var32 {
                        let var38: i32 = bytes.at(post_inc(&mut var10)) as i32;
                        ints3.put(post_inc(&mut var31), var38 >> 6 & 3);
                        ints3.put(post_inc(&mut var31), var38 >> 4 & 3);
                        ints3.put(post_inc(&mut var31), var38 >> 2 & 3);
                        ints3.put(post_inc(&mut var31), var38 & 3);
                    }
                } else if sprite2.u_s_a.get() as i32 == 512 {
                    while var31 < var32 {
                        let var39: i32 = bytes.at(post_inc(&mut var10)) as i32;
                        ints3.put(post_inc(&mut var31), var39 >> 7 & 1);
                        ints3.put(post_inc(&mut var31), var39 >> 6 & 1);
                        ints3.put(post_inc(&mut var31), var39 >> 5 & 1);
                        ints3.put(post_inc(&mut var31), var39 >> 4 & 1);
                        ints3.put(post_inc(&mut var31), var39 >> 3 & 1);
                        ints3.put(post_inc(&mut var31), var39 >> 2 & 1);
                        ints3.put(post_inc(&mut var31), var39 >> 1 & 1);
                        ints3.put(post_inc(&mut var31), var39 & 1);
                    }
                } else {
                }
                var10 = 1;
            } else if !sprite.u_aaimage_a.get().is_null()
                && !sprite.u_aaimage_a.at(sprite.um_e_316()).is_null()
                && !sprite.u_aaimage_a.at(sprite.um_e_316()).at(var20).is_null()
            {
                racing_game::get_image_rgb(
                    sprite.u_aaimage_a.at(sprite.um_e_316()).at(var20),
                    racing_game::u_ai_r.get(),
                    0,
                    var24,
                    0,
                    0,
                    var24,
                    var25,
                );
                var10 = 0;
                var5.u_i_a.set(sprite.um_e_316());
            }
            var23 = 0;
            let mut var40: i32 = 0;
            if var27 != 0 {
                var27 = var25 - 1;
                var25 = -1;
                var40 = -1;
            } else {
                var27 = 0;
                var25 = var25;
                var40 = 1;
            }
            while var27 != var25 {
                var20 = (var22 + var27) * var14 + var21;
                if !var26 {
                    {
                        let mut var41: i32 = var24;
                        while post_dec(&mut var41) > 0 {
                            if var10 != 0 {
                                if racing_game::u_ai_r.at(var23) != var7 {
                                    ints2.put(var20, racing_game::u_ai_r.at(var23));
                                }
                            } else if racing_game::u_ai_r.at(var23) & -16777216 != 0 {
                                ints2.put(var20, racing_game::u_ai_r.at(var23));
                            }
                            var23 += 1;
                            var20 += 1;
                        }
                    }
                } else {
                    var23 += var24 - 1;
                    for var42 in 0..var24 {
                        if var10 != 0 {
                            if racing_game::u_ai_r.at(var23 - var42) != var7 {
                                ints2.put(var20, racing_game::u_ai_r.at(var23 - var42));
                            }
                        } else if racing_game::u_ai_r.at(var23 - var42) & -16777216 != 0 {
                            ints2.put(var20, racing_game::u_ai_r.at(var23 - var42));
                        }
                        var20 += 1;
                    }
                    var23 += 1;
                }
                var27 += var40;
            }
            var18 += 1;
        }
    }
    if var10 != 0 {
        if var5.u_ab_a.get().is_null() {
            var5.u_ab_a.set(Arr::<i8>::new(ints2.len()));
            for var43 in 0..ints2.len() {
                var5.u_ab_a.put(var43, ints2.at(var43) as i8);
            }
        }
        if ints.is_null() {
            {
                let mut var44: i32 = 0;
                while var44 < sprite.palette_count.get() {
                    um_a_132(var5.clone(), var0, var44, var3);
                    var44 += 1;
                }
            }
        } else {
            for var45 in 0..ints.len() {
                um_a_132(var5.clone(), var0, ints.at(var45), var3);
            }
        }
    } else {
        var5.u_ai_a.set(ints2.clone());
    }
    var5.u_as_a.set(Arr::<i16>::new(4));
    var5.u_as_a.put(0, var14 as i16);
    var5.u_as_a.put(1, var15 as i16);
    var5.u_as_a.put(2, var12 as i16);
    var5.u_as_a.put(3, var13 as i16);
    um_a_139(um_a_110(var0, var1, false, var3), var5.clone());
}

pub fn um_a_78(var0: i32, var1: i32) {
    um_b_260(var0, var1, Arr::<i32>::NULL, 6, false, u_z_b.get());
}

pub fn um_a_81(var0: i32, var1: i32, var2: i32) {
    um_b_260(var0, var1, Arr::<i32>::NULL, 4, false, u_z_b.get());
}

pub fn um_a_114(var0: i32, var1: i32, ints: Arr<i32>, var3: bool, var4: bool) {
    um_b_260(var0, var1, Arr::<i32>::NULL, 6, true, var4);
}

pub fn um_b_260(mut var0: i32, mut var1: i32, mut ints: Arr<i32>, mut var3: i32, mut var4: bool, mut var5: bool) {
    let mut var6: Ref<UCls_c> = Ref::<UCls_c>::NULL;
    if !({
        var6 = um_a_136(um_a_110(var0, var1, false, var4));
        var6.clone()
    })
    .is_null()
        && var6.u_aaimage_a.get().is_null()
    {
        um_b_261(var0, var1, ints.clone(), var4, var5);
        if var4 {
            racing_game::u_aol_b.at(var0).um_b_241();
        }
    } else if !var5 {
        um_b_261(var0, var1, ints.clone(), var4, var5);
        if var4 {
            racing_game::u_aol_b.at(var0).um_b_241();
        }
    } else if var3 > 0 {
        var5 = var5;
        var4 = var4;
        var3 = var3;
        ints = ints.clone();
        var1 = var1;
        var0 = var0;
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
        if var4 {
            sprite = racing_game::u_aol_b.at(var0);
        } else {
            sprite = racing_game::MENU_SPRITES.at(var0);
        }
        let palette_count: i32 = sprite.palette_count.get();
        let mut var9: i32 = sprite.um_e_316();
        if !ints.is_null() {
            var9 = ints.at(0);
        }
        let mut var10: Ref<UCls_c> = Ref::<UCls_c>::NULL;
        if ({
            var10 = um_a_136(um_a_110(var0, var1, false, var4));
            var10.clone()
        })
        .is_null()
        {
            ({
                var10 = {
                    let o_ = UCls_c::alloc();
                    o_.init(var5);
                    o_
                };
                var10.clone()
            })
            .u_as_a
            .set(Arr::<i16>::new(var3 << 2));
            var10.u_aaimage_a.set(Arr::<Arr<Image>>::new(palette_count));
        }
        let shorts: Arr<i16> = var10.u_as_a.get();
        let images: Arr<Arr<Image>> = var10.u_aaimage_a.get();
        if var10.u_aaimage_a.at(var9).is_null() {
            let ints2: Arr<i32> = Arr::<i32>::new(4);
            let var14: i32 = var1;
            sprite.um_a_211(ints2.clone(), var1, 0, 0, 0);
            let mut var15: i32 = ints2.at(0);
            let mut var16: i32 = ints2.at(1);
            let var17: i32 = ints2.at(2) - var15;
            let var18: i32 = ints2.at(3) - var16;
            if var17 * var18 > racing_game::u_ai_r.len() {
                racing_game::u_ai_r.set(Arr::<i32>::NULL);
                animated_sprite::SHARED_DECODE_BUFFER.set(Arr::<i32>::NULL);
                animated_sprite::SHARED_DECODE_BUFFER.set(racing_game::u_ai_r.assign(Arr::<i32>::new(var17 * var18)));
            }
            let mut image: Image = Image::NULL;
            let mut g: Graphics = Graphics::NULL;
            let var21: i32 = ({
                g = ({
                    image = rt::image_create_image_2(var17, var18);
                    image.clone()
                })
                .get_graphics();
                g.clone()
            })
            .get_display_color(0xff00ff)
                & 0xffffff;
            g.set_color(0xff00ff);
            g.fill_rect(0, 0, var17, var18);
            if !ints.is_null() {
                sprite.um_a_72(ints.at(0));
            }
            let var22: i32 = -var15;
            var15 = -var16;
            let var23: i32 = var22;
            let g2: Graphics = g.clone();
            sprite.um_a_163(g2.clone(), var14, var23, var15, 0, 0, 0);
            racing_game::get_image_rgb(image.clone(), racing_game::u_ai_r.get(), 0, var17, 0, 0, var17, var18);
            let ints3: Arr<i32> = Arr::<i32>::new(var17 * var18);
            images.put(var9, Arr::<Image>::new(var3));
            for var26 in 0..var3 {
                let mut var27: i32 = 0;
                let var28: i32 = (({
                    var27 = var26 + 1;
                    var27
                }) << device_config::FIXED_POINT_SHIFT)
                    / var3;
                let mut var29: i32 = game_engine::fixed_to_int(var17 * var28);
                let mut var30: i32 = game_engine::fixed_to_int(var18 * var28);
                if var29 < 1 {
                    var29 = 1;
                }
                if var30 < 1 {
                    var30 = 1;
                }
                shorts.put(var26 << 2, var29 as i16);
                shorts.put((var26 << 2) + 1, var30 as i16);
                shorts.put((var26 << 2) + 2, game_engine::fixed_to_int(ints2.at(0) * var28) as i16);
                shorts.put((var26 << 2) + 3, game_engine::fixed_to_int(ints2.at(1) * var28) as i16);
                for var31 in 0..var30 {
                    for var32 in 0..var29 {
                        var15 = (({
                            var15 = var32 - (var29 >> 1);
                            var15
                        }) << device_config::FIXED_POINT_SHIFT)
                            / var28
                            + (var17 >> 1);
                        var16 = (({
                            var16 = var31 - (var30 >> 1);
                            var16
                        }) << device_config::FIXED_POINT_SHIFT)
                            / var28
                            + (var18 >> 1);
                        if var15 < 0 {
                            var15 = 0;
                        }
                        if var15 >= var17 {
                            var15 = var17 - 1;
                        }
                        if var16 < 0 {
                            var16 = 0;
                        }
                        if var16 >= var18 {
                            var16 = var18 - 1;
                        }
                        if ({
                            var15 = racing_game::u_ai_r.at(var15 + var16 * var17);
                            var15
                        }) & 0xffffff
                            == var21
                        {
                            var15 = 0xff00ff;
                        }
                        ints3.put(var32 + var31 * var29, var15);
                    }
                }
                images.at(var9).put(var26, rt::image_create_rgb_image_4(ints3.clone(), var29, var30, true));
            }
            um_a_139(um_a_110(var0, var1, false, var4), var10.clone());
        }
    }
}

pub fn um_b_252(var0: i32, var1: i32, var2: i32) {
    um_a_113(var0, var1, Arr::<i32>::NULL, var2, false, u_z_b.get());
}

pub fn um_a_113(var0: i32, var1: i32, ints: Arr<i32>, var3: i32, var4: bool, var5: bool) {
    let var6: Ref<UCls_c> = {
        let o_ = UCls_c::alloc();
        o_.init(var5);
        o_
    };
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    if var4 {
        sprite = racing_game::u_aol_b.at(var0);
    } else {
        sprite = racing_game::MENU_SPRITES.at(var0);
    }
    let var8: i32 = sprite.um_a_67(var1);
    var6.u_i_b.set(var8);
    var6.u_as_b.set(Arr::<i16>::new(var8 * 5));
    for var9 in 0..var8 {
        let var10: i32 = sprite.um_d_305(var1, var9);
        um_b_260(var0, var10, Arr::<i32>::NULL, var3, var4, var5);
        var6.u_as_b.get().put(var9 * 5, sprite.um_a_77(var1, var9) as i16);
        var6.u_as_b.get().put(var9 * 5 + 1, sprite.um_d_300(sprite.k_as_s.at(var1) as i32 + var9) as i16);
        var6.u_as_b.get().put(var9 * 5 + 2, sprite.um_e_319(sprite.k_as_s.at(var1) as i32 + var9) as i16);
        var6.u_as_b.put(var9 * 5 + 3, sprite.k_ab_G.at(sprite.k_as_s.at(var1) as i32 + var9) as i16);
        var6.u_as_b.put(var9 * 5 + 4, var10 as i16);
    }
    um_a_139(um_a_110(var0, var1, true, var4), var6.clone());
}

pub fn um_b_249(var0: i32, var1: i32) {
    um_a_107(var0, var1, false);
}

pub fn um_a_107(var0: i32, var1: i32, var2: bool) {
    um_b_265(um_a_110(var0, var1, false, var2));
}

pub fn um_c_285(var0: i32, var1: i32) {
    um_b_259(var0, var1, false);
}

pub fn um_b_259(var0: i32, var1: i32, var2: bool) {
    let mut var3: Ref<UCls_c> = Ref::<UCls_c>::NULL;
    if !({
        var3 = um_a_136(um_a_110(var0, var1, true, var2));
        var3.clone()
    })
    .is_null()
    {
        {
            let mut var4: i32 = 0;
            while var4 < var3.u_i_b.get() {
                um_b_265(um_a_110(var0, var3.u_as_b.at(var4 * 5 + 4) as i32, false, var2));
                var4 += 1;
            }
        }
        um_b_265(um_a_110(var0, var1, true, var2));
    }
}

pub fn um_a_90(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32, var5: i32) {
    um_a_98(var0, var1, var2, var3, var4, var5, false, 0, false);
}

pub fn um_a_98(
    mut var0: i32,
    mut var1: i32,
    mut var2: i32,
    mut var3: i32,
    mut var4: i32,
    mut var5: i32,
    param6: bool,
    mut var7: i32,
    param8: bool,
) {
    let mut var6: i32 = if param6 { 1 } else { 0 };
    let mut var8: i32 = if param8 { 1 } else { 0 };
    let mut var9: Ref<UCls_c> = Ref::<UCls_c>::NULL;
    if !({
        var9 = um_a_136(um_a_110(var0, var1, false, var6 != 0));
        var9.clone()
    })
    .is_null()
    {
        if game_engine::fixed_to_int(var2 * 100) <= 380 {
            if var9.u_z_a.get() {
                if var6 == 0 {
                    let var10: i32 = var5;
                    let var11: i32 = var4;
                    let var12: i32 = var3;
                    var0 = var2;
                    let var13: Ref<UCls_c> = var9.clone();
                    let mut images: Arr<Image> = Arr::<Image>::NULL;
                    var6 = ({
                        images = var9.u_aaimage_a.at(u_i_c.get());
                        images.clone()
                    })
                    .len();
                    if var0 > game_engine::FIXED_ONE.get() {
                        var0 = game_engine::FIXED_ONE.get();
                    }
                    var8 = ({
                        var7 = game_engine::fixed_to_int(var6 * var0 - (game_engine::FIXED_ONE.get() >> 1) - 1);
                        var7
                    }) << 2;
                    let shorts: Arr<i16> = var13.u_as_a.get();
                    var2 = var12 + shorts.at(var8 + 2) as i32;
                    var3 = var11 + shorts.at(var8 + 3) as i32;
                    let mut image: Image = Image::NULL;
                    game_engine::draw_region(
                        {
                            image = images.at(var7);
                            image.clone()
                        },
                        0,
                        0,
                        image.get_width(),
                        image.get_height(),
                        animated_sprite::u_ai_c.at(var10),
                        var2,
                        var3,
                        20,
                    );
                    return;
                }
                let var17: i32 = var5;
                let var18: i32 = var4;
                let var19: i32 = var3;
                var0 = var2;
                let var20: Ref<UCls_c> = var9.clone();
                var5 = var9.u_aaimage_a.at(u_i_c.get()).len();
                var6 = 4096 / var5;
                var8 = ({
                    var7 = var0 / var6;
                    var7
                }) * var6;
                if var7 > 0 && var7 <= var5 {
                    let var21: i32 = var5 - 1;
                    let var22: i32 = var7 - 1;
                    let var23: i32 = var20.u_as_a.at((var22 << 2) + 1) as i32 & 65535;
                    let var24: i32 =
                        var20.u_as_a.at(((if var22 + 1 <= var21 { var22 + 1 } else { var22 }) << 2) + 1) as i32 & 65535;
                    var7 = var20.u_as_a.at(var21 << 2) as i32 & 65535;
                    let mut var25: i32 = var20.u_as_a.at((var21 << 2) + 1) as i32 & 65535;
                    let mut var26: i32 = var20.u_as_a.at((var21 << 2) + 2) as i32;
                    let var27: i32 = var20.u_as_a.at((var21 << 2) + 3) as i32;
                    let var28: i32 = game_engine::fixed_to_int(var26 * var8);
                    let var29: i32 = game_engine::fixed_to_int(var27 * var8);
                    let var30: i32 = game_engine::fixed_to_int((var7 + var26) * var8);
                    let var31: i32 = game_engine::fixed_to_int((var25 + var27) * var8);
                    var25 = var30 - var28;
                    var26 = var31 - var29;
                    if var25 != 0 && var26 != 0 {
                        if var17 & 1 == 0 {
                            var2 = var19 + var28;
                        } else {
                            var2 = var19 - var30;
                        }
                        if var17 & 2 == 0 {
                            var3 = var18 + var29;
                        } else {
                            var3 = var18 - var31;
                        }
                        let var32: i32 = (var24 - var23) * (var0 - var8) / var6;
                        var3 += var32;
                        let mut image2: Image = Image::NULL;
                        game_engine::draw_region(
                            {
                                image2 = var20.u_aaimage_a.at(u_i_c.get()).at(var22);
                                image2.clone()
                            },
                            0,
                            0,
                            image2.get_width(),
                            image2.get_height(),
                            animated_sprite::u_ai_c.at(var17),
                            var2,
                            var3,
                            20,
                        );
                    }
                    return;
                }
            } else {
                let var34: bool = var8 != 0;
                let mut var35: i32 = var7;
                let var36: i32 = var5;
                let mut var37: i32 = var4;
                let mut var38: i32 = var3;
                var0 = var2;
                let var39: Ref<UCls_c> = var9.clone();
                var7 = u_i_c.get();
                let mut var40: i32 = 0;
                if var34 {
                    var40 = 0;
                } else {
                    var40 = if u_z_c.get() { 1 } else { 0 };
                }
                let mut var41: i32 = u_i_d.get();
                if var35 == 0 {
                    var35 = u_i_d.get();
                }
                let mut ints: Arr<i32> = Arr::<i32>::NULL;
                let mut bytes: Arr<i8> = Arr::<i8>::NULL;
                let mut ints2: Arr<i32> = Arr::<i32>::NULL;
                let mut ints3: Arr<i32> = Arr::<i32>::NULL;
                if !var39.u_ab_a.get().is_null() && (var39.u_ai_a.get().is_null() || var7 != var39.u_i_a.get()) {
                    if var7 > var39.u_aai_a.len() - 1 {
                        var7 = 0;
                    }
                    ints = var39.u_aai_a.at(var7);
                    if var40 != 0 {
                        if var7 + 1 <= var39.u_aai_a.len() - 1 {
                            if var41 != -1 {
                                ints2 = Arr::<i32>::new(var39.u_aai_a.at(var7 + 1).len());
                                for var46 in 0..ints2.len() {
                                    ints2.put(var46, (var39.u_aai_a.at(var7 + 1).at(var46) & 255) * var41 >> 8);
                                }
                            } else {
                                ints2 = var39.u_aai_a.at(var7 + 1);
                            }
                        } else {
                            var40 = 0;
                        }
                    }
                    bytes = var39.u_ab_a.get();
                } else {
                    ints3 = var39.u_ai_a.get();
                }
                let var47: i32 = var39.u_as_a.at(0) as i32 & 65535;
                var7 = var39.u_as_a.at(1) as i32 & 65535;
                let mut var48: i32 = var39.u_as_a.at(2) as i32;
                let mut var49: i32 = var39.u_as_a.at(3) as i32;
                let mut var50: i32 = 0;
                let mut var51: i32 = 0;
                let mut var52: i32 = 0;
                let mut var53: i32 = 0;
                let var54: i32 = game_engine::fixed_to_int(var48 * var0);
                let mut var55: i32 = game_engine::fixed_to_int(var49 * var0);
                let mut var56: i32 = game_engine::fixed_to_int((var47 + var48) * var0);
                var48 = game_engine::fixed_to_int((var7 + var49) * var0);
                var41 = var56 - var54;
                var1 = var48 - var55;
                if var41 != 0 && var1 != 0 {
                    let mut var57: i32 = 0;
                    let mut var58: i32 = 0;
                    if var36 & 1 == 0 {
                        if var38 + var56 > device_config::SCREEN_WIDTH.get() {
                            var52 = var38 + var56 - device_config::SCREEN_WIDTH.get();
                        }
                        if var38 + var54 < 0 {
                            var50 = -(var38 + var54);
                            var38 += var50;
                        }
                        var49 = var50;
                        var58 = var41 - var52;
                        var57 = 1;
                        var2 = var38 + var54;
                    } else {
                        if var38 - var54 > device_config::SCREEN_WIDTH.get() {
                            var50 = var38 - var54 - device_config::SCREEN_WIDTH.get();
                        }
                        if var38 - var56 < 0 {
                            var52 = -(var38 - var56);
                            var38 += var52;
                        }
                        var49 = var41 - 1 - var52;
                        var58 = var50 - 1;
                        var57 = -1;
                        var2 = var38 - var56;
                    }
                    let mut var59: i32 = 0;
                    if var36 & 2 == 0 {
                        if var37 + var48 > device_config::SCREEN_HEIGHT.get() {
                            var53 = var37 + var48 - device_config::SCREEN_HEIGHT.get();
                        }
                        if var37 + var55 < 0 {
                            var51 = -(var37 + var55);
                            var37 += var51;
                        }
                        var4 = var51;
                        var56 = var1 - var53;
                        var59 = 1;
                        var3 = var37 + var55;
                    } else {
                        if var37 - var55 > device_config::SCREEN_HEIGHT.get() {
                            var51 = var37 - var55 - device_config::SCREEN_HEIGHT.get();
                        }
                        if var37 - var48 < 0 {
                            var53 = -(var37 - var48);
                            var37 += var53;
                        }
                        var4 = var1 - 1 - var53;
                        var56 = var51 - 1;
                        var59 = -1;
                        var3 = var37 - var48;
                    }
                    if (var41 - var50 - var52) * (var1 - var51 - var53) < racing_game::u_ai_r.len() {
                        if var41 - var50 - var52 <= 0 || var1 - var51 - var53 <= 0 {
                            return;
                        }
                        var48 = var49;
                        var4 = var4;
                        let mut var60: i32 = 0;
                        let mut var61: i32 = {
                            var60 = game_engine::FIXED_ONE.get() * game_engine::FIXED_ONE.get() / var0;
                            var60
                        };
                        let mut var62: i32 = 0;
                        if var57 > 0 {
                            var62 = var48 * var60;
                        } else {
                            let mut var63: i32 = 0;
                            var62 = (({
                                var63 = var47 - 1;
                                var63
                            }) << device_config::FIXED_POINT_SHIFT)
                                - var52 * var60
                                + game_engine::FIXED_ONE.get()
                                - 1;
                        }
                        let mut var64: i32 = 0;
                        if var59 > 0 {
                            var64 = var4 * var61;
                        } else {
                            let mut var65: i32 = 0;
                            var64 = (({
                                var65 = var7 - 1;
                                var65
                            }) << device_config::FIXED_POINT_SHIFT)
                                - var53 * var61
                                + game_engine::FIXED_ONE.get()
                                - 1;
                        }
                        var0 = var60 * var57;
                        var61 *= var59;
                        let mut var66: i32 = 0;
                        let var67: i32 = var41 - var50 - var52;
                        let ints4: Arr<i32> = racing_game::u_ai_r.get();
                        let mut var69: i32 = 0;
                        if !bytes.is_null() {
                            let mut var70: i32 = var4;
                            if var40 != 0 {
                                while var70 != var56 {
                                    var55 = game_engine::fixed_to_int(var64);
                                    var4 = var62;
                                    var40 = var55 * var47;
                                    let var71: i32 = var66;
                                    if var55 >= 0 && var55 < var7 {
                                        {
                                            let mut var72: i32 = var48;
                                            while var72 != var58 {
                                                var49 = var4 >> device_config::FIXED_POINT_SHIFT;
                                                let var73: i32 =
                                                    (ints2.at(bytes.at(var49 + var40) as i32 & 255) & 255) << 24 & -16777216;
                                                ints4.put(
                                                    var66,
                                                    var73 + (ints.at(bytes.at(var49 + var40) as i32 & 255) & 0xffffff),
                                                );
                                                var66 += 1;
                                                var4 += var0;
                                                var72 += var57;
                                            }
                                        }
                                    } else if var55 >= 0 {
                                        var69 += 1;
                                    }
                                    var66 = var71 + var67;
                                    var64 += var61;
                                    var70 += var59;
                                }
                            } else {
                                while var70 != var56 {
                                    var55 = game_engine::fixed_to_int(var64);
                                    var4 = var62;
                                    var40 = var55 * var47;
                                    let var74: i32 = var66;
                                    if var55 >= 0 && var55 < var7 {
                                        {
                                            let mut var75: i32 = var48;
                                            while var75 != var58 {
                                                var49 = var4 >> device_config::FIXED_POINT_SHIFT;
                                                ints4.put(var66, ints.at(bytes.at(var49 + var40) as i32 & 255));
                                                var66 += 1;
                                                var4 += var0;
                                                var75 += var57;
                                            }
                                        }
                                    } else if var55 >= 0 {
                                        var69 += 1;
                                    }
                                    var66 = var74 + var67;
                                    var64 += var61;
                                    var70 += var59;
                                }
                            }
                        } else {
                            {
                                let mut var76: i32 = var4;
                                while var76 != var56 {
                                    var55 = game_engine::fixed_to_int(var64);
                                    var4 = var62;
                                    var40 = var55 * var47;
                                    let var77: i32 = var66;
                                    if var55 >= 0 && var55 < var7 {
                                        {
                                            let mut var78: i32 = var48;
                                            while var78 != var58 {
                                                var49 = var4 >> device_config::FIXED_POINT_SHIFT;
                                                ints4.put(var66, ints3.at(var49 + var40));
                                                var66 += 1;
                                                var4 += var0;
                                                var78 += var57;
                                            }
                                        }
                                    } else if var55 >= 0 {
                                        var69 += 1;
                                    }
                                    var66 = var77 + var67;
                                    var64 += var61;
                                    var76 += var59;
                                }
                            }
                        }
                        let var79: i32 = (var41 - var50 - var52) * (var1 - var51 - var53 - var69);
                        if var34 {
                            if var35 != -1 {
                                for var80 in 0..var79 {
                                    ints4.put(var80, ints4.at(var80) & (var35 << 24 | 0xffffff));
                                }
                            } else {
                                for var81 in 0..var79 {
                                    if ints4.at(var81) != 0xff00ff {
                                        ints4.put(var81, -16777216);
                                    }
                                }
                            }
                        }
                        racing_game::um_a_171(
                            game_engine::GRAPHICS.get(),
                            ints4.clone(),
                            0,
                            var41 - var50 - var52,
                            var2,
                            var3,
                            var41 - var50 - var52,
                            var1 - var51 - var53 - var69,
                            true,
                        );
                    }
                }
            }
        }
    }
}

pub fn um_a_95(
    var0: i32,
    var1: i32,
    var2: i32,
    var3: i32,
    var4: i32,
    var5: i32,
    var6: i32,
    var7: i32,
    var8: bool,
    var9: bool,
) -> bool {
    return um_a_96(var0, 0, var2, var3, var4, var5, var6, var7, true, false, 255);
}

pub fn um_a_96(
    var0: i32,
    var1: i32,
    var2: i32,
    mut var3: i32,
    mut var4: i32,
    var5: i32,
    mut var6: i32,
    mut var7: i32,
    var8: bool,
    var9: bool,
    var10: i32,
) -> bool {
    let mut var11: Ref<UCls_c> = Ref::<UCls_c>::NULL;
    if ({
        var11 = um_a_136(um_a_110(var0, var1, true, var8));
        var11.clone()
    })
    .is_null()
    {
        return true;
    }
    let mut var12: bool = false;
    let mut var13: i32 = 0;
    {
        let mut var14: i32 = 0;
        while var14 < var11.u_i_b.get() {
            var13 += var11.u_as_b.at(var14 * 5) as i32;
            var14 += 1;
        }
    }
    let mut var15: i32 = 0;
    var6 = var6 * var13 / var7;
    {
        let mut var16: i32 = 0;
        while var16 < var11.u_i_b.get() {
            if ({
                var6 -= var11.u_as_b.at(var16 * 5) as i32;
                var6
            }) < 0
            {
                var15 = var16;
                break;
            }
            var16 += 1;
        }
    }
    if var15 > var13 - 1 {
        var15 = var13 - 1;
        var12 = true;
    }
    if var9 {
        u_i_d.set(255 - var15 * 255 / 12);
    }
    var7 = game_engine::fixed_to_int(var11.u_as_b.at(var15 * 5 + 1) as i32 * var2);
    var6 = game_engine::fixed_to_int(var11.u_as_b.at(var15 * 5 + 2) as i32 * var2);
    if var5 & 1 != 0 {
        var3 -= var7;
    } else {
        var3 += var7;
    }
    if var5 & 2 != 0 {
        var4 -= var6;
    } else {
        var4 += var6;
    }
    let var17: i32 = var11.u_as_b.at(var15 * 5 + 4) as i32;
    um_a_98(var0, var17, var2, var3, var4, var11.u_as_b.at(var15 * 5 + 3) as i32 ^ var5, var8, var10, var9);
    return var12;
}

pub fn um_a_93(
    mut var0: i32,
    mut var1: i32,
    mut var2: i32,
    mut var3: i32,
    mut var4: i32,
    mut var5: i32,
    mut var6: i32,
    mut var7: i32,
    var8: i32,
    param9: bool,
) {
    let mut var9: i32 = if param9 { 1 } else { 0 };
    if var3 > var2 && var7 >= var4 && var6 >= var5 {
        var1 = device_config::SCREEN_WIDTH.get();
        var9 = device_config::SCREEN_HEIGHT.get();
        if var3 > 0 && var2 < var1 {
            let mut var10: Ref<UCls_c> = Ref::<UCls_c>::NULL;
            if !({
                var10 = um_a_136(um_a_110(var0, 0, false, true));
                var10.clone()
            })
            .is_null()
            {
                let mut var11: i32 = u_i_c.get();
                let mut var12: i32 = var8 & 1;
                let var13: i32 = var10.u_as_a.at(0) as i32 & 65535;
                let var14: i32 = var10.u_as_a.at(1) as i32 & 65535;
                let mut var15: i32 = 0;
                let mut var16: i32 = {
                    var15 = var3 - var2;
                    var15
                };
                let mut var17: i32 = 0;
                let mut var18: i32 = ({
                    var17 = var13 << device_config::FIXED_POINT_SHIFT;
                    var17
                }) / var15;
                let mut var19: i32 = 0;
                if var12 != 0 {
                    var19 = var17 - var18;
                    var18 = -var18;
                }
                let mut var20: i32 = 0;
                var12 = (({
                    var20 = var5 - var4;
                    var20
                }) << device_config::FIXED_POINT_SHIFT)
                    / var15;
                let mut var21: i32 = 0;
                var21 = (({
                    var21 = var6 - var7;
                    var21
                }) << device_config::FIXED_POINT_SHIFT)
                    / var15;
                let mut var22: i32 = 0;
                if var5 != var4 {
                    var22 = (var16 << device_config::FIXED_POINT_SHIFT) / i32::wrapping_abs(var20);
                }
                var16 = var4 << device_config::FIXED_POINT_SHIFT;
                var20 = var7 << device_config::FIXED_POINT_SHIFT;
                if var2 < 0 {
                    let var23: i32 = 0 - var2;
                    var15 -= var23;
                    if ({
                        var19 += var18 * var23;
                        var19
                    }) < 0
                        || var19 >= var17
                    {
                        return;
                    }
                    var16 += var12 * var23;
                    var20 += var21 * var23;
                    var4 = game_engine::fixed_to_int(var16);
                    var7 = game_engine::fixed_to_int(var20);
                    var2 = 0;
                }
                let mut var24: i32 = 0;
                if ({
                    var24 = game_engine::fixed_to_int(var19);
                    var24
                }) < 0
                    || var24 >= var13
                    || var15 <= 0
                {
                    if var24 < var13 {
                        return;
                    }
                    var24 = var13 - 1;
                }
                if var3 > var1 {
                    let var25: i32 = var3 - var1;
                    var15 -= var25;
                    var5 = game_engine::fixed_to_int((var5 << device_config::FIXED_POINT_SHIFT) - var12 * var25);
                    var6 = game_engine::fixed_to_int((var6 << device_config::FIXED_POINT_SHIFT) - var21 * var25);
                    var3 = var1;
                }
                if var4 >= var9 {
                    var1 = game_engine::fixed_to_int((var4 - var9 + 1) * var22);
                    var15 -= var1;
                    var2 += var1;
                    if ({
                        var19 += var18 * var1;
                        var19
                    }) < 0
                        || var19 >= var17
                    {
                        return;
                    }
                    var7 = game_engine::fixed_to_int({
                        var20 += var21 * var1;
                        var20
                    });
                    var16 = ({
                        var4 = var9 - 1;
                        var4
                    }) << device_config::FIXED_POINT_SHIFT;
                }
                if var5 >= var9 {
                    var1 = game_engine::fixed_to_int((var5 - var9 + 1) * var22);
                    var15 -= var1;
                    var3 = var2 + var15;
                    var6 = game_engine::fixed_to_int((var6 << device_config::FIXED_POINT_SHIFT) - var21 * var1);
                    var5 = var9 - 1;
                }
                if var15 > 0 {
                    let mut var26: i32 = 0;
                    if ({
                        var26 = i32::min(var4, var5);
                        var26
                    }) < 0
                    {
                        var26 = 0;
                    }
                    if ({
                        var1 = i32::max(var6, var7);
                        var1
                    }) > var9
                    {
                        var1 = var9;
                    }
                    if ({
                        var4 = var1 - var26;
                        var4
                    }) > 0
                    {
                        if ({
                            var5 = var4 * var15;
                            var5
                        }) < racing_game::u_ai_r.len()
                        {
                            let mut ints: Arr<i32> = Arr::<i32>::NULL;
                            let mut bytes: Arr<i8> = Arr::<i8>::NULL;
                            let mut ints2: Arr<i32> = Arr::<i32>::NULL;
                            if !var10.u_ab_a.get().is_null() {
                                if var11 > var10.u_aai_a.len() - 1 {
                                    var11 = 0;
                                }
                                ints = var10.u_aai_a.at(var11);
                                bytes = var10.u_ab_a.get();
                            } else {
                                ints2 = var10.u_ai_a.get();
                            }
                            var9 = game_engine::fixed_to_int(var16);
                            var11 = game_engine::fixed_to_int(var20);
                            let ints3: Arr<i32> = racing_game::u_ai_r.get();
                            if !ints.is_null() {
                                for var31 in var2..var3 {
                                    if var11 >= var26 && var9 < var1 {
                                        let mut var32: i32 = var31 - var2;
                                        {
                                            let mut var33: i32 = var9 - var26 - 1;
                                            while var33 >= 0 {
                                                ints3.put(var32, 0);
                                                var32 += var15;
                                                var33 -= 1;
                                            }
                                        }
                                        var32 = (var4 - 1) * var15 + var31 - var2;
                                        {
                                            let mut var34: i32 = var1 - var11 - 1;
                                            while var34 >= 0 {
                                                ints3.put(var32, 0);
                                                var32 -= var15;
                                                var34 -= 1;
                                            }
                                        }
                                        if var9 < var11 {
                                            var22 = var31 - var2;
                                            var32 = 0;
                                            let mut var35: i32 = 0;
                                            var17 = var24;
                                            var0 = (var14 << device_config::FIXED_POINT_SHIFT) / (var11 - var9);
                                            if var9 < var26 {
                                                var32 = var0 * (var26 - var9);
                                                var32 += 0;
                                                var9 = var26;
                                            } else {
                                                var22 += var15 * (var9 - var26);
                                            }
                                            if var11 > var1 {
                                                var11 = var1;
                                            }
                                            let mut var36: i32 = ints.at(bytes.at(var17) as i32 & 255);
                                            while var9 < var11 {
                                                var24 = var32 >> device_config::FIXED_POINT_SHIFT;
                                                if var35 != var24 {
                                                    var17 += (var24 - var35) * var13;
                                                    var36 = ints.at(bytes.at(var17) as i32 & 255);
                                                    var35 = var24;
                                                }
                                                ints3.put(var22, var36);
                                                var22 += var15;
                                                var32 += var0;
                                                var9 += 1;
                                            }
                                        }
                                        var16 += var12;
                                        var20 += var21;
                                        var19 += var18;
                                        var9 = var16 >> device_config::FIXED_POINT_SHIFT;
                                        var11 = var20 >> device_config::FIXED_POINT_SHIFT;
                                        var24 = var19 >> device_config::FIXED_POINT_SHIFT;
                                    }
                                }
                            } else {
                                for var37 in var2..var3 {
                                    if var11 >= var26 && var9 < var1 {
                                        let mut var38: i32 = var37 - var2;
                                        {
                                            let mut var39: i32 = var9 - var26 - 1;
                                            while var39 >= 0 {
                                                ints3.put(var38, 0);
                                                var38 += var15;
                                                var39 -= 1;
                                            }
                                        }
                                        var38 = (var4 - 1) * var15 + var37 - var2;
                                        {
                                            let mut var40: i32 = var1 - var11 - 1;
                                            while var40 >= 0 {
                                                ints3.put(var38, 0);
                                                var38 -= var15;
                                                var40 -= 1;
                                            }
                                        }
                                        if var9 < var11 {
                                            var22 = var37 - var2;
                                            var38 = 0;
                                            let mut var41: i32 = 0;
                                            var17 = var24;
                                            var0 = (var14 << device_config::FIXED_POINT_SHIFT) / (var11 - var9);
                                            if var9 < var26 {
                                                var38 = var0 * (var26 - var9);
                                                var38 += 0;
                                                var9 = var26;
                                            } else {
                                                var22 += var15 * (var9 - var26);
                                            }
                                            if var11 > var1 {
                                                var11 = var1;
                                            }
                                            let mut var42: i32 = ints2.at(var17);
                                            while var9 < var11 {
                                                var24 = var38 >> device_config::FIXED_POINT_SHIFT;
                                                if var41 != var24 {
                                                    var17 += (var24 - var41) * var13;
                                                    var42 = ints2.at(var17);
                                                    var41 = var24;
                                                }
                                                ints3.put(var22, var42);
                                                var22 += var15;
                                                var38 += var0;
                                                var9 += 1;
                                            }
                                        }
                                        var16 += var12;
                                        var20 += var21;
                                        var19 += var18;
                                        var9 = var16 >> device_config::FIXED_POINT_SHIFT;
                                        var11 = var20 >> device_config::FIXED_POINT_SHIFT;
                                        var24 = var19 >> device_config::FIXED_POINT_SHIFT;
                                    }
                                }
                            }
                            racing_game::um_a_171(
                                game_engine::GRAPHICS.get(),
                                ints3.clone(),
                                0,
                                var15,
                                var2,
                                var26,
                                var15,
                                var4,
                                true,
                            );
                        }
                    }
                }
            }
        }
    }
}

pub fn um_a_84(var0: i32, var1: i32, var2: i32, var3: i32) -> i32 {
    return um_a_101(var0, var1, 1, var3, false);
}

pub fn um_a_101(mut var0: i32, mut var1: i32, var2: i32, mut var3: i32, var4: bool) -> i32 {
    let mut var5: Ref<UCls_c> = Ref::<UCls_c>::NULL;
    if ({
        var5 = um_a_136(um_a_110(var0, var1, false, var4));
        var5.clone()
    })
    .is_null()
    {
        return 0;
    }
    if var5.u_z_a.get() {
        var1 = var5.u_as_a.len() >> 2;
        if var3 > game_engine::FIXED_ONE.get() {
            var3 = game_engine::FIXED_ONE.get();
        }
        var1 = game_engine::fixed_to_int(var1 * var3 - (game_engine::FIXED_ONE.get() >> 1) - 1);
        var0 = var5.u_as_a.at((var1 << 2) + var2) as i32;
    } else {
        var0 = game_engine::fixed_to_int(var5.u_as_a.at(var2) as i32 * var3);
    }
    return var0;
}

pub fn um_a_63() {
    u_i_c.set(0);
    u_z_c.set(false);
    u_i_d.set(-1);
}

pub fn um_a_72(var0: i32) {
    u_i_c.set(var0);
}

pub fn um_a_121(var0: i32, var1: bool, var2: i32) {
    u_i_c.set(var0);
    u_z_c.set(var1);
    u_i_d.set(var2);
    if var2 != -1 {
        if u_i_d.get() < 0 {
            u_i_d.set(0);
            return;
        }
        if u_i_d.get() > 255 {
            u_i_d.set(255);
        }
    }
}

impl Ref<UCls_c> {
    pub fn init(&self, var0: bool) {
        self.u_z_a.set(var0);
    }
}
