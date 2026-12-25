use super::*;
use crate::rt::{self, *};

pub static u_i_l: J<i32> = J::new(0);
pub static TEXT_WIDTH: J<i32> = J::new(0);
pub static u_i_b: J<i32> = J::new(0);
pub static u_as_g: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_i_r: J<i32> = J::new(-1);
pub static u_i_s: J<i32> = J::new(-1);
pub static u_i_t: J<i32> = J::new(-1);
pub static u_i_w: J<i32> = J::new(0);
pub static SHARED_DECODE_BUFFER: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_g: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_c: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_B: J<i32> = J::new(0);
pub static u_i_C: J<i32> = J::new(0);
pub static u_i_D: J<i32> = J::new(0);
pub static u_i_E: J<i32> = J::new(0);
pub static u_ai_q: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_j: J<bool> = J::new(true);

pub fn init_statics() {
    u_ai_c.set(Arr::of(vec![0, 2, 1, 3, 5, 7, 4, 6]));
    u_ai_q.set(Arr::<i32>::new(4));
}

#[derive(Default)]
pub struct AnimatedSprite {
    pub u_i_i: J<i32>,
    pub u_i_j: J<i32>,
    pub u_i_k: J<i32>,
    pub u_z_e: J<bool>,
    pub u_i_c: J<i32>,
    pub u_i_m: J<i32>,
    pub u_i_n: J<i32>,
    pub u_i_o: J<i32>,
    pub u_i_p: J<i32>,
    pub u_z_f: J<bool>,
    pub u_z_g: J<bool>,
    pub u_ab_q: J<Arr<i8>>,
    pub u_aas_b: J<Arr<Arr<i16>>>,
    pub u_s_b: J<i16>,
    pub u_i_q: J<i32>,
    pub u_ai_f: J<Arr<i32>>,
    pub u_i_x: J<i32>,
    pub u_ab_s: J<Arr<i8>>,
    pub u_ab_t: J<Arr<i8>>,
    pub u_as_a: J<Arr<i16>>,
    pub u_as_b: J<Arr<i16>>,
    pub u_ab_a: J<Arr<i8>>,
    pub u_ab_b: J<Arr<i8>>,
    pub u_as_h: J<Arr<i16>>,
    pub u_as_i: J<Arr<i16>>,
    pub u_ab_c: J<Arr<i8>>,
    pub u_as_c: J<Arr<i16>>,
    pub u_ab_u: J<Arr<i8>>,
    pub u_as_j: J<Arr<i16>>,
    pub u_ab_v: J<Arr<i8>>,
    pub u_as_k: J<Arr<i16>>,
    pub u_ab_w: J<Arr<i8>>,
    pub u_as_l: J<Arr<i16>>,
    pub u_as_m: J<Arr<i16>>,
    pub u_ab_x: J<Arr<i8>>,
    pub u_ab_d: J<Arr<i8>>,
    pub u_ab_e: J<Arr<i8>>,
    pub u_as_d: J<Arr<i16>>,
    pub u_as_e: J<Arr<i16>>,
    pub u_ab_A: J<Arr<i8>>,
    pub k_as_s: J<Arr<i16>>,
    pub u_ab_B: J<Arr<i8>>,
    pub u_ab_C: J<Arr<i8>>,
    pub u_ab_D: J<Arr<i8>>,
    pub u_as_n: J<Arr<i16>>,
    pub u_as_o: J<Arr<i16>>,
    pub k_ab_G: J<Arr<i8>>,
    pub u_aas_c: J<Arr<Arr<i16>>>,
    pub u_ab_g: J<Arr<i8>>,
    pub u_ai_b: J<Arr<i32>>,
    pub u_i_y: J<i32>,
    pub u_aas_a: J<Arr<Arr<i16>>>,
    pub palettes: J<Arr<Arr<i32>>>,
    pub u_ab_G: J<Arr<i8>>,
    pub palette_count: J<i32>,
    pub u_i_z: J<i32>,
    pub u_i_A: J<i32>,
    pub u_z_h: J<bool>,
    pub u_z_i: J<bool>,
    pub u_s_a: J<i16>,
    pub u_i_e: J<i32>,
    pub u_i_f: J<i32>,
    pub u_aaaimage_a: J<Arr<Arr<Arr<Image>>>>,
    pub u_aaai_a: J<Arr<Arr<Arr<i32>>>>,
    pub u_aaimage_a: J<Arr<Arr<Image>>>,
    pub u_aimage_a: J<Arr<Image>>,
    pub u_ai_h: J<Arr<i32>>,
    pub u_ai_i: J<Arr<i32>>,
    pub u_ai_j: J<Arr<i32>>,
    pub u_ai_k: J<Arr<i32>>,
    pub u_ai_l: J<Arr<i32>>,
    pub u_ab_h: J<Arr<i8>>,
    pub u_ai_p: J<Arr<i32>>,
}

impl AnimatedSprite {
    pub fn alloc() -> Ref<AnimatedSprite> {
        Ref::from(AnimatedSprite::default())
    }
}

pub fn um_a_205(ints: Arr<i32>) -> Arr<i32> {
    if !ints.is_null() && ints.same(&SHARED_DECODE_BUFFER.get()) {
        if !ints.is_null() && ints.same(&u_ai_g.get()) {
            return Arr::<i32>::NULL;
        }
        if u_ai_g.get().is_null() {
            u_ai_g.set(Arr::<i32>::new(device_config::SPRITE_SECONDARY_SCRATCH_BUFFER_SIZE));
        }
        return u_ai_g.get();
    } else {
        if SHARED_DECODE_BUFFER.get().is_null() {
            SHARED_DECODE_BUFFER.set(Arr::<i32>::new(device_config::SPRITE_SCRATCH_BUFFER_SIZE.get()));
        }
        return SHARED_DECODE_BUFFER.get();
    }
    unreachable!()
}

pub fn um_a_127(var0: i32, ints: Arr<i32>) -> Arr<i32> {
    let ints2: Arr<i32> = Arr::<i32>::new(ints.len());
    return um_a_129(4, ints.clone(), ints2.clone());
}

pub fn um_a_129(mut var0: i32, ints: Arr<i32>, ints2: Arr<i32>) -> Arr<i32> {
    if var0 < 0 {
        return ints.clone();
    }
    if var0 == 0 {
        return Arr::<i32>::NULL;
    }
    if var0 == 4 {
        for var6 in 0..ints.len() {
            let mut var7: i32 = ints.at(var6) >> 16 & 255;
            let var8: i32 = ints.at(var6) >> 8 & 255;
            let var9: i32 = ints.at(var6) & 255;
            var7 = (var7 + var8 + var9) / 3 & 255;
            ints2.put(var6, ints.at(var6) & -16777216 | var7 << 16 | var7 << 8 | var7);
        }
    }
    return ints2.clone();
}

pub fn um_a_202(bytes: Arr<i8>, mut var1: i32, shorts: Arr<i16>, var3: i32, var4: i32, var5: bool) -> i32 {
    for var6 in 0..var4 {
        shorts.put(
            var6,
            if var5 {
                bytes.at(post_inc(&mut var1)) as i16
            } else {
                ((bytes.at(post_inc(&mut var1)) as i32 & 255) + ((bytes.at(post_inc(&mut var1)) as i32 & 255) << 8)) as i16
            },
        );
    }
    return var1;
}

pub fn um_a_210(ints: Arr<i32>, var1: i32, var2: i32, var3: i32) -> Arr<i32> {
    if var3 & 7 == 0 {
        return ints.clone();
    }
    let ints2: Arr<i32> = um_a_205(ints.clone());
    let mut var5: i32 = 0;
    let mut var6: i32 = 0;
    match var3 & 7 {
        1 => {
            var5 = var1 * var2;
            var6 = var1 * (var2 - 1);
            {
                let mut var7: i32 = var2;
                while pre_dec(&mut var7) >= 0 {
                    {
                        let mut var8: i32 = var1;
                        while pre_dec(&mut var8) >= 0 {
                            var5 -= 1;
                            ints2.put(var5, ints.at(post_inc(&mut var6)));
                        }
                    }
                    var6 -= var1 << 1;
                }
            }
        }
        2 => {
            var5 = (var2 - 1) * var1;
            {
                let mut var9: i32 = var2;
                while pre_dec(&mut var9) >= 0 {
                    arraycopy(&ints, var6, &ints2, var5, var1);
                    var5 -= var1;
                    var6 += var1;
                }
            }
        }
        3 => {
            var6 = var1 * var2 - 1;
            while var6 >= 0 {
                ints2.put(post_inc(&mut var5), ints.at(post_dec(&mut var6)));
            }
        }
        4 => {
            var5 = var1 * var2;
            let mut var10: i32 = var2;
            while pre_dec(&mut var10) >= 0 {
                var6 = var10;
                {
                    let mut var11: i32 = var1;
                    while pre_dec(&mut var11) >= 0 {
                        ints2.put(pre_dec(&mut var5), ints.at(var6));
                        var6 += var2;
                    }
                }
            }
        }
        5 => {
            var5 = var1 * var2;
            let mut var12: i32 = var2;
            while pre_dec(&mut var12) >= 0 {
                var6 = var2 - 1 - var12;
                {
                    let mut var13: i32 = var1;
                    while pre_dec(&mut var13) >= 0 {
                        ints2.put(pre_dec(&mut var5), ints.at(var6));
                        var6 += var2;
                    }
                }
            }
        }
        6 => {
            let mut var14: i32 = ({
                var5 = var1 * var2;
                var5
            }) - 1;
            let mut var15: i32 = var2;
            while pre_dec(&mut var15) >= 0 {
                var6 = post_dec(&mut var14);
                {
                    let mut var16: i32 = var1;
                    while pre_dec(&mut var16) >= 0 {
                        ints2.put(pre_dec(&mut var5), ints.at(var6));
                        var6 -= var2;
                    }
                }
            }
        }
        7 => {
            let mut var17: i32 = ({
                var5 = var1 * var2;
                var5
            }) - var2;
            let mut var18: i32 = var2;
            while pre_dec(&mut var18) >= 0 {
                var6 = post_inc(&mut var17);
                {
                    let mut var19: i32 = var1;
                    while pre_dec(&mut var19) >= 0 {
                        ints2.put(pre_dec(&mut var5), ints.at(var6));
                        var6 -= var2;
                    }
                }
            }
        }
        _ => {}
    }
    return ints2.clone();
}

