use super::*;
use crate::rt::{self, *};

pub static GRAPHICS: J<Graphics> = J::new(Graphics::NULL);
pub static SCREEN_GRAPHICS: J<Graphics> = J::new(Graphics::NULL);
pub static IS_PAUSED: J<bool> = J::new(false);
pub static LOOP_STATE: J<i32> = J::new(0);
pub static FRAME_START_TIME_MS: J<i64> = J::new(0);
pub static LAST_PAINT_TIME_MS: J<i64> = J::new(0);
pub static HAS_JUST_RESUMED: J<bool> = J::new(false);
pub static k_i_fb: J<i32> = J::new(0);
pub static k_i_fc: J<i32> = J::new(0);
pub static k_display_a: J<Display> = J::new(Display::NULL);
pub static k_z_a: J<bool> = J::new(false);
pub static k_mIDlet_a: J<MIDlet> = J::new(MIDlet::NULL);
pub static k_i_fe: J<i32> = J::new(0);
pub static u_j_d: J<i64> = J::new(0);
pub static u_i_c2: J<i32> = J::new(0);
pub static u_i_d2: J<i32> = J::new(0);
pub static u_oo_a: J<Ref<racing_game::RacingGame>> = J::new(Ref::<racing_game::RacingGame>::NULL);
pub static u_ab_f: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_ab_a: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_i_m: J<i32> = J::new(0);
pub static u_hashtable_a: J<Hashtable> = J::new(Hashtable::NULL);
pub static u_hashtable_b: J<Hashtable> = J::new(Hashtable::NULL);
pub static FIXED_ONE: J<i32> = J::new(0);
pub static FIXED_HALF: J<i32> = J::new(0);
pub static RANDOM: J<Random> = J::new(Random::NULL);
pub static INTERSECTION_X: J<i32> = J::new(0);
pub static INTERSECTION_Y: J<i32> = J::new(0);
pub static COS_TABLE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static ATAN_TABLE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub const ANGLE_FULL_CIRCLE: i32 = 2048;
pub const ANGLE_90: i32 = 512;
pub const ANGLE_180: i32 = 1024;
pub const ANGLE_270: i32 = 1536;
pub const ANGLE_360: i32 = 2048;
pub static MAYBE_ANGLE_UNITS_PER_DEGREE: J<i32> = J::new(0);
pub static u_aai_a: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_str_b: J<JStr> = J::new(JStr::NULL);
pub static u_inputStream_a: J<InputStream> = J::new(InputStream::NULL);
pub static u_i_o: J<i32> = J::new(0);
pub static u_s_a: J<i16> = J::new(0);
pub static u_ai_c: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_s_b: J<i16> = J::new(0);
pub static u_as_a: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_i_p: J<i32> = J::new(0);
pub static u_i_j2: J<i32> = J::new(0);
pub static u_z_c: J<bool> = J::new(false);
pub static u_ab_b: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_aab_a: J<Arr<Arr<i8>>> = J::new(Arr::<Arr<i8>>::NULL);
pub static u_j_e: J<i64> = J::new(0);
pub static u_i_q: J<i32> = J::new(0);
pub static u_i_r: J<i32> = J::new(0);
pub static u_str_a: J<JStr> = J::new(JStr::NULL);
pub static u_ab_c: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_ai_d: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_astr_a: J<Arr<JStr>> = J::new(Arr::<JStr>::NULL);
pub static u_recordStore_a: J<RecordStore> = J::new(RecordStore::NULL);
pub static u_i_s: J<i32> = J::new(0);
pub static u_ai_e: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_image_b: J<Image> = J::new(Image::NULL);

pub fn init_statics() {
    GRAPHICS.set(Graphics::NULL);
    SCREEN_GRAPHICS.set(Graphics::NULL);
    k_i_fb.set(device_config::SCREEN_WIDTH.get());
    k_i_fc.set(device_config::SCREEN_HEIGHT.get());
    FIXED_HALF.set(FIXED_ONE.assign(4096) >> 1);
    MAYBE_ANGLE_UNITS_PER_DEGREE.set(fixed_divide(2048, 360));
    u_aai_a.set(Arr::fill(2, || Arr::<i32>::new(2)));
    u_str_a.set(jstr("UTF-8"));
}

pub fn resize_statics() {
    k_i_fb.set(device_config::SCREEN_WIDTH.get());
    k_i_fc.set(device_config::SCREEN_HEIGHT.get());
}

pub fn map_key(var0: bool, var1: i32, var2: i32) {
    let var3: Integer = Integer::new_1(var1);
    let table: Hashtable = u_hashtable_a.get();
    if !u_hashtable_a.get().get(var3.clone().into()).cast::<Integer>().is_null() {
        table.remove(var3.clone().into());
    }
    table.put(var3.clone(), Integer::new_1(var2));
}

pub fn translate_key_code(var0: i32) -> i8 {
    let var1: Integer = Integer::new_1(var0);
    if u_hashtable_a.get().is_null() {
        return 0;
    } else {
        let mut var2: Integer = Integer::NULL;
        if !({
            var2 = u_hashtable_a.get().get(var1.clone().into()).cast::<Integer>();
            var2.clone()
        })
        .is_null()
        {
            return var2.byte_value();
        } else {
            return if !({
                var2 = u_hashtable_b.get().get(var1.clone().into()).cast::<Integer>();
                var2.clone()
            })
            .is_null()
            {
                var2.byte_value()
            } else {
                0
            };
        }
    }
    unreachable!()
}

pub fn um_h_346() {
    if !u_ab_f.get().is_null() && !u_ab_a.get().is_null() {
        for var0 in 0..24 {
            u_ab_f.put(var0, 0);
            u_ab_a.put(var0, 0);
        }
        return;
    }
}

pub fn is_key_held(var0: i32) -> bool {
    return u_ab_f.at(var0) as i32 > 0;
}

pub fn get_just_pressed_key() -> i32 {
    {
        let mut var0: i32 = 24;
        while pre_dec(&mut var0) >= 0 {
            if u_ab_f.at(var0) as i32 == 1 {
                return var0;
            }
        }
        return -1;
    }
    unreachable!()
}

