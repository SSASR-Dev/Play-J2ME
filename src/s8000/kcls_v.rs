use super::*;
use crate::rt::{self, *};

pub static k_z_b: J<bool> = J::new(false);
pub static k_hashtable_a: J<Hashtable> = J::new(Hashtable::NULL);
pub static k_i_b: J<i32> = J::new(0);
pub static k_i_c: J<i32> = J::new(0);

pub fn init_statics() {}

#[derive(Default)]
pub struct KCls_v {
    pub k_ab_a: J<Arr<i8>>,
    pub k_aai_a: J<Arr<Arr<i32>>>,
    pub k_aaimage_a: J<Arr<Arr<Image>>>,
    pub k_as_a: J<Arr<i16>>,
    pub k_as_b: J<Arr<i16>>,
    pub k_i_a: J<i32>,
    pub k_z_a: J<bool>,
}

impl KCls_v {
    pub fn alloc() -> Ref<KCls_v> {
        Ref::from(KCls_v::default())
    }
}

pub fn km_a_260(var0: bool) {
    if !k_hashtable_a.get().is_null() {
        km_a_189(Integer::NULL, 3);
    } else {
        k_hashtable_a.set(Hashtable::new_0());
        k_z_b.set(true);
    }
}

pub fn km_a_191(var0: Integer, var1: Ref<KCls_v>) {
    if k_hashtable_a.get().is_null() {
        km_a_189(Integer::NULL, 0);
    } else if var1.is_null() {
        km_a_189(var0.clone(), 1);
    } else {
        if !k_hashtable_a.get().put(var0.clone(), var1.clone()).is_null() {
            km_a_189(var0.clone(), 2);
        }
    }
}

pub fn km_a_188(var0: Integer) -> Ref<KCls_v> {
    if k_hashtable_a.get().is_null() {
        km_a_189(Integer::NULL, 0);
        return Ref::<KCls_v>::NULL;
    } else {
        return k_hashtable_a.get().get(var0.clone().into()).cast::<Ref<KCls_v>>();
    }
    unreachable!()
}

pub fn km_b_442(var0: Integer) -> Ref<KCls_v> {
    if k_hashtable_a.get().is_null() {
        km_a_189(Integer::NULL, 0);
        return Ref::<KCls_v>::NULL;
    } else {
        return k_hashtable_a.get().remove(var0.clone().into()).cast::<Ref<KCls_v>>();
    }
    unreachable!()
}

pub fn km_a_149(mut var0: i32, var1: i32, var2: bool, var3: bool) -> Integer {
    var0 = (var0 << 10) + var1 + ((if var2 { 1 } else { 0 }) << 30) + ((if var3 { 1 } else { 0 }) << 31);
    return Integer::new_1(var0);
}

pub fn km_a_189(var0: Integer, var1: i32) {
    if !var0.is_null() {}
}