impl Ref<AnimatedSprite> {
    pub fn um_a_63(&self) {
        self.u_ab_s.set(Arr::<i8>::NULL);
        self.u_ab_t.set(Arr::<i8>::NULL);
        self.u_as_a.set(Arr::<i16>::NULL);
        self.u_as_b.set(Arr::<i16>::NULL);
        self.u_ab_d.set(Arr::<i8>::NULL);
        self.u_ab_c.set(Arr::<i8>::NULL);
        self.u_ab_C.set(Arr::<i8>::NULL);
        self.u_ab_A.set(Arr::<i8>::NULL);
        self.u_as_c.set(Arr::<i16>::NULL);
        self.u_ab_u.set(Arr::<i8>::NULL);
        self.u_as_j.set(Arr::<i16>::NULL);
        self.u_ab_v.set(Arr::<i8>::NULL);
        self.u_as_k.set(Arr::<i16>::NULL);
        self.u_ab_w.set(Arr::<i8>::NULL);
        self.u_as_l.set(Arr::<i16>::NULL);
        self.u_as_m.set(Arr::<i16>::NULL);
        self.u_ab_x.set(Arr::<i8>::NULL);
        self.k_as_s.set(Arr::<i16>::NULL);
        self.u_ab_B.set(Arr::<i8>::NULL);
        if !self.u_aas_c.get().is_null() {
            {
                let mut var0: i32 = 0;
                while var0 < self.u_aas_c.len() {
                    self.u_aas_c.put(var0, Arr::<i16>::NULL);
                    var0 += 1;
                }
            }
            self.u_aas_c.set(Arr::<Arr<i16>>::NULL);
        }
        if !self.palettes.get().is_null() {
            {
                let mut var1: i32 = 0;
                while var1 < self.palettes.len() {
                    self.palettes.put(var1, Arr::<i32>::NULL);
                    var1 += 1;
                }
            }
            self.palettes.set(Arr::<Arr<i32>>::NULL);
        }
        let var2: Ref<AnimatedSprite> = self.clone();
        if !self.u_aaimage_a.get().is_null() {
            {
                let mut var3: i32 = 0;
                while var3 < var2.u_aaimage_a.len() {
                    var2.u_aaimage_a.put(var3, Arr::<Image>::NULL);
                    var3 += 1;
                }
            }
            var2.u_aaimage_a.set(Arr::<Arr<Image>>::NULL);
        }
        self.u_aimage_a.set(Arr::<Image>::NULL);
        self.u_ai_h.set(Arr::<i32>::NULL);
        self.u_ai_i.set(Arr::<i32>::NULL);
        self.u_ai_j.set(Arr::<i32>::NULL);
        self.u_ai_k.set(Arr::<i32>::NULL);
        self.u_ai_l.set(Arr::<i32>::NULL);
    }