pub fn get_just_released_key() -> i32 {
    {
        let mut var0: i32 = 24;
        while pre_dec(&mut var0) >= 0 {
            if (u_ab_f.at(var0) as i32) < 0 {
                return var0;
            }
        }
        return -1;
    }
    unreachable!()
}

pub fn is_key_just_pressed(var0: i32) -> bool {
    return u_ab_f.at(var0) as i32 == 1;
}

pub fn is_key_just_released(var0: i32) -> bool {
    return (u_ab_f.at(var0) as i32) < 0;
}

pub fn um_a_150(text: JStr, var1: i32, var2: i32) {
    um_a_144(text.clone());
    COS_TABLE.set(um_a_68(0).cast::<Arr<i32>>());
    um_a_68(1);
    close_pack_stream();
}

pub fn fixed_to_int(var0: i32) -> i32 {
    return var0 + (FIXED_ONE.get() >> 1) >> device_config::FIXED_POINT_SHIFT;
}

pub fn have_same_sign(var0: i64, var1: i64) -> bool {
    return var0 ^ var1 >= 0;
}

pub fn random_range(var0: i32, var1: i32) -> i32 {
    if var1 != var0 {
        let mut var2: i32 = 0;
        if ({
            var2 = RANDOM.get().next_int_0();
            var2
        }) < 0
        {
            var2 = -var2;
        }
        return var0 + var2 % (var1 - var0);
    } else {
        return var1;
    }
    unreachable!()
}

pub fn cos(mut var0: i32) -> i32 {
    if var0 < 0 {
        var0 = -var0;
    }
    if ({
        var0 = var0 & 2047;
        var0
    }) <= ANGLE_90
    {
        return COS_TABLE.at(var0);
    } else if var0 < ANGLE_180 {
        var0 = ANGLE_180 - var0;
        return -COS_TABLE.at(var0);
    } else if var0 <= ANGLE_270 {
        var0 -= ANGLE_180;
        return -COS_TABLE.at(var0);
    } else {
        var0 = ANGLE_360 - var0;
        return COS_TABLE.at(var0);
    }
    unreachable!()
}

pub fn tan(var0: i32) -> i32 {
    let mut var1: i32 = 0;
    return if ({
        var1 = cos(var0);
        var1
    }) == 0
    {
        i32::MAX
    } else {
        (cos(ANGLE_90 - var0) << device_config::FIXED_POINT_SHIFT) / var1
    };
}

pub fn find_angle_for_tan(var0: i32, var1: i32, var2: i32) -> i32 {
    for var3 in var0..var1 {
        if tan(var3) <= var2 && var2 < tan(var3 + 1) {
            return var3;
        }
    }
    if var0 == ANGLE_90 || var1 == ANGLE_90 {
        return ANGLE_90;
    } else {
        return if var0 != ANGLE_270 && var1 != ANGLE_270 { 0 } else { ANGLE_270 };
    }
    unreachable!()
}

pub fn um_a_77(var0: i32, var1: i32) -> i32 {
    if var0 > 0 {
        if var1 > 0 {
            return find_angle_for_tan(0, ANGLE_90, var1 * FIXED_ONE.get() / var0);
        } else {
            return if var1 == 0 { 0 } else { find_angle_for_tan(ANGLE_270, ANGLE_360, var1 * FIXED_ONE.get() / var0) };
        }
    } else if var0 == 0 {
        if var1 > 0 {
            return ANGLE_90;
        } else {
            return if var1 == 0 { 0 } else { ANGLE_270 };
        }
    } else if var1 > 0 {
        return find_angle_for_tan(ANGLE_90, ANGLE_180, var1 * FIXED_ONE.get() / var0);
    } else {
        return if var1 == 0 { ANGLE_180 } else { find_angle_for_tan(ANGLE_180, ANGLE_270, var1 * FIXED_ONE.get() / var0) };
    }
    unreachable!()
}

pub fn atan2(mut var0: i32, mut var1: i32) -> i32 {
    if ATAN_TABLE.get().is_null() {
        ATAN_TABLE.set(Arr::<i32>::new(FIXED_ONE.get() + 1));
        {
            let mut var2: i32 = 0;
            while var2 < FIXED_ONE.get() + 1 {
                ATAN_TABLE.get().put(var2, um_a_77(FIXED_ONE.get(), var2));
                var2 += 1;
            }
        }
    }
    if var0 == 0 {
        if var1 > 0 {
            return ANGLE_90;
        } else {
            return if var1 == 0 { 0 } else { ANGLE_270 };
        }
    } else if var0 > 0 {
        if var1 >= 0 {
            if var0 >= var1 {
                let var3: i32 = var1 * FIXED_ONE.get() / var0;
                return ATAN_TABLE.at(var3);
            } else {
                let var4: i32 = var0 * FIXED_ONE.get() / var1;
                return ANGLE_90 - ATAN_TABLE.at(var4);
            }
        } else {
            var1 = -var1;
            if var0 >= var1 {
                let var5: i32 = var1 * FIXED_ONE.get() / var0;
                return ANGLE_360 - ATAN_TABLE.at(var5);
            } else {
                let var6: i32 = var0 * FIXED_ONE.get() / var1;
                return ANGLE_270 + ATAN_TABLE.at(var6);
            }
        }
    } else {
        var0 = -var0;
        if var1 >= 0 {
            if var0 >= var1 {
                let var7: i32 = var1 * FIXED_ONE.get() / var0;
                return ANGLE_180 - ATAN_TABLE.at(var7);
            } else {
                let var8: i32 = var0 * FIXED_ONE.get() / var1;
                return ANGLE_90 + ATAN_TABLE.at(var8);
            }
        } else {
            var1 = -var1;
            if var0 >= var1 {
                let var9: i32 = var1 * FIXED_ONE.get() / var0;
                return ANGLE_180 + ATAN_TABLE.at(var9);
            } else {
                let var10: i32 = var0 * FIXED_ONE.get() / var1;
                return ANGLE_270 - ATAN_TABLE.at(var10);
            }
        }
    }
    unreachable!()
}