pub fn um_a_186(var0: Ref<KCls_v>, var1: i32, var2: i32, param3: bool) -> i32 {
    let mut var3: i32 = if param3 { 1 } else { 0 };
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    if var3 != 0 {
        sprite = racing_game::u_aol_b.at(var1);
    } else {
        sprite = racing_game::MENU_SPRITES.at(var1);
    }
    if var0.k_aai_a.get().is_null() {
        var0.k_aai_a.set(Arr::<Arr<i32>>::new(sprite.palette_count.get()));
    }
    var3 = 0;
    if var2 >= 0 && var2 < var0.k_aai_a.len() && var0.k_aai_a.at(var2).is_null() {
        if var0.k_aai_a.at(var2).is_null() {
            var0.k_aai_a.put(var2, Arr::<i32>::new(sprite.palettes.at(var2).len()));
            arraycopy(&sprite.palettes.at(var2), 0, &var0.k_aai_a.at(var2), 0, sprite.palettes.at(var2).len());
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

pub fn km_a_240(image: Image, var1: i32) -> Image {
    match attempt(|| {
        let ints: Arr<i32> = Arr::<i32>::new(image.get_width() * image.get_height());
        image.get_rgb(ints.clone(), 0, image.get_width(), 0, 0, image.get_width(), image.get_height());
        let length: i32 = ints.len();
        for var4 in 0..length {
            ints.put(var4, ints.at(var4) + var1);
        }
        return Some(rt::image_create_rgb_image_4(ints.clone(), image.get_width(), image.get_height(), true));
    }) {
        Ok(Some(v_)) => return v_,
        Ok(None) => {}
        Err(_) => {
            return Image::NULL;
        }
    }
    unreachable!()
}

pub fn um_a_81(var0: i32, var1: i32, var2: i32) {
    um_a_113(var0, var1, Arr::<i32>::NULL, var2, false, k_z_b.get());
}

pub fn um_a_113(mut var0: i32, mut var1: i32, mut ints: Arr<i32>, mut var3: i32, param4: bool, mut var5: bool) {
    let mut var4: i32 = if param4 { 1 } else { 0 };
    if var5 {
        if var3 > 0 {
            var5 = var5;
            var4 = var4;
            var3 = var3;
            ints = ints.clone();
            var1 = var1;
            var0 = var0;
            let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
            if var4 != 0 {
                sprite = racing_game::u_aol_b.at(var0);
            } else {
                sprite = racing_game::MENU_SPRITES.at(var0);
            }
            let palette_count: i32 = sprite.palette_count.get();
            for var8 in 0..palette_count {
                let mut var9: i32 = var8;
                if !ints.is_null() {
                    var9 = ints.at(0);
                }
                let mut var10: Ref<KCls_v> = Ref::<KCls_v>::NULL;
                if ({
                    var10 = km_a_188(km_a_149(var0, var1, false, var4 != 0));
                    var10.clone()
                })
                .is_null()
                {
                    ({
                        var10 = {
                            let o_ = KCls_v::alloc();
                            o_.init(var5);
                            o_
                        };
                        var10.clone()
                    })
                    .k_as_a
                    .set(Arr::<i16>::new(var3 << 2));
                    var10.k_aaimage_a.set(Arr::<Arr<Image>>::new(palette_count));
                }
                let shorts: Arr<i16> = var10.k_as_a.get();
                let images: Arr<Arr<Image>> = var10.k_aaimage_a.get();
                if !var10.k_aaimage_a.at(var9).is_null() {
                    break;
                }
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
                sprite.um_a_72(var9);
                if !ints.is_null() {
                    sprite.um_a_72(ints.at(0));
                }
                let var22: i32 = -var15;
                let var23: i32 = -var16;
                let var24: i32 = var22;
                let g2: Graphics = g.clone();
                sprite.um_a_163(g2.clone(), var14, var24, var23, 0, 0, 0);
                if var0 == 53 {
                    racing_game::get_image_rgb(
                        km_a_240(image.clone(), 0x60000000),
                        racing_game::u_ai_r.get(),
                        0,
                        var17,
                        0,
                        0,
                        var17,
                        var18,
                    );
                } else if var0 == 32 {
                    racing_game::get_image_rgb(
                        km_a_240(image.clone(), -1157627904),
                        racing_game::u_ai_r.get(),
                        0,
                        var17,
                        0,
                        0,
                        var17,
                        var18,
                    );
                } else {
                    racing_game::get_image_rgb(image.clone(), racing_game::u_ai_r.get(), 0, var17, 0, 0, var17, var18);
                }
                let ints3: Arr<i32> = Arr::<i32>::new(var17 * var18);
                images.put(var9, Arr::<Image>::new(var3));
                for var27 in 0..var3 {
                    let var28: i32 = (({
                        var16 = var27 + 1;
                        var16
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
                    shorts.put(var27 << 2, var29 as i16);
                    shorts.put((var27 << 2) + 1, var30 as i16);
                    shorts.put((var27 << 2) + 2, game_engine::fixed_to_int(ints2.at(0) * var28) as i16);
                    shorts.put((var27 << 2) + 3, game_engine::fixed_to_int(ints2.at(1) * var28) as i16);
                    for var31 in 0..var30 {
                        for var32 in 0..var29 {
                            var15 = (({
                                var16 = var32 - (var29 >> 1);
                                var16
                            }) << device_config::FIXED_POINT_SHIFT)
                                / var28
                                + (var17 >> 1);
                            let mut var33: i32 = 0;
                            var16 = (({
                                var33 = var31 - (var30 >> 1);
                                var33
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
                    images.at(var9).put(var27, rt::image_create_rgb_image_4(ints3.clone(), var29, var30, true));
                }
                km_a_191(km_a_149(var0, var1, false, var4 != 0), var10.clone());
                if !ints.is_null() {
                    break;
                }
            }
        }
    } else {
        let var34: bool = var5;
        let var35: bool = var4 != 0;
        ints = ints.clone();
        var1 = var1;
        var0 = var0;
        let mut var36: Ref<KCls_v> = Ref::<KCls_v>::NULL;
        if ({
            var36 = km_a_188(km_a_149(var0, var1, false, var35));
            var36.clone()
        })
        .is_null()
        {
            var36 = {
                let o_ = KCls_v::alloc();
                o_.init(var34);
                o_
            };
        }
        let mut sprite2: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
        if var35 {
            sprite2 = racing_game::u_aol_b.at(var0);
        } else {
            sprite2 = racing_game::MENU_SPRITES.at(var0);
        }
        let mut var38: i32 = 0;
        if !sprite2.u_ab_g.get().is_null() {
            if ints.is_null() {
                {
                    let mut var39: i32 = 0;
                    while var39 < sprite2.palette_count.get() {
                        var38 = um_a_186(var36.clone(), var0, var39, var35);
                        var39 += 1;
                    }
                }
            } else {
                for var40 in 0..ints.len() {
                    var38 = um_a_186(var36.clone(), var0, ints.at(var40), var35);
                }
            }
        }
        let mut var41: i32 = 0;
        let mut ints4: Arr<i32> = Arr::<i32>::new(4);
        sprite2.um_a_211(ints4.clone(), var1, 0, 0, 0);
        let var43: i32 = ints4.at(0);
        let var44: i32 = ints4.at(1);
        let var45: i32 = ints4.at(2) - ints4.at(0);
        let var46: i32 = ints4.at(3) - ints4.at(1);
        ints4 = Arr::<i32>::new(var45 * var46);
        for var47 in 0..ints4.len() {
            ints4.put(var47, var38);
        }
        let var48: i32 = sprite2.u_ab_c.at(var1) as i32;
        let mut var49: i32 = sprite2.u_as_c.at(var1) as i32;
        for var50 in 0..var48 {
            let mut var51: i32 = sprite2.u_ab_d.at(var49) as i32 & 255;
            if sprite2.u_ab_h.at(var51) as i32 == 0 {
                let var52: i32 = sprite2.u_as_d.at(var49) as i32 - var43;
                let var53: i32 = sprite2.u_as_e.at(var49) as i32 - var44;
                let var54: i32 = sprite2.u_ab_e.at(var49) as i32;
                let var55: i32 = sprite2.u_ab_a.at(var51) as i32;
                let mut var56: i32 = sprite2.u_ab_b.at(var51) as i32;
                let var57: bool = var54 & 1 != 0;
                let var58b: bool = var54 & 2 != 0;
                let mut var58: i32 = 0;
                if !sprite2.u_ab_g.get().is_null() {
                    var41 = var51;
                    let sprite3: Ref<animated_sprite::AnimatedSprite> = sprite2.clone();
                    var51 = var41;
                    let mut var60: i32 = sprite2.u_ai_b.at(var51);
                    let var61: i32 = sprite3.um_b_243(var41);
                    var4 = sprite3.um_c_279(var41);
                    let bytes: Arr<i8> = sprite3.u_ab_g.get();
                    let mut var63: i32 = 0;
                    if ({
                        var51 = var61 * var4;
                        var51
                    }) > racing_game::u_ai_r.len()
                    {}
                    let ints5: Arr<i32> = racing_game::u_ai_r.get();
                    if sprite3.u_s_a.get() as i32 == 25840 {
                        while var63 < var51 {
                            let mut var65: i32 = 0;
                            let var66: i32 = ({
                                var65 = bytes.at(post_inc(&mut var60)) as i32 & 255;
                                var65
                            }) & sprite3.u_i_e.get();
                            var65 >>= sprite3.u_i_f.get();
                            while post_dec(&mut var65) >= 0 {
                                ints5.put(post_inc(&mut var63), var66);
                            }
                        }
                    } else if sprite3.u_s_a.get() as i32 == 10225 {
                        while var63 < var51 {
                            let mut var67: i32 = 0;
                            if ({
                                var67 = bytes.at(post_inc(&mut var60)) as i32 & 255;
                                var67
                            }) > 127
                            {
                                let var68: i32 = bytes.at(post_inc(&mut var60)) as i32 & 255;
                                var67 -= 128;
                                while post_dec(&mut var67) > 0 {
                                    ints5.put(post_inc(&mut var63), var68);
                                }
                            } else {
                                ints5.put(post_inc(&mut var63), var67);
                            }
                        }
                    } else if sprite3.u_s_a.get() as i32 == 22258 {
                        while var63 < var51 {
                            let mut var69: i32 = 0;
                            if ({
                                var69 = bytes.at(post_inc(&mut var60)) as i32 & 255;
                                var69
                            }) > 127
                            {
                                var69 -= 128;
                                while post_dec(&mut var69) > 0 {
                                    ints5.put(post_inc(&mut var63), bytes.at(post_inc(&mut var60)) as i32 & 255);
                                }
                            } else {
                                let var70: i32 = bytes.at(post_inc(&mut var60)) as i32 & 255;
                                while post_dec(&mut var69) > 0 {
                                    ints5.put(post_inc(&mut var63), var70);
                                }
                            }
                        }
                    } else if sprite3.u_s_a.get() as i32 == 5632 {
                        while var63 < var51 {
                            let var71: i32 = bytes.at(post_inc(&mut var60)) as i32;
                            ints5.put(post_inc(&mut var63), var71 >> 4 & 15);
                            ints5.put(post_inc(&mut var63), var71 & 15);
                        }
                    } else if sprite3.u_s_a.get() as i32 == 1024 {
                        while var63 < var51 {
                            let var72: i32 = bytes.at(post_inc(&mut var60)) as i32;
                            ints5.put(post_inc(&mut var63), var72 >> 6 & 3);
                            ints5.put(post_inc(&mut var63), var72 >> 4 & 3);
                            ints5.put(post_inc(&mut var63), var72 >> 2 & 3);
                            ints5.put(post_inc(&mut var63), var72 & 3);
                        }
                    } else if sprite3.u_s_a.get() as i32 == 512 {
                        while var63 < var51 {
                            let var73: i32 = bytes.at(post_inc(&mut var60)) as i32;
                            ints5.put(post_inc(&mut var63), var73 >> 7 & 1);
                            ints5.put(post_inc(&mut var63), var73 >> 6 & 1);
                            ints5.put(post_inc(&mut var63), var73 >> 5 & 1);
                            ints5.put(post_inc(&mut var63), var73 >> 4 & 1);
                            ints5.put(post_inc(&mut var63), var73 >> 3 & 1);
                            ints5.put(post_inc(&mut var63), var73 >> 2 & 1);
                            ints5.put(post_inc(&mut var63), var73 >> 1 & 1);
                            ints5.put(post_inc(&mut var63), var73 & 1);
                        }
                    } else {
                    }
                    var41 = 1;
                } else if !sprite2.u_aaimage_a.get().is_null()
                    && !sprite2.u_aaimage_a.at(sprite2.um_e_316()).is_null()
                    && !sprite2.u_aaimage_a.at(sprite2.um_e_316()).at(var51).is_null()
                {
                    racing_game::get_image_rgb(
                        sprite2.u_aaimage_a.at(sprite2.um_e_316()).at(var51),
                        racing_game::u_ai_r.get(),
                        0,
                        var55,
                        0,
                        0,
                        var55,
                        var56,
                    );
                    var41 = 0;
                }
                let mut var74: i32 = 0;
                let mut var75: i32 = 0;
                let mut var76: i32 = 0;
                if var58b {
                    var75 = var56 - 1;
                    var58 = -1;
                    var76 = -1;
                } else {
                    var75 = 0;
                    var58 = var56;
                    var76 = 1;
                }
                while var75 != var58 {
                    var56 = (var53 + var75) * var45 + var52;
                    if !var57 {
                        {
                            let mut var77: i32 = var55;
                            while post_dec(&mut var77) > 0 {
                                if var41 != 0 {
                                    if racing_game::u_ai_r.at(var74) != var38 {
                                        ints4.put(var56, racing_game::u_ai_r.at(var74));
                                    }
                                } else if racing_game::u_ai_r.at(var74) & -16777216 != 0 {
                                    ints4.put(var56, racing_game::u_ai_r.at(var74));
                                }
                                var74 += 1;
                                var56 += 1;
                            }
                        }
                    } else {
                        var74 += var55 - 1;
                        for var78 in 0..var55 {
                            if var41 != 0 {
                                if racing_game::u_ai_r.at(var74 - var78) != var38 {
                                    ints4.put(var56, racing_game::u_ai_r.at(var74 - var78));
                                }
                            } else if racing_game::u_ai_r.at(var74 - var78) & -16777216 != 0 {
                                ints4.put(var56, racing_game::u_ai_r.at(var74 - var78));
                            }
                            var56 += 1;
                        }
                        var74 += 1;
                    }
                    var75 += var76;
                }
                var49 += 1;
            }
        }
        if var41 != 0 {
            if var36.k_ab_a.get().is_null() {
                var36.k_ab_a.set(Arr::<i8>::new(ints4.len()));
                for var79 in 0..ints4.len() {
                    var36.k_ab_a.put(var79, ints4.at(var79) as i8);
                }
            }
            if ints.is_null() {
                {
                    let mut var80: i32 = 0;
                    while var80 < sprite2.palette_count.get() {
                        um_a_186(var36.clone(), var0, var80, var35);
                        var80 += 1;
                    }
                }
            } else {
                for var81 in 0..ints.len() {
                    um_a_186(var36.clone(), var0, ints.at(var81), var35);
                }
            }
        }
        var36.k_as_a.set(Arr::<i16>::new(4));
        var36.k_as_a.put(0, var45 as i16);
        var36.k_as_a.put(1, var46 as i16);
        var36.k_as_a.put(2, var43 as i16);
        var36.k_as_a.put(3, var44 as i16);
        km_a_191(km_a_149(var0, var1, false, var35), var36.clone());
    }
}

pub fn um_a_78(var0: i32, var1: i32) {
    km_c_530(53, 0, Arr::<i32>::NULL, -1, false, k_z_b.get());
}

pub fn um_b_252(var0: i32, var1: i32, var2: i32) {
    km_c_530(var0, var1, Arr::<i32>::NULL, var2, false, k_z_b.get());
}

pub fn km_c_530(var0: i32, var1: i32, ints: Arr<i32>, var3: i32, var4: bool, var5: bool) {
    let var6: Ref<KCls_v> = {
        let o_ = KCls_v::alloc();
        o_.init(var5);
        o_
    };
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    let var8: i32 = ({
        sprite = racing_game::MENU_SPRITES.at(var0);
        sprite.clone()
    })
    .um_a_67(var1);
    var6.k_i_a.set(var8);
    var6.k_as_b.set(Arr::<i16>::new(var8 * 5));
    for var9 in 0..var8 {
        let var10: i32 = sprite.um_d_305(var1, var9);
        um_a_113(var0, var10, Arr::<i32>::NULL, var3, false, var5);
        var6.k_as_b.get().put(var9 * 5, sprite.um_a_77(var1, var9) as i16);
        var6.k_as_b.get().put(var9 * 5 + 1, sprite.um_d_300(sprite.k_as_s.at(var1) as i32 + var9) as i16);
        var6.k_as_b.get().put(var9 * 5 + 2, sprite.um_e_319(sprite.k_as_s.at(var1) as i32 + var9) as i16);
        var6.k_as_b.put(var9 * 5 + 3, sprite.k_ab_G.at(sprite.k_as_s.at(var1) as i32 + var9) as i16);
        var6.k_as_b.put(var9 * 5 + 4, var10 as i16);
    }
    km_a_191(km_a_149(var0, var1, true, false), var6.clone());
}

pub fn um_b_249(var0: i32, mut var1: i32) {
    let var2: bool = false;
    var1 = var1;
    km_b_442(km_a_149(var0, var1, false, false));
}

pub fn um_c_285(mut var0: i32, mut var1: i32) {
    let var2: bool = false;
    var1 = var1;
    var0 = var0;
    let mut var3: Ref<KCls_v> = Ref::<KCls_v>::NULL;
    if !({
        var3 = km_a_188(km_a_149(var0, var1, true, false));
        var3.clone()
    })
    .is_null()
    {
        {
            let mut var4: i32 = 0;
            while var4 < var3.k_i_a.get() {
                km_b_442(km_a_149(var0, var3.k_as_b.at(var4 * 5 + 4) as i32, false, false));
                var4 += 1;
            }
        }
        km_b_442(km_a_149(var0, var1, true, false));
    }
}

pub fn um_a_97(var0: i32, mut var1: i32, mut var2: i32, mut var3: i32, var4: i32, var5: i32, param6: bool) {
    let mut var6: i32 = if param6 { 1 } else { 0 };
    let mut var7: Ref<KCls_v> = Ref::<KCls_v>::NULL;
    if ({
        var7 = km_a_188(km_a_149(var0, var1, false, var6 != 0));
        var7.clone()
    })
    .is_null()
    {
    } else {
        if var7.k_z_a.get() {
            let var8: i32 = var5;
            let var9: i32 = var4;
            let var10: i32 = var3;
            var1 = var2;
            let var11: Ref<KCls_v> = var7.clone();
            let mut images: Arr<Image> = Arr::<Image>::NULL;
            var6 = ({
                images = var7.k_aaimage_a.at(k_i_b.get());
                images.clone()
            })
            .len();
            if var1 > game_engine::FIXED_ONE.get() {
                var1 = game_engine::FIXED_ONE.get();
            }
            let mut var13: i32 = 0;
            var6 = ({
                var13 = game_engine::fixed_to_int(var6 * var1 - (game_engine::FIXED_ONE.get() >> 1) - 1);
                var13
            }) << 2;
            let shorts: Arr<i16> = var11.k_as_a.get();
            var2 = var10 + shorts.at(var6 + 2) as i32;
            var3 = var9 + shorts.at(var6 + 3) as i32;
            let mut image: Image = Image::NULL;
            game_engine::draw_region(
                {
                    image = images.at(var13);
                    image.clone()
                },
                0,
                0,
                image.get_width(),
                image.get_height(),
                animated_sprite::u_ai_c.at(var8),
                var2,
                var3,
                20,
            );
        }
    }
}

pub fn km_a_129(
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
) -> bool {
    let mut var10: Ref<KCls_v> = Ref::<KCls_v>::NULL;
    if ({
        var10 = km_a_188(km_a_149(var0, var1, true, var8));
        var10.clone()
    })
    .is_null()
    {
        return true;
    }
    let mut var11: bool = false;
    let mut var12: i32 = 0;
    {
        let mut var13: i32 = 0;
        while var13 < var10.k_i_a.get() {
            var12 += var10.k_as_b.at(var13 * 5) as i32;
            var13 += 1;
        }
    }
    let mut var14: i32 = 0;
    var6 = var6 * var12 / var7;
    {
        let mut var15: i32 = 0;
        while var15 < var10.k_i_a.get() {
            if ({
                var6 -= var10.k_as_b.at(var15 * 5) as i32;
                var6
            }) < 0
            {
                var14 = var15;
                break;
            }
            var15 += 1;
        }
    }
    if var14 > var12 - 1 {
        var14 = var12 - 1;
        var11 = true;
    }
    if var9 {
        k_i_c.set(255 - var14 * 255 / 12);
    }
    var7 = game_engine::fixed_to_int(var10.k_as_b.at(var14 * 5 + 1) as i32 * var2);
    var6 = game_engine::fixed_to_int(var10.k_as_b.at(var14 * 5 + 2) as i32 * var2);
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
    let var16: i32 = var10.k_as_b.at(var14 * 5 + 4) as i32;
    um_a_97(var0, var16, var2, var3, var4, var10.k_as_b.at(var14 * 5 + 3) as i32 ^ var5, var8);
    return var11;
}

pub fn km_b_407() {
    k_i_b.set(0);
    k_i_c.set(-1);
}

pub fn km_a_162(var0: i32, var1: bool, var2: i32) {
    k_i_b.set(var0);
    k_i_c.set(var2);
    if var2 != -1 {
        if k_i_c.get() < 0 {
            k_i_c.set(0);
            return;
        }
        if k_i_c.get() > 255 {
            k_i_c.set(255);
        }
    }
}

pub fn km_a_128(
    var0: i32,
    var1: i32,
    mut var2: i32,
    mut var3: i32,
    var4: i32,
    mut var5: i32,
    mut var6: i32,
    var7: i32,
    var8: bool,
    var9: bool,
) {
    let var10: Ref<KCls_v> = km_a_188(km_a_149(56, var1, true, false));
    let mut var11: i32 = 0;
    var11 = var3 % var10.k_i_a.get();
    var2 = game_engine::fixed_to_int(var10.k_as_b.at(var11 * 5 + 1) as i32 * var4);
    var3 = game_engine::fixed_to_int(var10.k_as_b.at(var11 * 5 + 2) as i32 * var4);
    if var7 & 1 != 0 {
        var5 -= var2;
    } else {
        var5 += var2;
    }
    if var7 & 2 != 0 {
        var6 -= var3;
    } else {
        var6 += var3;
    }
    let var12: i32 = var10.k_as_b.at(var11 * 5 + 4) as i32;
    um_a_97(56, var12, var4, var5, var6, var10.k_as_b.at(var11 * 5 + 3) as i32 ^ var7, false);
}

impl Ref<KCls_v> {
    pub fn init(&self, var0: bool) {
        self.k_z_a.set(var0);
    }
}