    pub fn um_a_195(&self, mut bytes: Arr<i8>, mut var1: i32) {
        let obj: Object = Object::NULL;
        let var3: bool = true;
        let mut var4: i32 = 0xffffff;
        var1 = 0;
        bytes = bytes.clone();
        if !bytes.is_null() {
            if attempt(|| {
                if u_z_j.get() {}
                var1 += 1;
                let var5: i32 = pre_inc(&mut var1);
                var1 += 1;
                self.u_i_y.set(
                    (bytes.at(var5) as i32 & 255)
                        + ((bytes.at(post_inc(&mut var1)) as i32 & 255) << 8)
                        + ((bytes.at(post_inc(&mut var1)) as i32 & 255) << 16)
                        + ((bytes.at(post_inc(&mut var1)) as i32 & 255) << 24),
                );
                let mut bytes2: Arr<i8> = bytes.clone();
                let mut var7: i32 = var1;
                let var8: Ref<AnimatedSprite> = self.clone();
                self.u_i_x.set(
                    ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8)) as i16
                        as i32,
                );
                if var8.u_i_x.get() > 0 {
                    var8.u_as_a.set(Arr::<i16>::new(var8.u_i_x.get()));
                    var8.u_as_b.set(Arr::<i16>::new(var8.u_i_x.get()));
                    let mut var9: i32 = 0;
                    let mut var10: i32 = 0;
                    let mut shorts: Arr<Arr<i16>> = Arr::<Arr<i16>>::NULL;
                    var8.u_ab_h.set(Arr::<i8>::new(var8.u_i_x.get()));
                    var8.u_ai_p.set(Arr::<i32>::new(var8.u_i_x.get()));
                    let mut var12: bool = false;
                    let mut var13: bool = false;
                    {
                        let mut var14: i32 = 0;
                        while var14 < var8.u_i_x.get() {
                            let mut var15: bool = false;
                            let mut var16: bool = false;
                            if bytes2.at(var7) as i32 & 255 == 0 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 0);
                                var12 = false;
                                var13 = true;
                            } else if bytes2.at(var7) as i32 & 255 == 255 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 1);
                                var12 = true;
                                var13 = true;
                            } else if bytes2.at(var7) as i32 & 255 == 254 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 2);
                                var12 = true;
                                var13 = true;
                            } else if bytes2.at(var7) as i32 & 255 == 253 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 5);
                                var12 = false;
                                var13 = true;
                            } else if bytes2.at(var7) as i32 & 255 == 252 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 3);
                                var12 = true;
                                var13 = true;
                                var15 = true;
                            } else if bytes2.at(var7) as i32 & 255 == 251 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 4);
                                var12 = true;
                                var13 = true;
                                var15 = true;
                            } else if bytes2.at(var7) as i32 & 255 == 250 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 6);
                                var12 = true;
                                var13 = false;
                                var16 = true;
                            } else if bytes2.at(var7) as i32 & 255 == 249 {
                                var7 += 1;
                                var8.u_ab_h.put(var14, 7);
                                var12 = true;
                                var13 = false;
                                var16 = true;
                            }
                            if var12 {
                                var8.u_ai_p.get().put(
                                    var14,
                                    (bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 16)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 24),
                                );
                            }
                            if var13 {
                                if var8.u_i_y.get() & 16 == 0 {
                                    var8.u_as_a.get().put(var14, (bytes2.at(post_inc(&mut var7)) as i32 & 255) as i16);
                                    var8.u_as_b.get().put(var14, (bytes2.at(post_inc(&mut var7)) as i32 & 255) as i16);
                                } else {
                                    var8.u_as_a.get().put(
                                        var14,
                                        ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                            + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                            as i16,
                                    );
                                    var8.u_as_b.get().put(
                                        var14,
                                        ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                            + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                            as i16,
                                    );
                                }
                            }
                            if var15 {
                                if shorts.is_null() {
                                    shorts = Arr::<Arr<i16>>::new(var8.u_i_x.get());
                                }
                                let mut shorts2: Arr<i16> = Arr::<i16>::NULL;
                                ({
                                    shorts2 = Arr::<i16>::new(2);
                                    shorts2.clone()
                                })
                                .put(
                                    0,
                                    ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                        as i16,
                                );
                                shorts2.put(
                                    1,
                                    ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                        as i16,
                                );
                                shorts.put(var14, shorts2.clone());
                                var9 += 1;
                                var10 += 2;
                            }
                            if var16 {
                                if shorts.is_null() {
                                    shorts = Arr::<Arr<i16>>::new(var8.u_i_x.get());
                                }
                                let mut shorts3: Arr<i16> = Arr::<i16>::NULL;
                                ({
                                    shorts3 = Arr::<i16>::new(4);
                                    shorts3.clone()
                                })
                                .put(
                                    0,
                                    ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                        as i16,
                                );
                                shorts3.put(
                                    1,
                                    ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                        as i16,
                                );
                                shorts3.put(
                                    2,
                                    ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                        as i16,
                                );
                                shorts3.put(
                                    3,
                                    ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                        as i16,
                                );
                                shorts.put(var14, shorts3.clone());
                                var9 += 1;
                                var10 += 4;
                            }
                            var14 += 1;
                        }
                    }
                    if var9 > 0 {
                        var8.u_as_h.set(Arr::<i16>::new(var10));
                        var8.u_as_i.set(Arr::<i16>::new(var9 << 1));
                        let mut var19: i32 = 0;
                        let mut var20: i32 = 0;
                        {
                            let mut var21: i16 = 0;
                            while (var21 as i32) < var8.u_i_x.get() {
                                let mut var22: i8 = 0;
                                if var8.u_ab_h.at(var21 as i32) as i32 == 3 || var8.u_ab_h.at(var21 as i32) as i32 == 4 {
                                    var22 = 2;
                                } else if var8.u_ab_h.at(var21 as i32) as i32 != 6 && var8.u_ab_h.at(var21 as i32) as i32 != 7 {
                                    var22 = -1;
                                } else {
                                    var22 = 4;
                                }
                                if var22 as i32 > 0 {
                                    var8.u_as_i.put(var19 << 1, var21);
                                    var8.u_as_i.put((var19 << 1) + 1, var20 as i16);
                                    for var23 in 0..var22 as i32 {
                                        var8.u_as_h.put(var20, shorts.at(var21 as i32).at(var23));
                                        var20 += 1;
                                    }
                                    shorts.put(var21 as i32, Arr::<i16>::NULL);
                                    var19 += 1;
                                }
                                var21 += 1;
                            }
                        }
                    }
                }
                var1 = var7;
                bytes2 = bytes.clone();
                var7 = var1;
                let var24: Ref<AnimatedSprite> = self.clone();
                let mut var25: i16 = 0;
                if ({
                    var25 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                        as i16;
                    var25
                }) as i32
                    > 0
                {
                    var24.u_ab_d.set(Arr::<i8>::new(var25 as i32));
                    var24.u_as_d.set(Arr::<i16>::new(var25 as i32));
                    var24.u_as_e.set(Arr::<i16>::new(var25 as i32));
                    var24.u_ab_e.set(Arr::<i8>::new(var25 as i32));
                    for var26 in 0..var25 as i32 {
                        var24.u_ab_d.get().put(var26, bytes2.at(post_inc(&mut var7)));
                        if var24.u_i_y.get() & 1024 == 0 {
                            var24.u_as_d.get().put(var26, bytes2.at(post_inc(&mut var7)) as i16);
                            var24.u_as_e.get().put(var26, bytes2.at(post_inc(&mut var7)) as i16);
                        } else {
                            var24.u_as_d.get().put(
                                var26,
                                ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                    + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                    as i16,
                            );
                            var24.u_as_e.get().put(
                                var26,
                                ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                    + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                    as i16,
                            );
                        }
                        var24.u_ab_e.get().put(var26, bytes2.at(post_inc(&mut var7)));
                    }
                }
                var1 = var7;
                bytes2 = bytes.clone();
                var7 = var1;
                let var27: Ref<AnimatedSprite> = self.clone();
                if var27.u_i_y.get() & 32768 != 0 {
                    var25 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                        as i16;
                    if var27.u_i_y.get() & 1024 == 0 {
                        var27.u_ab_w.set(Arr::<i8>::new((var25 as i32) << 2));
                        arraycopy(&bytes2, var7, &var27.u_ab_w.get(), 0, (var25 as i32) << 2);
                        var7 += (var25 as i32) << 2;
                    } else {
                        var27.u_as_l.set(Arr::<i16>::new((var25 as i32) << 2));
                        var7 = um_a_202(bytes2.clone(), var7, var27.u_as_l.get(), 0, (var25 as i32) << 2, false);
                    }
                }
                if ({
                    var25 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                        as i16;
                    var25
                }) as i32
                    > 0
                {
                    var27.u_ab_c.set(Arr::<i8>::new(var25 as i32));
                    var27.u_as_c.set(Arr::<i16>::new(var25 as i32));
                    if var27.u_i_y.get() & 32768 != 0 {
                        var27.u_as_m.set(Arr::<i16>::new(var25 as i32 + 1));
                    }
                    let mut var28: i16 = 0;
                    for var29 in 0..var25 as i32 {
                        var27.u_ab_c.get().put(var29, bytes2.at(post_inc(&mut var7)));
                        var27.u_as_c.get().put(
                            var29,
                            ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                as i16,
                        );
                        if var27.u_i_y.get() & 32768 != 0 && var27.u_i_y.get() & 32768 != 0 {
                            var27.u_as_m.put(var29, var28);
                            var28 = (var28 as i32 + bytes2.at(post_inc(&mut var7)) as i32) as i16;
                        }
                    }
                    if var27.u_i_y.get() & 32768 != 0 {
                        var27.u_as_m.put(var27.u_as_m.len() - 1, var28);
                    }
                }
                var1 = var7;
                bytes2 = bytes.clone();
                var7 = var1;
                let var30: Ref<AnimatedSprite> = self.clone();
                if ({
                    var25 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                        as i16;
                    var25
                }) as i32
                    > 0
                {
                    var30.u_ab_C.set(Arr::<i8>::new(var25 as i32));
                    var30.u_ab_D.set(Arr::<i8>::new(var25 as i32));
                    var30.u_as_n.set(Arr::<i16>::new(var25 as i32));
                    var30.u_as_o.set(Arr::<i16>::new(var25 as i32));
                    var30.k_ab_G.set(Arr::<i8>::new(var25 as i32));
                    for var31 in 0..var25 as i32 {
                        var30.u_ab_C.get().put(var31, bytes2.at(post_inc(&mut var7)));
                        var30.u_ab_D.get().put(var31, bytes2.at(post_inc(&mut var7)));
                        if var30.u_i_y.get() & 0x40000 == 0 {
                            var30.u_as_n.get().put(var31, bytes2.at(post_inc(&mut var7)) as i16);
                            var30.u_as_o.get().put(var31, bytes2.at(post_inc(&mut var7)) as i16);
                        } else {
                            var30.u_as_n.get().put(
                                var31,
                                ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                    + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                    as i16,
                            );
                            var30.u_as_o.get().put(
                                var31,
                                ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                    + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                    as i16,
                            );
                        }
                        var30.k_ab_G.get().put(var31, bytes2.at(post_inc(&mut var7)));
                    }
                }
                var1 = var7;
                bytes2 = bytes.clone();
                var7 = var1;
                let var32: Ref<AnimatedSprite> = self.clone();
                if ({
                    var25 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                        as i16;
                    var25
                }) as i32
                    > 0
                {
                    var32.u_ab_A.set(Arr::<i8>::new(var25 as i32));
                    var32.k_as_s.set(Arr::<i16>::new(var25 as i32));
                    for var33 in 0..var25 as i32 {
                        var32.u_ab_A.get().put(var33, bytes2.at(post_inc(&mut var7)));
                        var32.k_as_s.get().put(
                            var33,
                            ((bytes2.at(post_inc(&mut var7)) as i32 & 255) + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                as i16,
                        );
                    }
                }
                var1 = var7;
                if self.u_i_x.get() <= 0 {
                    if u_z_j.get() {}
                } else {
                    if self.u_i_y.get() & 0x1000000 != 0 {
                        let var34: bool = true;
                        bytes2 = bytes.clone();
                        var7 = var1;
                        let var35: Ref<AnimatedSprite> = self.clone();
                        if var35.u_i_y.get() & 0x1000000 != 0 && var7 < bytes2.len() {
                            let var36: i16 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                as i16;
                            var35.palette_count.set(bytes2.at(post_inc(&mut var7)) as i32 & 255);
                            var35.u_i_z.set(bytes2.at(post_inc(&mut var7)) as i32 & 255);
                            if var35.u_i_z.get() == 0 {
                                var35.u_i_z.set(256);
                            }
                            if var35.palettes.get().is_null() {
                                var35.palettes.set(Arr::<Arr<i32>>::new(device_config::MAX_PALETTE_COUNT));
                            }
                            {
                                let mut var37: i32 = 0;
                                while var37 < var35.palette_count.get() {
                                    var35.palettes.put(var37, Arr::<i32>::new(var35.u_i_z.get()));
                                    if var36 as i32 == -30584 {
                                        {
                                            let mut var38: i32 = 0;
                                            while var38 < var35.u_i_z.get() {
                                                let mut var39: i32 = 0;
                                                if ({
                                                    var39 = (bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8)
                                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 16)
                                                        + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 24);
                                                    var39
                                                }) & -16777216
                                                    != -16777216
                                                {
                                                    var35.u_z_h.set(true);
                                                    if var39 & -16777216 != 0 {
                                                        var35.u_z_i.set(true);
                                                    }
                                                }
                                                var35.palettes.at(var37).put(var38, var39);
                                                var38 += 1;
                                            }
                                        }
                                    } else if var36 as i32 == 21781 {
                                        {
                                            let mut var40: i32 = 0;
                                            while var40 < var35.u_i_z.get() {
                                                let var41: i16 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                                    + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                                    as i16;
                                                let mut var42: i32 = -16777216;
                                                if var41 as i32 & 32768 != 32768 {
                                                    var42 = 0;
                                                    var35.u_z_h.set(true);
                                                }
                                                let mut var43: i32 = 0;
                                                if ({
                                                    var43 = var42
                                                        | (var41 as i32 & 31744) << 9
                                                        | (var41 as i32 & 992) << 6
                                                        | (var41 as i32 & 31) << 3;
                                                    var43
                                                }) == 0xf800f8
                                                {
                                                    var43 = 0xff00ff;
                                                }
                                                var35.palettes.at(var37).put(var40, var43);
                                                var40 += 1;
                                            }
                                        }
                                    }
                                    var37 += 1;
                                }
                            }
                            var35.u_s_a.set(
                                ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                    + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                    as i16,
                            );
                            if var35.u_s_a.get() as i32 == -23978 {
                                var35.u_z_h.set(true);
                                var35.u_z_i.set(true);
                            }
                            if var35.u_s_a.get() as i32 == 25840 || var35.u_s_a.get() as i32 == -22976 {
                                let mut var44: i32 = var35.u_i_z.get() - 1;
                                var35.u_i_e.set(1);
                                var35.u_i_f.set(0);
                                while var44 != 0 {
                                    var44 >>= 1;
                                    var35.u_i_e.set(var35.u_i_e.get() << 1);
                                    var35.u_i_f.inc();
                                }
                                var35.u_i_e.dec();
                            }
                            if var35.u_i_x.get() > 0 {
                                var35.u_ai_b.set(Arr::<i32>::new(var35.u_i_x.get()));
                                let mut var45: i32 = 0;
                                let var46: i32 = var7;
                                {
                                    let mut var47: i32 = 0;
                                    while var47 < var35.u_i_x.get() {
                                        let mut var48: i32 = 0;
                                        if var35.u_i_y.get() & 128 != 0 {
                                            var48 = (bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 16)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 24);
                                        } else {
                                            var48 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                                as i16 as i32;
                                        }
                                        var35.u_ai_b.put(var47, var45);
                                        var45 += var48;
                                        var7 += var48;
                                        var47 += 1;
                                    }
                                }
                                var7 = var46;
                                var35.u_ab_g.set(Arr::<i8>::new(var45));
                                {
                                    let mut var49: i32 = 0;
                                    while var49 < var35.u_i_x.get() {
                                        let mut var50: i32 = 0;
                                        if var35.u_i_y.get() & 128 != 0 {
                                            var50 = (bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 16)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 24);
                                        } else {
                                            var50 = ((bytes2.at(post_inc(&mut var7)) as i32 & 255)
                                                + ((bytes2.at(post_inc(&mut var7)) as i32 & 255) << 8))
                                                as i16 as i32;
                                        }
                                        var4 = var49;
                                        arraycopy(&bytes2, var7, &var35.u_ab_g.get(), var35.u_ai_b.at(var4), var50);
                                        var7 += var50;
                                        var49 += 1;
                                    }
                                }
                            }
                        }
                    }
                    if u_z_j.get() {}
                }
            })
            .is_err()
            {}
        }
    }

    pub fn um_b_241(&self) {
        self.u_ab_G.set(Arr::<i8>::NULL);
        self.u_aas_a.set(Arr::<Arr<i16>>::NULL);
        self.palettes.set(Arr::<Arr<i32>>::NULL);
        self.u_ab_g.set(Arr::<i8>::NULL);
        self.u_ai_b.set(Arr::<i32>::NULL);
        if u_z_j.get() {}
    }

    pub fn um_a_77(&self, var0: i32, var1: i32) -> i32 {
        return self.u_ab_D.at(self.k_as_s.at(var0) as i32 + var1) as i32 & 255;
    }

    pub fn um_a_67(&self, var0: i32) -> i32 {
        return self.u_ab_A.at(var0) as i32 & 255;
    }

    pub fn um_h_348(&self, var0: i32) -> i32 {
        return self.u_ab_c.at(var0) as i32 & 255;
    }

    pub fn um_b_243(&self, var0: i32) -> i32 {
        return self.u_as_a.at(var0) as i32 & 65535;
    }

    pub fn um_c_279(&self, var0: i32) -> i32 {
        return self.u_as_b.at(var0) as i32 & 65535;
    }

    pub fn um_d_300(&self, var0: i32) -> i32 {
        return self.u_as_n.at(var0) as i32;
    }

    pub fn um_e_319(&self, var0: i32) -> i32 {
        return self.u_as_o.at(var0) as i32;
    }

    pub fn um_i_357(&self, var0: i32) -> i32 {
        return self.u_as_d.at(var0) as i32;
    }

    pub fn um_j_365(&self, var0: i32) -> i32 {
        return self.u_as_e.at(var0) as i32;
    }

    pub fn um_f_330(&self, var0: i32) -> i32 {
        self.um_a_211(u_ai_q.get(), var0, 0, 0, 0);
        return u_ai_q.at(2) - u_ai_q.at(0);
    }

    pub fn um_g_339(&self, var0: i32) -> i32 {
        self.um_a_211(u_ai_q.get(), var0, 0, 0, 0);
        return u_ai_q.at(3) - u_ai_q.at(1);
    }

    pub fn um_b_248(&self, var0: i32, var1: i32) -> i32 {
        return self.um_i_357(self.u_as_c.at(var0) as i32 + var1);
    }

    pub fn um_c_284(&self, var0: i32, var1: i32) -> i32 {
        return self.um_j_365(self.u_as_c.at(var0) as i32 + var1);
    }

    pub fn um_d_305(&self, mut var0: i32, var1: i32) -> i32 {
        var0 = self.k_as_s.at(var0) as i32 + var1;
        return self.u_ab_C.at(var0) as i32 & 255;
    }

    pub fn um_a_211(&self, ints: Arr<i32>, var1: i32, var2: i32, var3: i32, var4: i32) {
        u_i_B.set(i32::MAX);
        u_i_C.set(i32::MAX);
        u_i_D.set(i32::MIN);
        u_i_E.set(i32::MIN);
        u_i_w.set(1);
        self.um_a_163(Graphics::NULL, var1, 0, 0, 0, 0, 0);
        u_i_w.set(0);
        ints.put(0, u_i_B.get());
        ints.put(1, u_i_C.get());
        ints.put(2, u_i_D.get());
        ints.put(3, u_i_E.get());
    }

    pub fn um_a_68(&self, var0: i32) -> Object {
        return if var0 >= 0 && var0 < self.palette_count.get() && !self.palettes.get().is_null() && var0 < self.palettes.len() {
            self.palettes.at(var0).into()
        } else {
            Object::NULL
        };
    }

    pub fn um_a_62(&self) -> i32 {
        return if self.u_ab_c.get().is_null() { 0 } else { self.u_ab_c.len() };
    }

    pub fn um_a_73(&self, var0: i32) -> bool {
        return if self.u_ai_b.get().is_null() { false } else { !self.u_ab_g.get().is_null() };
    }

    pub fn um_a_112(&self, var0: i32, var1: i32, ints: Arr<i32>, var3: i32) {
        if !self.u_as_m.get().is_null() && !ints.is_null() {
            let mut var4: i32 = self.u_as_m.at(var0) as i32;
            let mut var5: i32 = 0;
            if ({
                var5 = ({
                    var5 = self.u_as_m.at(var0 + 1) as i32;
                    var5
                }) - var4;
                var5
            }) > 0
                && var1 < var5
            {
                var4 = var4 + var1 << 2;
                if self.u_i_y.get() & 1024 == 0 {
                    if !self.u_ab_w.get().is_null() {
                        ints.put(0, self.u_ab_w.at(var4) as i32);
                        ints.put(1, self.u_ab_w.at(var4 + 1) as i32);
                        ints.put(2, self.u_ab_w.at(var4 + 2) as i32 & 255);
                        ints.put(3, self.u_ab_w.at(var4 + 3) as i32 & 255);
                    }
                    return;
                }
                if self.u_as_l.get().is_null() {
                    return;
                }
                ints.put(0, self.u_as_l.at(var4) as i32);
                ints.put(1, self.u_as_l.at(var4 + 1) as i32);
                ints.put(2, self.u_as_l.at(var4 + 2) as i32 & 65535);
                ints.put(3, self.u_as_l.at(var4 + 3) as i32 & 65535);
            } else {
                ints.put(0, 0);
                ints.put(1, 0);
                ints.put(2, 0);
                ints.put(3, 0);
            }
        }
    }

    pub fn um_a_126(&self, var0: i32, ints: Arr<i32>) {
        self.palettes.put(1, ints.clone());
    }

    pub fn um_a_164(
        &self,
        g: Graphics,
        mut var1: i32,
        mut var2: i32,
        var3: i32,
        var4: i32,
        var5: i32,
        mut var6: i32,
        mut var7: i32,
    ) {
        var1 = self.k_as_s.at(var1) as i32 + var2;
        var2 = self.u_ab_C.at(var1) as i32 & 255;
        if var5 & 1 != 0 {
            var6 = 0 + self.um_d_300(var1);
        } else {
            var6 = 0 - self.um_d_300(var1);
        }
        if var5 & 2 != 0 {
            var7 = 0 + self.um_e_319(var1);
        } else {
            var7 = 0 - self.um_e_319(var1);
        }
        self.um_a_163(g.clone(), var2, var3 - var6, var4 - var7, var5 ^ self.k_ab_G.at(var1) as i32 & 15, var6, var7);
    }

    pub fn um_a_163(&self, g: Graphics, var1: i32, var2: i32, var3: i32, var4: i32, var5: i32, var6: i32) {
        if !hd::draw_wide(self.clone(), g.clone(), var1, var2, var3) {
            self.draw(g.clone(), var1, var2, var3, var4, var5, var6);
        }
    }

    pub fn draw(&self, g: Graphics, var1: i32, var2: i32, var3: i32, var4: i32, var5: i32, var6: i32) {
        let mut var7: i32 = 0;
        if ({
            var7 = self.um_h_348(var1);
            var7
        }) > 0
        {
            for var8 in 0..var7 {
                self.um_b_272(g.clone(), var1, var8, var2, var3, var4, var5, var6);
            }
        }
    }

    pub fn um_b_272(
        &self,
        mut g: Graphics,
        mut var1: i32,
        mut var2: i32,
        mut var3: i32,
        mut var4: i32,
        mut var5: i32,
        mut var6: i32,
        mut var7: i32,
    ) {
        var1 = self.u_as_c.at(var1) as i32 + var2;
        var2 = self.u_ab_e.at(var1) as i32 & 255;
        var6 = self.u_ab_d.at(var1) as i32 & 255;
        let mut var8: i32 = 0;
        let mut var9: i32 = 0;
        var8 = self.um_b_243(var6);
        var9 = self.um_c_279(var6);
        if ({
            var2 = var5 ^ var2;
            var2
        }) & 4
            != 0
        {
            var7 = var8;
            var8 = var9;
            var9 = var7;
        }
        if var5 & 1 != 0 {
            var7 = -(self.um_i_357(var1) + var8);
        } else {
            var7 = self.um_i_357(var1);
        }
        if var5 & 2 != 0 {
            var1 = -(self.um_j_365(var1) + var9);
        } else {
            var1 = self.um_j_365(var1);
        }
        var3 += var7;
        var4 += var1;
        let mut var10: i32 = var2 & 15;
        let var11: i32 = var4;
        var2 = var3;
        var1 = var6;
        g = g.clone();
        let var12: Ref<AnimatedSprite> = self.clone();
        var5 = self.um_b_243(var1);
        var6 = var12.um_c_279(var1);
        var7 = var5;
        var8 = var6;
        if var10 & 4 != 0 {
            var5 = var6;
            var6 = var7;
        }
        if var12.u_ab_h.at(var1) as i32 != 0 && !g.is_null() {
            g.set_color(var12.u_ai_p.at(var1));
            match var12.u_ab_h.at(var1) {
                1 => {
                    game_engine::um_d_310(var2, var11, pre_dec(&mut var5), pre_dec(&mut var6));
                }
                2 => {
                    if var12.u_ai_p.at(var1) & -16777216 != -16777216 && var12.u_ai_p.at(var1) & -16777216 != 0 {
                        game_engine::set_translucent_fill_color(var12.u_ai_p.at(var1));
                        game_engine::fill_rect_translucent(g.clone(), var2, var11, var5, var6);
                    } else {
                        game_engine::um_c_295(g.clone(), var2, var11, var5, var6);
                    }
                }
                3 | 4 => {
                    if ({
                        var9 = var12.um_k_373(var1);
                        var9
                    }) != -1
                    {
                        let mut var13: i32 = var12.u_as_h.at(var9) as i32;
                        let mut var14: i32 = var12.u_as_h.at(var9 + 1) as i32;
                        if var10 & 1 != 0 {
                            var13 = 90 - var13;
                        }
                        if var10 & 2 != 0 {
                            var13 = -var13;
                            var14 = -var14;
                        }
                        if var10 & 4 != 0 {
                            var13 -= 90;
                        }
                        if var12.u_ab_h.at(var1) as i32 == 3 {
                            g.draw_arc(var2, var11, var5, var6, var13, var14);
                            return;
                        }
                        g.fill_arc(var2, var11, var5, var6, var13, var14);
                    }
                }
                6 | 7 => {
                    if ({
                        var9 = var12.um_k_373(var1);
                        var9
                    }) == -1
                    {
                        return;
                    }
                    let var15: i16 = var12.u_as_h.at(var9);
                    let var16: i16 = var12.u_as_h.at(var9 + 1);
                    let var17: i16 = var12.u_as_h.at(var9 + 2);
                    let var18: i16 = var12.u_as_h.at(var9 + 3);
                    if var12.u_ab_h.at(var1) as i32 != 6 {
                        g.fill_triangle(
                            var2,
                            var11,
                            var2 + var15 as i32,
                            var11 + var16 as i32,
                            var2 + var17 as i32,
                            var11 + var18 as i32,
                        );
                        return;
                    }
                    g.draw_line(var2, var11, var2 + var15 as i32, var11 + var16 as i32);
                    g.draw_line(var2 + var15 as i32, var11 + var16 as i32, var2 + var17 as i32, var11 + var18 as i32);
                    g.draw_line(var2, var11, var2 + var17 as i32, var11 + var18 as i32);
                }
                _ => {
                    return;
                }
            }
        } else {
            if u_i_w.get() == 1 {
                if var2 < u_i_B.get() {
                    u_i_B.set(var2);
                }
                if var11 < u_i_C.get() {
                    u_i_C.set(var11);
                }
                if var2 + var5 > u_i_D.get() {
                    u_i_D.set(var2 + var5);
                }
                if var11 + var6 > u_i_E.get() {
                    u_i_E.set(var11 + var6);
                }
                return;
            }
            if var5 <= 0 || var6 <= 0 {
                return;
            }
            if game_engine::um_a_161(g.clone()) {
                var9 = game_engine::um_a_159(g.clone());
                let var19: i32 = game_engine::um_b_269(g.clone());
                let var20: i32 = game_engine::um_c_293(g.clone());
                let var21: i32 = game_engine::um_d_313(g.clone());
                if var2 + var5 < var9 || var11 + var6 < var19 || var2 >= var9 + var20 || var11 >= var19 + var21 {
                    return;
                }
            }
            let mut ints: Arr<i32> = Arr::<i32>::NULL;
            let mut image: Image = Image::NULL;
            if var12.u_i_y.get() & 0x1000008 != 0 {
                if !var12.u_aaimage_a.get().is_null() && !var12.u_aaimage_a.at(var12.u_i_A.get()).is_null() {
                    image = var12.u_aaimage_a.at(var12.u_i_A.get()).at(var1);
                }
                if !var12.u_aaai_a.get().is_null() && !var12.u_aaai_a.at(var12.u_i_A.get()).is_null() {
                    ints = var12.u_aaai_a.at(var12.u_i_A.get()).at(var1);
                }
                let mut var24: bool = var12.u_z_h.get();
                if image.is_null() {
                    let mut ints2: Arr<i32> = Arr::<i32>::NULL;
                    if ({
                        ints2 = ints.clone();
                        ints2.clone()
                    })
                    .is_null()
                    {
                        ints2 = var12.um_a_75(var1);
                    }
                    if ints2.is_null() {
                        return;
                    }
                    game_engine::um_a_172(g.clone(), ints2.clone(), 0, var7, var2, var11, var7, var8, var24, var24, var10);
                    return;
                }
                {
                    var5 = image.get_width();
                    var6 = image.get_height();
                    let var29: i32 = u_ai_c.at(var10 & 7);
                    let var30: bool = false;
                    let var31: bool = false;
                    let image2: Image = image.clone();
                    if !image2.is_null() {
                        if u_ai_c.at(var10 & 7) == 0 {
                            g.draw_image(image.clone(), var2, var11, 0);
                            return;
                        }
                        g.draw_region(image.clone(), 0, 0, var5, var6, u_ai_c.at(var10 & 7), var2, var11, 0);
                    }
                }
            }
        }
    }

    pub fn um_a_85(&self, var0: i32, var1: i32, mut var2: i32, mut var3: i32) {
        self.um_b_246(var0);
        if self.u_i_x.get() != 0 {
            if var2 == -1 {
                var2 = self.u_i_x.get() - 1;
            }
            if self.u_i_y.get() & 0x1000008 != 0 {
                if var3 >= 0 {
                    for var4 in var1..=var2 {
                        self.u_aaimage_a.at(var0).put(var4, self.u_aaimage_a.at(var3).at(var4));
                    }
                } else {
                    var3 = self.u_i_A.get();
                    self.u_i_A.set(var0);
                    if u_z_j.get() {}
                    for var5 in var1..=var2 {
                        if self.u_ab_h.at(var5) as i32 == 0 {
                            let var6: i32 = self.um_b_243(var5);
                            let var7: i32 = self.um_c_279(var5);
                            let mut ints: Arr<i32> = Arr::<i32>::NULL;
                            if var6 > 0
                                && var7 > 0
                                && !({
                                    ints = self.um_a_75(var5);
                                    ints.clone()
                                })
                                .is_null()
                            {
                                let var9: i32 = var5;
                                let var10: i32 = var0;
                                let var11: i32 = var7;
                                let var12: i32 = var6;
                                let ints2: Arr<i32> = ints.clone();
                                let var14: Ref<AnimatedSprite> = self.clone();
                                let var15: i32 = var12 * var11;
                                let mut var16: bool = false;
                                for var17 in 0..var15 {
                                    if ints2.at(var17) & -16777216 != -16777216 {
                                        var16 = true;
                                        break;
                                    }
                                }
                                var14.u_aaimage_a.at(var10).put(var9, game_engine::um_a_213(ints2.clone(), var12, var11, var16));
                            }
                        }
                    }
                    if u_z_j.get() {}
                    self.u_i_A.set(var3);
                }
            }
            if u_z_j.get() {}
        }
    }

    pub fn um_a_81(&self, var0: i32, var1: i32, var2: i32) {
        let var3: bool = u_z_j.get();
        if u_z_j.get() {
            u_z_j.set(false);
        }
        let var4: i32 = self.um_h_348(var1);
        for var5 in 0..var4 {
            let mut var6: i32 = var5;
            let mut var7: i32 = var1;
            let mut var8: Ref<AnimatedSprite> = self.clone();
            let mut var9: i32 = self.u_as_c.at(var7) as i32 + var6;
            var9 = var8.u_ab_d.at(var9) as i32 & 255;
            var6 = var0;
            var7 = var9;
            var8 = self.clone();
            if (if !self.u_aaimage_a.get().is_null()
                && var6 >= 0
                && var6 < var8.u_aaimage_a.len()
                && !var8.u_aaimage_a.at(var6).is_null()
                && var7 >= 0
                && var7 < var8.u_aaimage_a.at(var6).len()
            {
                var8.u_aaimage_a.at(var6).at(var7)
            } else {
                if !var8.u_aaaimage_a.get().is_null()
                    && var6 >= 0
                    && var6 < var8.u_aaaimage_a.len()
                    && !var8.u_aaaimage_a.at(var6).is_null()
                    && var7 >= 0
                    && var7 < var8.u_aaaimage_a.at(var6).len()
                {
                    var8.u_aaaimage_a.at(var6).at(var7).at(0)
                } else {
                    Image::NULL
                }
            })
            .is_null()
            {
                self.um_a_85(var0, var9, var9, -1);
            }
        }
        u_z_j.set(var3);
        if var3 {}
    }

    pub fn um_b_246(&self, var0: i32) {
        if self.u_aaimage_a.get().is_null() {
            self.u_aaimage_a.set(Arr::<Arr<Image>>::new(self.palette_count.get()));
        }
        if self.u_aaimage_a.at(var0).is_null() {
            self.u_aaimage_a.put(var0, Arr::<Image>::new(self.u_i_x.get()));
        }
    }

    pub fn um_c_277(&self) {}

    pub fn um_k_373(&self, var0: i32) -> i32 {
        if !self.u_as_i.get().is_null() {
            {
                let mut var1: i8 = 0;
                while (var1 as i32) < self.u_as_i.len() {
                    if self.u_as_i.at(var1 as i32) as i32 == var0 {
                        return self.u_as_i.at(var1 as i32 + 1) as i32;
                    }
                    var1 = (var1 as i32 + 2) as i8;
                }
            }
        }
        return -1;
    }

    pub fn um_a_75(&self, var0: i32) -> Arr<i32> {
        if self.um_a_73(var0) {
            let var1: i32 = var0;
            if self.um_a_199(self.u_ab_g.get(), self.u_ai_b.at(var1), self.um_b_243(var0), self.um_c_279(var0)) {
                return SHARED_DECODE_BUFFER.get();
            }
        }
        return Arr::<i32>::NULL;
    }

    pub fn um_a_199(&self, bytes: Arr<i8>, mut var1: i32, mut var2: i32, var3: i32) -> bool {
        let mut var4: i32 = 0;
        var2 *= var3;
        if SHARED_DECODE_BUFFER.get().is_null() {
            SHARED_DECODE_BUFFER.set(Arr::<i32>::new(device_config::SPRITE_SCRATCH_BUFFER_SIZE.get()));
        }
        let mut ints: Arr<i32> = Arr::<i32>::NULL;
        if self.palettes.get().is_null() {
            return false;
        }
        if ({
            ints = self.palettes.at(self.u_i_A.get());
            ints.clone()
        })
        .is_null()
        {
            return false;
        }
        let mut var6: i32 = 0;
        let mut var7: i8 = 0;
        if self.u_s_a.get() as i32 == 25840 {
            while var4 < var2 {
                let mut var8: i32 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                var6 = ints.at(var8 & self.u_i_e.get());
                var8 >>= self.u_i_f.get();
                while post_dec(&mut var8) >= 0 {
                    SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), var6);
                }
            }
        } else if self.u_s_a.get() as i32 == 10225 {
            while var4 < var2 {
                let mut var9: i32 = 0;
                if ({
                    var9 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                    var9
                }) > 127
                {
                    let var10: i32 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                    var6 = ints.at(var10);
                    var9 -= 128;
                    while post_dec(&mut var9) > 0 {
                        SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), var6);
                    }
                } else {
                    SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var9));
                }
            }
        } else if self.u_s_a.get() as i32 == 22258 {
            while var4 < var2 {
                let mut var11: i32 = 0;
                if ({
                    var11 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                    var11
                }) > 127
                {
                    var11 -= 128;
                    while post_dec(&mut var11) > 0 {
                        SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(bytes.at(post_inc(&mut var1)) as i32 & 255));
                    }
                } else {
                    var6 = ints.at(bytes.at(post_inc(&mut var1)) as i32 & 255);
                    while post_dec(&mut var11) > 0 {
                        SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), var6);
                    }
                }
            }
        } else if self.u_s_a.get() as i32 == 5632 {
            let mut var12: i32 = 0;
            var2 = ({
                var12 = var2 + (if var2 & 1 == 0 { 0 } else { 2 });
                var12
            }) >> 1;
            while pre_dec(&mut var2) >= 0 {
                let var13: i8 = bytes.at(post_inc(&mut var1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var13 as i32 >> 4 & 15));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var13 as i32 & 15));
            }
        } else if self.u_s_a.get() as i32 == 1024 {
            let mut var14: i32 = 0;
            var2 = ({
                var14 = var2 + (if var2 & 3 == 0 { 0 } else { 4 });
                var14
            }) >> 2;
            while pre_dec(&mut var2) >= 0 {
                let var15: i8 = bytes.at(post_inc(&mut var1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var15 as i32 >> 6 & 3));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var15 as i32 >> 4 & 3));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var15 as i32 >> 2 & 3));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var15 as i32 & 3));
            }
        } else if self.u_s_a.get() as i32 == 512 {
            let mut var16: i32 = 0;
            var2 = ({
                var16 = var2 + (if var2 & 7 == 0 { 0 } else { 8 });
                var16
            }) >> 3;
            while pre_dec(&mut var2) >= 0 {
                let var17: i8 = bytes.at(post_inc(&mut var1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 >> 7 & 1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 >> 6 & 1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 >> 5 & 1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 >> 4 & 1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 >> 3 & 1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 >> 2 & 1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 >> 1 & 1));
                SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(var17 as i32 & 1));
            }
        } else if self.u_s_a.get() as i32 == -23978 {
            while var4 < var2 {
                let mut var18: i32 = 0;
                if ({
                    var18 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                    var18
                }) > 127
                {
                    var18 -= 128;
                    while post_dec(&mut var18) > 0 {
                        SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), ints.at(bytes.at(post_inc(&mut var1)) as i32 & 255));
                    }
                } else {
                    var6 = ints.at(bytes.at(post_inc(&mut var1)) as i32 & 255);
                    while post_dec(&mut var18) > 0 {
                        SHARED_DECODE_BUFFER.get().put(post_inc(&mut var4), var6);
                    }
                }
            }
            var4 = 0;
            while var4 < var2 {
                let mut var19: i32 = 0;
                if ({
                    var19 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                    var19
                }) == 254
                {
                    let mut var20: i32 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                    var19 = bytes.at(post_inc(&mut var1)) as i32 & 255;
                    while post_dec(&mut var20) > 0 {
                        SHARED_DECODE_BUFFER.put(var4, var19 << 24 | SHARED_DECODE_BUFFER.at(var4) & 0xffffff);
                        var4 += 1;
                    }
                } else {
                    SHARED_DECODE_BUFFER.put(var4, var19 << 24 | SHARED_DECODE_BUFFER.at(var4) & 0xffffff);
                    var4 += 1;
                }
            }
        }
        return true;
    }

    pub fn um_a_215(&self, shorts: Arr<i16>) {
        {
            self.u_s_b.set(shorts.at(0));
            self.u_aas_b.set(Arr::<Arr<i16>>::new(self.u_s_b.get() as i32));
            let mut var1: i32 = 1;
            {
                let mut var2: i32 = 0;
                while var2 < self.u_s_b.get() as i32 {
                    self.u_aas_b.put(var2, Arr::<i16>::new(2));
                    self.u_aas_b.at(var2).put(0, shorts.at(post_inc(&mut var1)));
                    self.u_aas_b.at(var2).put(1, shorts.at(post_inc(&mut var1)));
                    var2 += 1;
                }
            }
            let mut var3: i32 = var1;
            while var3 < shorts.len() {
                let var4: i16 = shorts.at(post_inc(&mut var3));
                let mut var5: i16 = 0;
                let mut shorts2: Arr<i16> = Arr::<i16>::NULL;
                ({
                    shorts2 = Arr::<i16>::new(
                        ((({
                            var5 = shorts.at(post_inc(&mut var3));
                            var5
                        }) as i32)
                            << 1)
                            + 2,
                    );
                    shorts2.clone()
                })
                .put(0, self.u_aas_b.at(var4 as i32).at(0));
                shorts2.put(1, self.u_aas_b.at(var4 as i32).at(1));
                for var7 in 0..var5 as i32 {
                    shorts2.put((var7 << 1) + 2, shorts.at(post_inc(&mut var3)));
                    shorts2.put((var7 << 1) + 3, shorts.at(post_inc(&mut var3)));
                }
                self.u_aas_b.put(var4 as i32, shorts2.clone());
            }
            let mut sprite: Ref<AnimatedSprite> = Ref::<AnimatedSprite>::NULL;
            ({
                sprite = self.clone();
                sprite.clone()
            })
            .u_i_p
            .set(-sprite.um_c_284(0, 0));
            let var9: i32 = sprite.um_c_284(0, 1);
            sprite.u_i_c.set(sprite.u_i_p.get() + var9);
            let sprite2: Ref<AnimatedSprite> = sprite.clone();
            sprite2.u_i_m.set(sprite2.um_c_284(0, 2) - sprite2.um_c_284(0, 1));
            let sprite3: Ref<AnimatedSprite> = sprite.clone();
            sprite3.u_i_o.set(sprite3.um_b_248(sprite3.um_l_381(32), 0));
            return;
        }
    }

    pub fn um_l_381(&self, var0: i32) -> i32 {
        let var1: i32 = var0 % self.u_s_b.get() as i32;
        if self.u_aas_b.at(var1).at(0) as i32 == var0 {
            return self.u_aas_b.at(var1).at(1) as i32;
        }
        let mut var2: i32 = 2;
        let var3: i32 = self.u_aas_b.at(var1).len();
        while var2 < var3 && self.u_aas_b.at(var1).at(var2) as i32 != var0 {
            var2 += 2;
        }
        return (if var2 >= var3 { 1 } else { self.u_aas_b.at(var1).at(var2 + 1) }) as i32;
    }

    pub fn um_b_240(&self) -> i32 {
        return self.u_i_m.get();
    }

    pub fn um_c_276(&self) -> i32 {
        return self.u_i_c.get();
    }

    pub fn um_d_297(&self) -> i32 {
        return self.u_i_c.get();
    }

    pub fn um_d_298(&self) {
        self.u_i_c.set(-self.um_c_284(0, 0) + self.um_c_284(0, 1));
    }

    pub fn um_a_149(&self, text: JStr, var1: i32) -> Arr<i16> {
        if u_as_g.get().is_null() {
            u_as_g.set(Arr::<i16>::new(device_config::WRAP_LINES_BUFFER_SIZE));
        }
        let var2: i32 = text.length();
        let mut var3: i16 = 0;
        let mut var4: i32 = 1;
        let mut var5: i32 = 0;
        let mut var6: bool = self.u_z_g.get();
        let mut var7: bool = false;
        let mut var8: i16 = 0;
        let mut var9: bool = self.u_z_g.get();
        {
            let mut var10: i32 = 0;
            while var10 < var2 {
                'next2: {
                    let mut var11: i32 = 0;
                    if ({
                        var11 = text.char_at(var10) as i32;
                        var11
                    }) == 32
                    {
                        if var11 == 32 {
                            var3 = (var3 as i32 + self.u_i_o.get()) as i16;
                        }
                        var5 = var10 as i16 as i32;
                        var6 = var9;
                        var7 = true;
                        var8 = 0;
                        if var3 as i32 > var1 {
                            var7 = false;
                            {
                                let mut i: i32 = var5;
                                while i >= 0 && text.char_at(i) as i32 == 32 {
                                    if text.char_at(i) as i32 == 32 {
                                        var3 = (var3 as i32 - self.u_i_o.get()) as i16;
                                    }
                                    i -= 1;
                                }
                            }
                            while var5 < var2 && text.char_at(var5) as i32 == 32 {
                                var5 += 1;
                            }
                            var10 = pre_dec(&mut var5);
                            var9 = var6;
                            u_as_g.get().put(post_inc(&mut var4), (var5 + 1) as i16);
                            u_as_g.get().put(post_inc(&mut var4), var3);
                            var3 = 0;
                        }
                    } else if var11 == 92 {
                        if text.char_at(pre_inc(&mut var10)) as i32 == 94 {
                            var9 = !var9;
                        }
                    } else if var11 == 10 {
                        u_as_g.get().put(post_inc(&mut var4), var10 as i16);
                        u_as_g.get().put(post_inc(&mut var4), var3);
                        var3 = 0;
                        var8 = 0;
                    } else {
                        if var11 < 32 {
                            if var11 == 1 {
                                var10 += 1;
                                break 'next2;
                            }
                            if var11 != 2 {
                                break 'next2;
                            }
                            var11 = text.char_at(pre_inc(&mut var10)) as i32;
                        } else {
                            var11 = self.um_l_381(var11);
                        }
                        if var11 > self.um_a_62() {
                            var11 = 0;
                        }
                        var11 = (self.um_m_387(var11) + self.u_i_n.get()) as u16 as i32;
                        if var9 {
                            var11 += 1;
                        }
                        var8 = (var8 as i32 + var11) as i16;
                        if ({
                            var3 = (var3 as i32 + var11) as i16;
                            var3
                        }) as i32
                            > var1
                            && var7
                        {
                            var7 = false;
                            {
                                let mut i2: i32 = var5;
                                while i2 >= 0 && text.char_at(i2) as i32 == 32 {
                                    if text.char_at(i2) as i32 == 32 {
                                        var3 = (var3 as i32 - self.u_i_o.get()) as i16;
                                    }
                                    i2 -= 1;
                                }
                            }
                            u_as_g.get().put(post_inc(&mut var4), (var5 + 1) as i16);
                            u_as_g.get().put(post_inc(&mut var4), (var3 as i32 - var8 as i32) as i16);
                            var3 = 0;
                            var10 = var5;
                            var9 = var6;
                        }
                    }
                }
                var10 += 1;
            }
        }
        u_as_g.get().put(post_inc(&mut var4), var2 as i16);
        u_as_g.get().put(post_inc(&mut var4), var3);
        u_as_g.put(0, (var4 / 2) as i16);
        return u_as_g.get();
    }

    pub fn um_a_146(&self, text: JStr, var1: i32) -> JStr {
        let mut text2: JStr = jstr("");
        let mut var3: i16 = 0;
        let shorts: Arr<i16> = self.um_a_149(text.clone(), 550);
        {
            let mut var5: i32 = 0;
            while var5 < shorts.at(0) as i32 {
                if var3 as i32 != 0 && (var3 as i32 >= text.length() || text.char_at(var3 as i32) as i32 != 10) {
                    text2 = JStr::concat(&[&text2.clone(), &jstr("\n")]);
                }
                text2 = JStr::concat(&[&text2.clone(), &text.substring_2(var3 as i32, shorts.at((var5 << 1) + 1) as i32)]);
                var3 = shorts.at((var5 << 1) + 1);
                var5 += 1;
            }
        }
        return text2.clone();
    }

    pub fn um_a_167(
        &self,
        g: Graphics,
        text: JStr,
        shorts: Arr<i16>,
        var3: i32,
        mut var4: i32,
        var5: i32,
        var6: i32,
        var7: i32,
        mut var8: i32,
    ) {
        let var9: i16 = shorts.at(0);
        var8 = self.u_i_c.get();
        let mut var10: i16 = var9;
        if var10 as i32 + 0 > var10 as i32 {
            var10 = var10;
        }
        var8 = self.u_i_m.get() + var8;
        if var7 & 32 != 0 {
            var4 -= var8 * (var10 as i32 - 1);
        } else if var7 & 2 != 0 {
            var4 -= var8 * (var10 as i32 - 1) >> 1;
        }
        u_i_l.set(self.u_i_A.get());
        let mut var11: i32 = 0;
        {
            let mut var12: i32 = 0;
            while var12 < var9 as i32 && var11 <= var10 as i32 - 1 {
                u_i_r.set((if var12 > 0 { shorts.at((var12 - 1 << 1) + 1) } else { 0 }) as i32);
                u_i_s.set(shorts.at((var12 << 1) + 1) as i32);
                if u_i_r.get() < text.length() && text.char_at(u_i_r.get()) as i32 == 10 {
                    u_i_r.inc();
                }
                let mut var13: i32 = var3;
                let mut var14: i32 = var4 + var11 * var8;
                if var7 & 43 != 0 {
                    if var7 & 8 != 0 {
                        var13 = var3 - shorts.at(var12 + 1 << 1) as i32;
                    } else if var7 & 1 != 0 {
                        var13 = var3 - (shorts.at(var12 + 1 << 1) as i32 >> 1);
                    }
                    if var7 & 32 != 0 {
                        var14 -= self.u_i_c.get();
                    } else if var7 & 2 != 0 {
                        var14 -= self.u_i_c.get() >> 1;
                    }
                }
                self.um_a_166(g.clone(), text.clone(), var13, var14, 0, false);
                var12 += 1;
                var11 += 1;
            }
        }
        u_i_r.set(-1);
        u_i_s.set(-1);
        u_i_t.set(-1);
        self.u_i_A.set(u_i_l.get());
    }

    pub fn um_a_158(&self, text: JStr, chars: Arr<u16>) {
        if !text.is_null() || !chars.is_null() {
            TEXT_WIDTH.set(0);
            u_i_b.set(self.u_i_c.get());
            let mut var2: i32 = 0;
            let var3: bool = !text.is_null();
            let var4: i32 = if u_i_r.get() >= 0 { u_i_r.get() } else { 0 };
            let mut var5: i32 = 0;
            if var3 {
                var5 = if u_i_s.get() >= 0 { u_i_s.get() } else { text.length() };
            } else {
                var5 = if u_i_s.get() >= 0 { u_i_s.get() } else { chars.len() };
            }
            let mut var6: bool = self.u_z_g.get();
            {
                let mut var7: i32 = var4;
                while var7 < var5 {
                    'next2: {
                        let mut var8: i32 = (if var3 { text.char_at(var7) } else { chars.at(var7) }) as i32;
                        if var8 == 92 {
                            var7 += 1;
                            if (if var3 { text.char_at(var7) } else { chars.at(var7) }) as i32 == 94 {
                                var6 = !var6;
                            }
                        } else {
                            let mut var9: i32 = 0;
                            if var8 > 32 {
                                var9 = self.um_l_381(var8);
                            } else {
                                if var8 == 32 {
                                    if var8 == 32 {
                                        var2 += self.u_i_o.get();
                                    }
                                    break 'next2;
                                }
                                if var8 == 32 {
                                    var2 += self.u_i_o.get();
                                    break 'next2;
                                }
                                if var8 == 10 {
                                    if var2 > TEXT_WIDTH.get() {
                                        TEXT_WIDTH.set(var2);
                                    }
                                    var2 = 0;
                                    u_i_b.set(u_i_b.get() + self.u_i_m.get() + self.u_i_c.get());
                                    break 'next2;
                                }
                                if var8 == 1 {
                                    var7 += 1;
                                    break 'next2;
                                }
                                if var8 != 2 {
                                    break 'next2;
                                }
                                var7 += 1;
                                var9 = (if var3 { text.char_at(var7) } else { chars.at(var7) }) as i32;
                            }
                            var8 = var9;
                            var2 += self.um_m_387(var8);
                            if var6 {
                                var2 += 1;
                            }
                        }
                    }
                    var7 += 1;
                }
            }
            if var2 > TEXT_WIDTH.get() {
                TEXT_WIDTH.set(var2);
            }
            if TEXT_WIDTH.get() > 0 {
                TEXT_WIDTH.set(TEXT_WIDTH.get() - self.u_i_n.get());
                return;
            }
        }
    }

    pub fn um_a_166(&self, mut g: Graphics, mut text: JStr, mut var2: i32, mut var3: i32, mut var4: i32, mut var5: bool) {
        var5 = var5;
        var4 = var4;
        var3 = var3;
        var2 = var2;
        let obj: Object = Object::NULL;
        text = text.clone();
        g = g.clone();
        if !text.is_null() {
            var3 += self.u_i_p.get();
            let var7: bool = !text.is_null();
            self.um_a_158(text.clone(), Arr::<u16>::NULL);
            if var4 & 43 != 0 {
                if var4 & 8 != 0 {
                    var2 -= TEXT_WIDTH.get();
                } else if var4 & 1 != 0 {
                    var2 -= TEXT_WIDTH.get() >> 1;
                }
                if var4 & 32 != 0 {
                    var3 -= u_i_b.get();
                } else if var4 & 2 != 0 {
                    var3 -= u_i_b.get() >> 1;
                }
            }
            var4 = var2;
            var3 = var3;
            if var5 {
                u_i_l.set(self.u_i_A.get());
            }
            let mut var8: i32 = if u_i_r.get() >= 0 { u_i_r.get() } else { 0 };
            let mut var9: i32 = 0;
            if var7 {
                var9 = if u_i_s.get() >= 0 { u_i_s.get() } else { text.length() };
            } else {
                var9 = if u_i_s.get() >= 0 { u_i_s.get() } else { Arr::<Object>::NULL.len() };
            }
            if u_i_t.get() >= 0 && var9 > u_i_t.get() {
                var9 = u_i_t.get();
            }
            {
                let mut var10: i32 = var8;
                while var10 < var9 {
                    'next2: {
                        let mut var11: i32 = (if var7 { text.char_at(var10) } else { 0 }) as i32;
                        if var11 == 92 {
                            var10 += 1;
                            let mut var12: u16 = 0;
                            if ({
                                var12 = if var7 { text.char_at(var10) } else { 0 };
                                var12
                            }) as i32
                                == 95
                            {
                                self.u_z_f.set(!self.u_z_f.get());
                            } else if var12 as i32 == 94 {
                                self.u_z_g.set(!self.u_z_g.get());
                            } else {
                                var11 = var12 as i32 & 255;
                                self.um_a_72(var11 - 48);
                            }
                        } else {
                            let mut var13: i32 = 0;
                            if var11 > 32 {
                                var13 = self.um_l_381(var11);
                            } else {
                                if var11 == 32 {
                                    if self.u_z_f.get() {
                                        {
                                            let var14: i32 = self.um_l_381(95);
                                            var8 = var4 + (self.u_i_o.get() - self.um_m_387(var14) >> 1);
                                            let var15: i32 = var3;
                                            let var16: i32 = var8;
                                            var11 = var14;
                                            let g2: Graphics = g.clone();
                                            self.um_a_163(g2.clone(), var11, var16, var15, 0, 0, 0);
                                        }
                                    }
                                    var4 += self.u_i_o.get();
                                    break 'next2;
                                }
                                if var11 == 10 {
                                    var4 = var2;
                                    var3 += self.u_i_m.get() + self.u_i_c.get();
                                    break 'next2;
                                }
                                if var11 == 1 {
                                    var10 += 1;
                                    let mut var19: u16 = 0;
                                    if (({
                                        var19 = if var7 { text.char_at(var10) } else { 0 };
                                        var19
                                    }) as i32)
                                        < self.palette_count.get()
                                    {
                                        self.um_a_72(var19 as i32);
                                    }
                                    if var19 as i32 == 255 {
                                        self.u_i_A.set(u_i_l.get());
                                    }
                                    break 'next2;
                                }
                                if var11 != 2 {
                                    break 'next2;
                                }
                                var10 += 1;
                                var13 = (if var7 { text.char_at(var10) } else { 0 }) as i32;
                            }
                            var11 = var13;
                            {
                                let mut var20: i32 = var3;
                                let mut var21: i32 = var4;
                                let mut var22: i32 = var11;
                                let mut g3: Graphics = g.clone();
                                self.um_a_163(g3.clone(), var22, var21, var20, 0, 0, 0);
                                if self.u_z_f.get() {
                                    let var24: i32 = self.um_l_381(95);
                                    var8 = var4 + (self.um_m_387(var11) - self.um_m_387(var24) >> 1);
                                    var20 = var3;
                                    var21 = var8;
                                    var22 = var24;
                                    g3 = g.clone();
                                    self.um_a_163(g3.clone(), var22, var21, var20, 0, 0, 0);
                                }
                                if self.u_z_g.get() {
                                    var4 += 1;
                                    var20 = var3;
                                    var21 = var4;
                                    var22 = var11;
                                    g3 = g.clone();
                                    self.um_a_163(g3.clone(), var22, var21, var20, 0, 0, 0);
                                }
                                var4 += self.um_m_387(var11) + self.u_i_n.get();
                            }
                        }
                    }
                    var10 += 1;
                }
            }
            if var5 {
                self.u_i_A.set(u_i_l.get());
            }
        }
    }

    pub fn um_m_387(&self, var0: i32) -> i32 {
        return self.um_b_248(var0, 0);
    }

    pub fn um_a_72(&self, var0: i32) {
        if var0 < self.palette_count.get() && var0 >= 0 {
            self.u_i_A.set(var0);
        }
    }

    pub fn um_e_316(&self) -> i32 {
        return self.u_i_A.get();
    }

    pub fn um_a_128(&self, var0: i32, ints: Arr<i32>, var2: i32) -> Arr<i32> {
        return um_a_129(4, ints.clone(), self.um_a_68(1).cast::<Arr<i32>>());
    }

    pub fn um_a_78(&self, var0: i32, mut var1: i32) {
        let mut var2: i32 = if self.u_z_i.get() { 1 } else { 0 };
        let var3: bool = self.u_z_h.get();
        var1 = var1;
        let var4: i8 = 0;
        let var5: Ref<AnimatedSprite> = self.clone();
        let var6: i32 = self.palettes.at(var4 as i32).len();
        if var2 != 0 {
            {
                let mut var7: i32 = var6 - 1;
                while var7 >= 0 {
                    var2 = ((var5.palettes.at(var4 as i32).at(var7) as u32 >> 24) as i32 * var1 >> 8 & 255) << 24;
                    var5.palettes.at(var4 as i32).put(var7, var2 | var5.palettes.at(var4 as i32).at(var7) & 0xffffff);
                    var7 -= 1;
                }
            }
        } else if var3 {
            var1 = (var1 & 255) << 24;
            {
                let mut var8: i32 = var6 - 1;
                while var8 >= 0 {
                    if var5.palettes.at(var4 as i32).at(var8) & 0xffffff != 0xff00ff
                        && var5.palettes.at(var4 as i32).at(var8) >> 24 != 0
                    {
                        var5.palettes.at(var4 as i32).put(var8, var1 | var5.palettes.at(var4 as i32).at(var8) & 0xffffff);
                    }
                    var8 -= 1;
                }
            }
        } else {
            var1 = (var1 & 255) << 24;
            {
                let mut var9: i32 = var6 - 1;
                while var9 >= 0 {
                    var5.palettes.at(var4 as i32).put(var9, var1 | var5.palettes.at(var4 as i32).at(var9) & 0xffffff);
                    var9 -= 1;
                }
            }
        }
    }

    pub fn um_b_249(&self, var0: i32, var1: i32) {
        self.u_z_h.set(true);
        self.u_z_i.set(true);
        {
            let mut var2: i32 = 0;
            while var2 < self.palettes.at(0).len() {
                if self.palettes.at(0).at(var2) & 0xffffff != 0xff00ff && self.palettes.at(0).at(var2) >> 24 != 0 {
                    self.palettes.at(0).put(var2, self.palettes.at(0).at(var2) & 0xffffff);
                    self.palettes.at(0).put(var2, self.palettes.at(0).at(var2) | (self.palettes.at(1).at(var2) & 0xff0000) << 8);
                }
                var2 += 1;
            }
        }
    }

    pub fn um_a_82(&self, var0: i32, var1: i32, var2: i32) -> bool {
        let mut var3: i32 = if self.u_z_i.get() { 1 } else { 0 };
        let mut var4: i32 = if self.u_z_h.get() { 1 } else { 0 };
        let var5: i8 = 127;
        let var6: i8 = 1;
        let var7: i8 = 0;
        let mut var8: bool = false;
        let ints: Arr<i32> = self.palettes.at(var7 as i32);
        let ints2: Arr<i32> = self.palettes.at(var6 as i32);
        if var3 != 0 {
            var3 = self.u_i_z.get();
            while pre_dec(&mut var3) >= 0 {
                if ints.at(var3) & 0xffffff == 0xff00ff {
                    var8 = true;
                    ints2.put(var3, 0xff00ff);
                } else {
                    if ({
                        var4 = (ints.at(var3) >> 24 & 255) * var5 as i32 >> 8;
                        var4
                    }) != 255
                    {
                        var8 = true;
                    }
                    ints2.put(var3, var4 << 24 | ints.at(var3) & 0xffffff);
                }
            }
        } else if var4 != 0 {
            var4 = (var5 as i32) << 24;
            var3 = self.u_i_z.get();
            while pre_dec(&mut var3) >= 0 {
                if ints.at(var3) & 0xffffff == 0xff00ff {
                    var8 = true;
                    ints2.put(var3, 0xff00ff);
                } else {
                    ints2.put(var3, var4 | ints.at(var3) & 0xffffff);
                }
            }
        } else {
            var4 = (var5 as i32) << 24;
            var3 = self.u_i_z.get();
            while pre_dec(&mut var3) >= 0 {
                ints2.put(var3, var4 | ints.at(var3) & 0xffffff);
            }
        }
        return var8 || self.u_z_h.get();
    }

    pub fn init(&self) {
        self.u_i_i.set(-1);
        self.u_i_j.set(-1);
        self.u_i_k.set(-1);
        self.u_z_e.set(false);
        self.u_z_f.set(false);
        self.u_z_g.set(false);
        self.u_ab_q.set(Arr::<i8>::NULL);
        self.u_i_q.set(-1);
        self.u_ai_f.set(Arr::<i32>::new(4));
    }
}