pub fn intersect_segments(var0: i32, var1: i32, mut var2: i32, mut var3: i32, var4: i32, var5: i32, var6: i32, var7: i32) -> i32 {
    let var8: i64 = (var2 - var0) as i64;
    let var9: i64 = (var4 - var6) as i64;
    let mut var10: i32 = 0;
    if var8 < 0 {
        var2 = var2;
        var10 = var0;
    } else {
        var10 = var2;
        var2 = var0;
    }
    if var9 > 0 {
        if var10 < var6 || var4 < var2 {
            return 0;
        }
    } else if var10 < var4 || var6 < var2 {
        return 0;
    }
    let var11: i64 = (var3 - var1) as i64;
    let var12: i64 = (var5 - var7) as i64;
    if var11 < 0 {
        var2 = var3;
        var3 = var1;
    } else {
        var3 = var3;
        var2 = var1;
    }
    if var12 > 0 {
        if var3 < var7 || var5 < var2 {
            return 0;
        }
    } else if var3 < var5 || var7 < var2 {
        return 0;
    }
    let var13: i64 = (var0 - var4) as i64;
    let var14: i64 = (var1 - var5) as i64;
    let var15: i64 = var12 * var13 - var9 * var14;
    let mut var16: i64 = 0;
    if ({
        var16 = var11 * var9 - var8 * var12;
        var16
    }) > 0
    {
        if var15 < 0 || var15 > var16 {
            return 0;
        }
    } else if var15 > 0 || var15 < var16 {
        return 0;
    }
    let var17: i64 = var8 * var14 - var11 * var13;
    if var16 > 0 {
        if var17 < 0 || var17 > var16 {
            return 0;
        }
    } else if var17 > 0 || var17 < var16 {
        return 0;
    }
    if var16 == 0 {
        return -1;
    }
    let mut var18: i64 = 0;
    let mut var19: i64 = if have_same_sign(
        {
            var18 = var15 * var8;
            var18
        },
        var16,
    ) {
        var16 >> 1
    } else {
        -var16 >> 1
    };
    INTERSECTION_X.set((var0 as i64 + (var18 + var19) / var16) as i32);
    var19 = if have_same_sign(
        {
            var18 = var15 * var11;
            var18
        },
        var16,
    ) {
        var16 >> 1
    } else {
        -var16 >> 1
    };
    INTERSECTION_Y.set((var1 as i64 + (var18 + var19) / var16) as i32);
    return 1;
}

pub fn add_int(var0: i32, var1: i32) -> i32 {
    return (var0 as i64 + var1 as i64) as i32;
}

pub fn subtract_int(var0: i32, var1: i32) -> i32 {
    return (var0 as i64 - var1 as i64) as i32;
}

pub fn fixed_multiply(var0: i32, var1: i32) -> i32 {
    return (var0 as i64 * var1 as i64 + (FIXED_ONE.get() >> 1) as i64 >> device_config::FIXED_POINT_SHIFT) as i32;
}

pub fn fixed_divide(var0: i32, var1: i32) -> i32 {
    return (((var0 as i64) << device_config::FIXED_POINT_SHIFT << 1) / var1 as i64 + 1) as i32 >> 1;
}

pub fn intersect_line_with_rect(
    mut var0: i32,
    mut var1: i32,
    mut var2: i32,
    mut var3: i32,
    var4: i32,
    var5: i32,
    mut var6: i32,
    mut var7: i32,
) -> i32 {
    var6 = var4 + var6;
    var7 = var5 + var7;
    if var0 - var2 == 0 {
        if var2 < var4 || var2 > var6 {
            return 0;
        }
        var0 = var2;
        var1 = var5;
        var2 = var2;
        var3 = var7;
    } else {
        let mut var8: i32 = 0;
        if ({
            var8 = fixed_divide(var1 - var3, var0 - var2);
            var8
        }) == 0
        {
            if var3 < var5 || var3 > var7 {
                return 0;
            }
            var0 = var4;
            var1 = var3;
            var2 = var6;
            var3 = var3;
        } else {
            let var9: i32 = -fixed_multiply(var8, var2) + var3;
            var0 = var4;
            if ({
                var1 = fixed_multiply(var8, var4) + var9;
                var1
            }) < var5
                || var1 > var7
            {
                var1 = if var1 < var5 { var5 } else { var7 };
                if ({
                    var0 = fixed_divide(var9 - var1, -var8);
                    var0
                }) < var4
                    || var0 > var6
                {
                    return 0;
                }
            }
            var2 = var6;
            if ({
                var3 = fixed_multiply(var8, var2) + var9;
                var3
            }) < var5
                || var3 > var7
            {
                var3 = if var3 < var5 { var5 } else { var7 };
                if ({
                    var2 = fixed_divide(var9 - var3, -var8);
                    var2
                }) < var4
                    || var2 > var6
                {
                    return 0;
                }
            }
        }
    }
    u_aai_a.at(0).put(0, var0);
    u_aai_a.at(0).put(1, var1);
    u_aai_a.at(1).put(0, var2);
    u_aai_a.at(1).put(1, var3);
    return if var0 == var2 && var1 == var3 { 2 } else { 4 };
}

pub fn um_a_144(text: JStr) {
    if u_str_b.get().is_null() || text.compare_to(u_str_b.get()) != 0 {
        close_pack_stream();
        u_str_b.set(text.clone());
        u_inputStream_a.set(get_resource_stream(text.clone()));
        u_s_a.set(read_short_le() as i16);
        u_as_a.set(Arr::<i16>::new(u_s_b.assign(read_short_le() as i16) as i32));
        {
            let mut var1: i32 = 0;
            while var1 < u_s_b.get() as i32 {
                u_as_a.get().put(var1, read_short_le() as i16);
                var1 += 1;
            }
        }
        u_i_p.set(0);
        read_part_offsets();
    }
}

pub fn get_resource_stream(mut text: JStr) -> InputStream {
    text = text.clone();
    return rt::host_open_1(text.clone());
}

pub fn read_part_offsets() {
    let mut var0: i32 = 0;
    if u_i_p.get() == u_s_b.get() as i32 - 1 {
        var0 = u_s_a.get() as i32 - u_as_a.at(u_i_p.get()) as i32;
    } else {
        var0 = u_as_a.at(u_i_p.get() + 1) as i32 - u_as_a.at(u_i_p.get()) as i32;
    }
    u_ai_c.set(Arr::<i32>::new(var0 + 1));
    for var1 in 0..var0 + 1 {
        u_ai_c.get().put(var1, read_int_le());
    }
}

pub fn close_pack_stream() {
    if !u_inputStream_a.get().is_null() {
        if attempt(|| {
            u_inputStream_a.get().close();
        })
        .is_err()
        {}
        u_inputStream_a.set(InputStream::NULL);
    }
    u_i_o.set(0);
}

pub fn um_w_425(mut var0: i32) -> i32 {
    let mut var1: i32 = u_s_b.get() as i32 - 1;
    while var1 >= 0 && u_as_a.at(var1) as i32 > var0 {
        var1 -= 1;
    }
    if u_i_p.get() != var1 {
        u_i_p.set(var1);
        close_pack_stream();
        if u_i_p.get() == 0 {
            let text: JStr = u_str_b.get();
            u_str_b.set(JStr::NULL);
            um_a_144(text.clone());
        } else {
            u_inputStream_a.set(get_resource_stream(JStr::concat(&[&u_str_b.get(), &jstr("."), &u_i_p.get()])));
            read_part_offsets();
        }
    } else if u_inputStream_a.get().is_null() {
        if u_i_p.get() == 0 {
            let text2: JStr = u_str_b.get();
            u_str_b.set(JStr::NULL);
            um_a_144(text2.clone());
        } else {
            u_inputStream_a.set(get_resource_stream(JStr::concat(&[&u_str_b.get(), &jstr("."), &u_i_p.get()])));
        }
    }
    var0 -= u_as_a.at(u_i_p.get()) as i32;
    var1 = u_ai_c.at(var0);
    var0 = u_ai_c.at(var0 + 1) - u_ai_c.at(var0);
    var1 = var1;
    if u_i_o.get() != var1 {
        if u_i_o.get() > var1 {
            close_pack_stream();
            if u_i_p.get() == 0 {
                u_inputStream_a.set(get_resource_stream(u_str_b.get()));
            } else {
                u_inputStream_a.set(get_resource_stream(JStr::concat(&[&u_str_b.get(), &jstr("."), &u_i_p.get()])));
            }
        } else {
            var1 -= u_i_o.get();
        }
        skip_pack_bytes(var1);
    }
    u_z_c.set(false);
    if var0 > 0 {
        u_i_j2.set(read_byte() & 255);
        var0 -= 1;
    }
    return var0;
}

pub fn um_a_74(mut var0: i32) -> Arr<i8> {
    var0 = um_w_425(var0);
    let mut bytes: Arr<i8> = Arr::<i8>::NULL;
    read_fully(
        {
            bytes = Arr::<i8>::new(var0);
            bytes.clone()
        },
        0,
        bytes.len(),
    );
    return bytes.clone();
}

pub fn skip_pack_bytes(mut var0: i32) {
    if var0 != 0 {
        if u_ab_b.get().is_null() {
            u_ab_b.set(Arr::<i8>::new(device_config::READ_SKIP_BUFFER_SIZE));
        }
        while var0 > device_config::READ_SKIP_BUFFER_SIZE {
            read_fully(u_ab_b.get(), 0, device_config::READ_SKIP_BUFFER_SIZE);
            var0 -= device_config::READ_SKIP_BUFFER_SIZE;
        }
        if var0 > 0 {
            read_fully(u_ab_b.get(), 0, var0);
        }
    }
}

pub fn read_byte() -> i32 {
    let mut var0: i32 = 0;
    if attempt(|| {
        var0 = u_inputStream_a.get().read_0();
    })
    .is_err()
    {}
    u_i_o.inc();
    return var0;
}

pub fn read_short_le() -> i32 {
    return read_byte() & 255 | (read_byte() & 255) << 8;
}

pub fn read_int_le() -> i32 {
    return read_byte() & 255 | (read_byte() & 255) << 8 | (read_byte() & 255) << 16 | (read_byte() & 255) << 24;
}

pub fn read_fully(bytes: Arr<i8>, mut var1: i32, var2: i32) -> i32 {
    var1 = 0;
    let mut var3: i32 = var2;
    if attempt(|| {
        while var3 > 0 {
            let var4: i32 = u_inputStream_a.get().read_3(bytes.clone(), var1, var3);
            var3 -= var4;
            var1 += var4;
        }
    })
    .is_err()
    {}
    u_i_o.set(u_i_o.get() + var2);
    return var2;
}

pub fn um_a_68(var0: i32) -> Object {
    um_w_425(var0);
    u_i_q.set(0);
    let obj: Object = read_typed_array(u_inputStream_a.get());
    u_i_o.set(u_i_o.get() + u_i_q.get());
    return obj.clone();
}

pub fn load_mime_type_table(text: JStr) {
    if u_aab_a.get().is_null() {
        let u_inputStream_a2: InputStream = u_inputStream_a.get();
        u_inputStream_a.set(get_resource_stream(text.clone()));
        let mut var2: i32 = 0;
        u_aab_a.set(Arr::<Arr<i8>>::new({
            var2 = read_byte();
            var2
        }));
        for var3 in 0..var2 {
            let var4: i32 = read_byte();
            u_aab_a.put(var3, Arr::<i8>::new(var4));
            read_fully(u_aab_a.at(var3), 0, var4);
        }
        if attempt(|| {
            u_inputStream_a.get().close();
        })
        .is_err()
        {}
        u_inputStream_a.set(u_inputStream_a2.clone());
    }
}

pub fn get_mime_type(var0: i32) -> JStr {
    if var0 >= u_aab_a.len() {
        return jstr("");
    }
    match attempt(|| {
        return Some(JStr::new_2(u_aab_a.at(var0), jstr("UTF-8")));
    }) {
        Ok(Some(v_)) => return v_,
        Ok(None) => {}
        Err(_) => {
            return jstr("");
        }
    }
    unreachable!()
}

pub fn um_a_159(g: Graphics) -> i32 {
    return g.get_clip_x();
}

pub fn um_b_269(g: Graphics) -> i32 {
    return g.get_clip_y();
}

pub fn um_c_293(g: Graphics) -> i32 {
    return g.get_clip_width();
}

pub fn um_d_313(g: Graphics) -> i32 {
    return g.get_clip_height();
}

pub fn um_a_162(g: Graphics, var1: i32, var2: i32, var3: i32, var4: i32) {
    g.clip_rect(var1, var2, var3, var4);
}

pub fn um_b_271(g: Graphics, var1: i32, var2: i32, var3: i32, var4: i32) {
    g.set_clip(var1, var2, var3, var4);
}

pub fn um_a_161(g: Graphics) -> bool {
    return !g.is_null();
}

pub fn um_c_289(var0: i32, var1: i32, var2: i32, var3: i32) {
    GRAPHICS.get().draw_line(var0, var1, var2, var3);
}

pub fn um_c_295(g: Graphics, var1: i32, var2: i32, var3: i32, var4: i32) {
    g.fill_rect(var1, var2, var3, var4);
}

pub fn um_d_310(var0: i32, var1: i32, var2: i32, var3: i32) {
    GRAPHICS.get().draw_rect(var0, var1, var2, var3);
}

pub fn um_a_151(text: JStr, mut var1: i32, var2: i32, mut var3: i32) {
    var1 = 20;
    var3 = var1;
    if attempt(|| {
        GRAPHICS.get().draw_string(text.clone(), 0, 0, var3);
    })
    .is_err()
    {}
}

pub fn um_a_169(g: Graphics, image: Image, var2: i32, var3: i32, var4: i32) {
    if attempt(|| {
        g.draw_image(image.clone(), var2, var3, 20);
    })
    .is_err()
    {}
}

pub fn draw_region(
    image: Image,
    mut var1: i32,
    var2: i32,
    mut var3: i32,
    mut var4: i32,
    var5: i32,
    var6: i32,
    var7: i32,
    var8: i32,
) {
    if var1 < 0 {
        var3 += var1;
        var1 = 0;
    }
    if var1 + var3 >= image.get_width() {
        var3 += image.get_width() - (var1 + var3);
    }
    if var4 + 0 >= image.get_height() {
        var4 += image.get_height() - (var4 + 0);
    }
    if var4 <= 0 || var3 <= 0 {
        return;
    }
    if attempt(|| {
        GRAPHICS.get().draw_region(image.clone(), var1, 0, var3, var4, var5, var6, var7, 20);
    })
    .is_err()
    {}
}

pub fn um_a_213(ints: Arr<i32>, var1: i32, var2: i32, var3: bool) -> Image {
    return rt::image_create_rgb_image_4(ints.clone(), var1, var2, var3);
}

pub fn um_a_172(
    g: Graphics,
    mut ints: Arr<i32>,
    var2: i32,
    mut var3: i32,
    var4: i32,
    var5: i32,
    mut var6: i32,
    mut var7: i32,
    var8: bool,
    var9: bool,
    var10: i32,
) {
    if var10 != 0 {
        if var10 & 4 != 0 {
            var3 = var6;
            var6 = var7;
            var7 = var3;
            var3 = var6;
        }
        ints = animated_sprite::um_a_210(ints.clone(), var6, var7, var10);
    }
    g.draw_rgb(ints.clone(), var2, var3, var4, var5, var6, var7, var8);
}

pub fn um_c_282(var0: i32) {
    if attempt(|| {
        if u_j_e.get() < FRAME_START_TIME_MS.get() {
            k_display_a.get().vibrate(100);
            u_j_e.set(FRAME_START_TIME_MS.get() + 200);
        }
    })
    .is_err()
    {}
}

pub fn um_a_141(obj: Object, var1: i32, obj2: Object, var3: i32, var4: i32) {
    arraycopy_object(&obj, 0, &obj2, 0, var4);
}

pub fn read_typed_array(in_: InputStream) -> Object {
    let mut obj: Object = Object::NULL;
    if attempt(|| {
        let mut var2: i32 = 0;
        let var3: i32 = ({
            var2 = read_byte_counted(in_.clone());
            var2
        }) >> 4;
        let mut var4: i32 = var2 & 7;
        if var2 & 8 != 0 {
            var2 = read_short_le_counted(in_.clone());
        } else {
            var2 = read_byte_counted(in_.clone());
        }
        match var4 {
            0 => {
                let bytes: Arr<i8> = Arr::<i8>::new(var2);
                for var6 in 0..var2 {
                    bytes.put(var6, read_byte_counted(in_.clone()) as i8);
                }
                obj = bytes.clone().into();
            }
            1 => {
                let shorts: Arr<i16> = Arr::<i16>::new(var2);
                if var3 == 0 {
                    for var8 in 0..var2 {
                        shorts.put(var8, read_byte_counted(in_.clone()) as i8 as i16);
                    }
                } else {
                    for var9 in 0..var2 {
                        shorts.put(var9, read_short_le_counted(in_.clone()) as i16);
                    }
                }
                obj = shorts.clone().into();
            }
            2 => {
                let ints: Arr<i32> = Arr::<i32>::new(var2);
                if var3 == 0 {
                    for var11 in 0..var2 {
                        ints.put(var11, read_byte_counted(in_.clone()) as i8 as i32);
                    }
                } else if var3 == 1 {
                    for var12 in 0..var2 {
                        ints.put(var12, read_short_le_counted(in_.clone()) as i16 as i32);
                    }
                } else {
                    for var13 in 0..var2 {
                        ints.put(var13, read_int_le_counted(in_.clone()));
                    }
                }
                obj = ints.clone().into();
            }
            _ => {
                let mut var14: Arr<Object> = Arr::<Object>::NULL;
                match ({
                    var4 = var4 & 3;
                    var4
                }) {
                    0 => {
                        if var3 == 2 {
                            var14 = Arr::<Arr<i8>>::new(var2).cast::<Arr<Object>>();
                        } else {
                            var14 = Arr::<Arr<Arr<i8>>>::new(var2).cast::<Arr<Object>>();
                        }
                    }
                    1 => {
                        if var3 == 2 {
                            var14 = Arr::<Arr<i16>>::new(var2).cast::<Arr<Object>>();
                        } else {
                            var14 = Arr::<Arr<Arr<i16>>>::new(var2).cast::<Arr<Object>>();
                        }
                    }
                    _ => {
                        if var3 == 2 {
                            var14 = Arr::<Arr<i32>>::new(var2).cast::<Arr<Object>>();
                        } else {
                            var14 = Arr::<Arr<Arr<i32>>>::new(var2).cast::<Arr<Object>>();
                        }
                    }
                }
                for var15 in 0..var2 {
                    var14.put(var15, read_typed_array(in_.clone()));
                }
                obj = var14.clone().into();
            }
        }
    })
    .is_err()
    {}
    return obj.clone();
}

pub fn read_byte_counted(in_: InputStream) -> i32 {
    let mut var1: i32 = 0;
    if ({
        var1 = in_.read_0();
        var1
    }) >= 0
    {
        u_i_q.inc();
    }
    return var1;
}

pub fn read_short_le_counted(in_: InputStream) -> i32 {
    return read_byte_counted(in_.clone()) & 255 | (read_byte_counted(in_.clone()) & 255) << 8;
}

pub fn read_int_le_counted(in_: InputStream) -> i32 {
    return read_byte_counted(in_.clone()) & 255
        | (read_byte_counted(in_.clone()) & 255) << 8
        | (read_byte_counted(in_.clone()) & 255) << 16
        | (read_byte_counted(in_.clone()) & 255) << 24;
}

pub fn read_fully_counted(in_: InputStream, bytes: Arr<i8>, mut var2: i32, var3: i32) -> i32 {
    var2 = 0;
    let mut var4: i32 = var3;
    if attempt(|| {
        while var4 > 0 {
            let var5: i32 = in_.read_3(bytes.clone(), var2, var4);
            var4 -= var5;
            var2 += var5;
        }
    })
    .is_err()
    {}
    u_i_q.set(u_i_q.get() + var3);
    return var3;
}

pub fn um_d_312(in_: InputStream) -> i32 {
    if attempt(|| {
        u_ai_d.set(Arr::<i32>::new(u_i_r.assign(read_int_le_counted(in_.clone())) + 1));
        {
            let mut var1: i32 = 1;
            while var1 < u_i_r.get() + 1 {
                u_ai_d.get().put(var1, read_int_le_counted(in_.clone()));
                var1 += 1;
            }
        }
        u_ab_c.set(Arr::<i8>::new(u_ai_d.at(u_i_r.get())));
        read_fully_counted(in_.clone(), u_ab_c.get(), 0, u_ab_c.len());
    })
    .is_err()
    {}
    return u_ab_c.len() + (u_i_r.get() + 1 << 2);
}

pub fn um_a_147(text: JStr, var1: i32) {
    um_j_363();
    um_a_144(text.clone());
    um_w_425(var1);
    um_d_312(u_inputStream_a.get());
    close_pack_stream();
    {
        let strings: Arr<JStr> = Arr::<JStr>::new(u_i_r.get());
        {
            let mut var3: i32 = 0;
            while var3 < u_i_r.get() {
                strings.put(var3, um_b_244(var3));
                var3 += 1;
            }
        }
        u_astr_a.set(strings.clone());
        u_ai_d.set(Arr::<i32>::NULL);
        u_ab_c.set(Arr::<i8>::NULL);
    }
}

pub fn decode_utf8(bytes: Arr<i8>, mut var1: i32, var2: i32) -> JStr {
    let chars: Arr<u16> = Arr::<u16>::new(var2);
    let mut var4: i32 = 0;
    let mut var5: i32 = var1;
    var1 += var2;
    while var5 < var1 {
        if bytes.at(var5) as i32 & 128 == 0 {
            chars.put(post_inc(&mut var4), bytes.at(post_inc(&mut var5)) as u16);
        } else if bytes.at(var5) as i32 & 224 != 224
            || var5 + 2 >= var1
            || bytes.at(var5 + 1) as i32 & 192 != 128
            || bytes.at(var5 + 2) as i32 & 192 != 128
        {
            if bytes.at(var5) as i32 & 192 != 192 || var5 + 1 >= var1 || bytes.at(var5 + 1) as i32 & 192 != 128 {
                return jstr("");
            }
            chars.put(post_inc(&mut var4), ((bytes.at(var5) as i32 & 31) << 6 | bytes.at(var5 + 1) as i32 & 63) as u16);
            var5 += 2;
        } else {
            chars.put(
                post_inc(&mut var4),
                ((bytes.at(var5) as i32 & 15) << 12 | (bytes.at(var5 + 1) as i32 & 63) << 6 | bytes.at(var5 + 2) as i32 & 63)
                    as u16,
            );
            var5 += 3;
        }
    }
    return JStr::new_3(chars.clone(), 0, var4);
}

pub fn um_b_244(var0: i32) -> JStr {
    return if hd::EXTRAS.get() { rt::host_wording_1(text(var0)) } else { text(var0) };
}

pub fn text(var0: i32) -> JStr {
    if !u_astr_a.get().is_null() {
        return u_astr_a.at(var0);
    }
    match attempt(|| {
        let mut var1: i32 = 0;
        if ({
            var1 = u_ai_d.at(var0 + 1) - u_ai_d.at(var0);
            var1
        }) == 0
        {
            return Some(JStr::NULL);
        } else {
            return Some(if !u_str_a.get().equals(jstr("UTF-8")) {
                JStr::new_4(u_ab_c.get(), u_ai_d.at(var0), var1, u_str_a.get())
            } else {
                decode_utf8(u_ab_c.get(), u_ai_d.at(var0), var1)
            });
        }
    }) {
        Ok(Some(v_)) => return v_,
        Ok(None) => {}
        Err(_) => {
            return JStr::NULL;
        }
    }
    unreachable!()
}

pub fn um_j_363() {
    if !u_astr_a.get().is_null() {
        {
            let mut var0: i32 = 0;
            while var0 < u_i_r.get() {
                u_astr_a.put(var0, JStr::NULL);
                var0 += 1;
            }
        }
        u_astr_a.set(Arr::<JStr>::NULL);
    }
    u_ai_d.set(Arr::<i32>::NULL);
    u_ab_c.set(Arr::<i8>::NULL);
    u_i_r.set(0);
}

pub fn close_record_store() {
    if !u_recordStore_a.get().is_null() {
        if attempt(|| {
            u_recordStore_a.get().close_record_store();
        })
        .is_err()
        {}
        u_recordStore_a.set(RecordStore::NULL);
    }
}

pub fn um_c_292(text: JStr) {
    u_recordStore_a.set(rt::record_store_open_record_store_2(text.clone(), true));
}

pub fn load_rms(text: JStr) -> Arr<i8> {
    return read_rms_single_record(text.clone());
}

pub fn read_rms_single_record(text: JStr) -> Arr<i8> {
    let mut bytes: Arr<i8> = Arr::<i8>::NULL;
    if attempt(|| {
        um_c_292(text.clone());
        if u_recordStore_a.get().get_num_records() > 0 {
            bytes = u_recordStore_a.get().get_record(1);
        }
    })
    .is_err()
    {
        bytes = Arr::<i8>::NULL;
    }
    close_record_store();
    return bytes.clone();
}

pub fn save_rms(text: JStr, bytes: Arr<i8>) {
    write_rms_record(text.clone(), bytes.clone(), 0, bytes.len());
}

pub fn write_rms_record(text: JStr, bytes: Arr<i8>, var2: i32, var3: i32) {
    if attempt(|| {
        um_c_292(text.clone());
        if u_recordStore_a.get().get_num_records() > 0 {
            u_recordStore_a.get().set_record(1, bytes.clone(), var2, var3);
        } else {
            u_recordStore_a.get().add_record(bytes.clone(), var2, var3);
        }
    })
    .is_err()
    {}
    close_record_store();
}

pub fn set_translucent_fill_color(var0: i32) {
    if var0 != u_i_s.get() || u_image_b.get().is_null() {
        u_i_s.set(var0);
        if 256 < device_config::SPRITE_SCRATCH_BUFFER_SIZE.get() {
            u_ai_e.set(animated_sprite::SHARED_DECODE_BUFFER.get());
        }
        if u_ai_e.get().is_null() {
            u_ai_e.set(Arr::<i32>::new(256));
        }
        let mut var1: i32 = 256;
        while var1 > 0 {
            u_ai_e.get().put(pre_dec(&mut var1), var0);
        }
        u_image_b.set(um_a_213(
            u_ai_e.get(),
            device_config::TRANSLUCENT_FILL_TILE_SIZE,
            device_config::TRANSLUCENT_FILL_TILE_SIZE,
            true,
        ));
    }
}

pub fn fill_rect_translucent(g: Graphics, mut var1: i32, mut var2: i32, mut var3: i32, mut var4: i32) {
    if hd::MENU.get() && var1 <= 0 && var1 + var3 >= device_config::SCREEN_WIDTH.get() {
        var1 = -hd::MARGIN_X.get();
        var3 = hd::WIDTH.get();
    }
    if hd::MENU.get() && var2 <= 0 && var2 + var4 >= device_config::SCREEN_HEIGHT.get() {
        var2 = -hd::MARGIN_Y.get();
        var4 = hd::HEIGHT.get();
    } else if hd::MENU.get() && var2 == 48 && var2 + var4 == device_config::SCREEN_HEIGHT.get() - 48 {
        var2 -= hd::MARGIN_Y.get();
        var4 = hd::HEIGHT.get() - 96;
    }
    let clip_x: i32 = g.get_clip_x();
    let clip_y: i32 = g.get_clip_y();
    let clip_width: i32 = g.get_clip_width();
    let clip_height: i32 = g.get_clip_height();
    let var9: i32 = if var1 > clip_x { var1 } else { clip_x };
    let var10: i32 = if var2 > clip_y { var2 } else { clip_y };
    var3 = (if var1 + var3 < clip_x + clip_width { var1 + var3 } else { clip_x + clip_width }) - var9;
    var4 = (if var2 + var4 < clip_y + clip_height { var2 + var4 } else { clip_y + clip_height }) - var10;
    if var3 > 0 && var4 > 0 {
        um_b_271(g.clone(), var9, var10, var3, var4);
        var3 += var9;
        var4 += var10;
        {
            let mut var15: i32 = var9;
            while var15 < var3 {
                {
                    let mut var16: i32 = var10;
                    while var16 < var4 {
                        um_a_169(g.clone(), u_image_b.get(), var15, var16, 20);
                        var16 += device_config::TRANSLUCENT_FILL_TILE_SIZE;
                    }
                }
                var15 += device_config::TRANSLUCENT_FILL_TILE_SIZE;
            }
        }
        um_b_271(g.clone(), clip_x, clip_y, clip_width, clip_height);
    }
}

impl Ref<racing_game::RacingGame> {
    pub fn super_init(&self, obj: Object, obj2: Object) {
        u_oo_a.set(self.clone());
        LOOP_STATE.set(-1);
        k_z_a.set(true);
        k_mIDlet_a.set(obj.clone().cast::<MIDlet>());
        k_display_a.set(obj2.clone().cast::<Display>());
        self.show_on_display();
        u_hashtable_b.set(Hashtable::new_0());
        u_hashtable_a.assign(Hashtable::new_0()).put(Integer::new_1(48), Integer::new_1(6));
        u_hashtable_a.get().put(Integer::new_1(49), Integer::new_1(7));
        u_hashtable_a.get().put(Integer::new_1(50), Integer::new_1(1));
        u_hashtable_a.get().put(Integer::new_1(51), Integer::new_1(9));
        u_hashtable_a.get().put(Integer::new_1(52), Integer::new_1(3));
        u_hashtable_a.get().put(Integer::new_1(53), Integer::new_1(5));
        u_hashtable_a.get().put(Integer::new_1(54), Integer::new_1(4));
        u_hashtable_a.get().put(Integer::new_1(55), Integer::new_1(13));
        u_hashtable_a.get().put(Integer::new_1(56), Integer::new_1(2));
        u_hashtable_a.get().put(Integer::new_1(57), Integer::new_1(15));
        u_hashtable_a.get().put(Integer::new_1(35), Integer::new_1(17));
        u_hashtable_a.get().put(Integer::new_1(42), Integer::new_1(16));
        u_hashtable_a.get().put(Integer::new_1(device_config::KEY_SOFT_LEFT), Integer::new_1(18));
        u_hashtable_a.get().put(Integer::new_1(device_config::KEY_SOFT_RIGHT), Integer::new_1(19));
        u_hashtable_b.get().put(Integer::new_1(device_config::KEY_FIRE), Integer::new_1(5));
        u_hashtable_b.get().put(Integer::new_1(device_config::KEY_UP), Integer::new_1(1));
        u_hashtable_b.get().put(Integer::new_1(device_config::KEY_DOWN), Integer::new_1(2));
        u_hashtable_b.get().put(Integer::new_1(device_config::KEY_LEFT), Integer::new_1(3));
        u_hashtable_b.get().put(Integer::new_1(device_config::KEY_RIGHT), Integer::new_1(4));
        u_j_d.set(rt::host_now_0());
        self.k_j_a.set(u_j_d.get());
    }

    pub fn um_g_337(&self) {
        if LOOP_STATE.get() < 0 {
            k_i_fb.set(device_config::SCREEN_WIDTH.get());
            k_i_fc.set(device_config::SCREEN_HEIGHT.get());
            u_ab_f.set(Arr::<i8>::new(24));
            u_ab_a.set(Arr::<i8>::new(24));
            let var0: i64 = rt::host_now_0();
            if RANDOM.get().is_null() {
                RANDOM.set(Random::new_1(var0));
            } else {
                RANDOM.get().set_seed(var0);
            }
            LOOP_STATE.set(0);
        }
    }

    pub fn super_um_a_63(&self) {
        if !IS_PAUSED.get() {
            IS_PAUSED.set(true);
            sound_manager::um_c_277();
        }
    }

    pub fn super_um_b_241(&self) {
        if IS_PAUSED.get() {
            let mut var0: i64 = 0;
            FRAME_START_TIME_MS.set({
                var0 = rt::host_now_0();
                var0
            });
            u_j_d.set(var0);
            self.k_j_a.set(var0);
            IS_PAUSED.set(false);
            self.show_on_display();
            HAS_JUST_RESUMED.set(true);
            if !k_z_a.get() {
                rt::host_repaint();
            }
            um_h_346();
        }
    }

    pub fn show_on_display(&self) {}

    pub fn paint(&self, mut g: Graphics) {
        g = g.clone();
        {
            let var1: i64 = rt::host_now_0() - LAST_PAINT_TIME_MS.get();
            LAST_PAINT_TIME_MS.set(rt::host_now_0());
            if var1 > device_config::PAUSE_GAP_THRESHOLD_MS as i64 && LAST_PAINT_TIME_MS.get() != 0 {
                self.um_a_63();
                self.um_b_241();
            }
        }
        if !IS_PAUSED.get() && !k_z_a.get() {
            k_z_a.set(true);
            for var2 in 0..24 {
                u_ab_f.put(var2, u_ab_a.at(var2));
                if u_ab_a.at(var2) as i32 != 0 {
                    if (u_ab_a.at(var2) as i32) < 0 {
                        u_ab_a.put(var2, 0);
                    } else if (u_ab_a.at(var2) as i32) < 126 {
                        u_ab_a.inc_at(var2);
                        if var2 >= 18 {
                            u_ab_a.put(var2, -(u_ab_a.at(var2) as i32) as i8);
                        }
                    }
                }
            }
            if u_i_m.get() > 0 {
                if u_i_m.get() != i32::MAX {
                    u_i_m.set(u_i_m.get() - k_i_fe.get());
                }
                um_h_346();
            }
            FRAME_START_TIME_MS.set(rt::host_now_0());
            if k_i_fe.assign((FRAME_START_TIME_MS.get() - u_j_d.get()) as i32) < 0 {
                k_i_fe.set(0);
            }
            if k_i_fe.get() > 1000 {
                k_i_fe.set(1000);
            }
            u_j_d.set(FRAME_START_TIME_MS.get());
            u_i_c2.set(u_i_c2.get() + k_i_fe.get());
            u_i_d2.inc();
            if attempt(|| {
                SCREEN_GRAPHICS.set(g.clone());
                GRAPHICS.set(g.clone());
                self.um_f_328();
            })
            .is_err()
            {
                LOOP_STATE.set(-1);
            }
            k_z_a.set(false);
        }
    }

    pub fn key_pressed(&self, var0: i32) {
        {
            let var1: i32 = translate_key_code(var0) as i32;
            if !u_ab_a.get().is_null() {
                if (u_ab_a.at(var1) as i32) <= 0 {
                    if (u_ab_a.at(var1) as i32) < 0 {
                        u_ab_a.put(var1, 0);
                    }
                    if (u_ab_a.at(var1) as i32) < 126 {
                        u_ab_a.inc_at(var1);
                    }
                }
            }
        }
    }

    pub fn key_released(&self, var0: i32) {
        {
            let var1: i32 = translate_key_code(var0) as i32;
            if !u_ab_a.get().is_null() {
                if u_ab_a.at(var1) as i32 > 0 {
                    u_ab_a.put(var1, -(u_ab_a.at(var1) as i32) as i8);
                }
            }
        }
    }
}
