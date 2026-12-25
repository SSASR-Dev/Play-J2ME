use super::*;
use crate::rt::{self, *};

pub static k_ob_a: J<Ref<sprite_animator::SpriteAnimator>> = J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static k_ob_b: J<Ref<sprite_animator::SpriteAnimator>> = J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static SHARED_ANIMATOR_B: J<Ref<sprite_animator::SpriteAnimator>> = J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static SHARED_ALPHA_ANIMATOR_B: J<Ref<sprite_animator::SpriteAnimator>> =
    J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static k_ob_e: J<Ref<sprite_animator::SpriteAnimator>> = J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static k_ob_f: J<Ref<sprite_animator::SpriteAnimator>> = J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static EFFECT_POOL: J<Arr<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>> =
    J::new(Arr::<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>::NULL);
pub static EFFECT_POOL_DATA: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static POPUP_ROWS: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static POPUP_Y_LOW: J<i32> = J::new(0);
pub static POPUP_Y_HIGH: J<i32> = J::new(0);
pub static LAST_EVENT_TIME_MS: J<i64> = J::new(0);

pub fn init_statics() {
    POPUP_Y_HIGH.set(POPUP_Y_LOW.assign(device_config::SCREEN_HEIGHT.get() - 20) - 5);
}

pub fn resize_statics() {
    POPUP_Y_HIGH.set(POPUP_Y_LOW.assign(device_config::SCREEN_HEIGHT.get() - 20) - 5);
}

pub fn km_a_87() {
    k_ob_a.set({
        let o_ = sprite_animator::SpriteAnimator::alloc();
        o_.init(false);
        o_
    });
    k_ob_b.set({
        let o_ = sprite_animator::SpriteAnimator::alloc();
        o_.init(false);
        o_
    });
    k_ob_a.get().um_a_85(27, 0, 2000, -1);
    k_ob_b.get().um_a_85(25, 0, 2000, 1);
    SHARED_ANIMATOR_B.set({
        let o_ = sprite_animator::SpriteAnimator::alloc();
        o_.init(false);
        o_
    });
    k_ob_e.set({
        let o_ = sprite_animator::SpriteAnimator::alloc();
        o_.init(false);
        o_
    });
    SHARED_ANIMATOR_B.get().um_a_85(30, 0, 1000, -1);
    k_ob_e.get().um_a_85(30, 3, 1000, 1);
    SHARED_ALPHA_ANIMATOR_B
        .assign({
            let o_ = sprite_animator::SpriteAnimator::alloc();
            o_.init(false);
            o_
        })
        .um_a_85(30, 1, 1000, -1);
    k_ob_f
        .assign({
            let o_ = sprite_animator::SpriteAnimator::alloc();
            o_.init(false);
            o_
        })
        .um_a_85(31, 7, 1000, -1);
    init_effect_pool();
    POPUP_ROWS.set(Arr::fill(5, || Arr::<i32>::new(4)));
}

pub fn reset_event_timer() {
    LAST_EVENT_TIME_MS.set(rt::host_now_0());
}

pub fn maybe_spawn_timed_event() {
    if racing_game::SELECTED_EVENT_CATEGORY.get() != 6 {
        if racing_game::PLAYER_RACER.get().race_position.get() < racing_game::RACERS.len() >> 1
            && !racing_game::IS_RACE_FINISHED.get()
            && racing_game::PLAYER_RACER.get().lap.get() != racing_game::LAP_COUNT.get()
            && racing_game::GAME_STATE.get() == 42
        {
            if rt::host_now_0() - LAST_EVENT_TIME_MS.get() > 15000 {
                let var0: i32 = if game_engine::random_range(0, 10) > 6 { 3 } else { 0 };
                let mut var1: i32 =
                    game_engine::random_range(racing_game::PLAYER_RACER.get().race_position.get() + 1, racing_game::RACERS.len());
                if var0 == 3 {
                    let racer: Ref<race_entity::RaceEntity> = racing_game::um_c_281({
                        var1 = racing_game::PLAYER_RACER.get().race_position.get() + 1;
                        var1
                    });
                    let mut racer2: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
                    ({
                        racer2 = race_entity::spawn_projectile(3, racer.clone(), 0, false);
                        racer2.clone()
                    })
                    .projectile_target_id
                    .set(racing_game::PLAYER_RACER.get().racer_id.get());
                    racer2.last_used_item.set(find_free_popup_row());
                    var1 = racer2.lateral_position.get() - racing_game::PLAYER_RACER.get().lateral_position.get();
                    show_popup(racer2.last_used_item.get(), var1, 1);
                } else {
                    let mut racer3: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
                    if ({
                        racer3 = racing_game::um_c_281(var1);
                        racer3.clone()
                    })
                    .is_null()
                        || !racer3.is_active.get()
                    {
                        return;
                    }
                    race_entity::spawn_projectile(0, racer3.clone(), 0, false);
                }
                LAST_EVENT_TIME_MS.set(rt::host_now_0());
            }
        } else {
            LAST_EVENT_TIME_MS.set(rt::host_now_0());
        }
    }
}

pub fn find_free_popup_row() -> i32 {
    {
        let mut var0: i32 = 0;
        while var0 < POPUP_ROWS.len() {
            if POPUP_ROWS.at(var0).at(0) != 1 {
                return var0;
            }
            var0 += 1;
        }
    }
    return 0;
}

pub fn show_popup(var0: i32, mut var1: i32, var2: i32) {
    var1 = var1 * device_config::SCREEN_WIDTH.get() >> device_config::FIXED_POINT_SHIFT;
    POPUP_ROWS.at(var0).put(0, 1);
    POPUP_ROWS.at(var0).put(1, var2);
    POPUP_ROWS.at(var0).put(2, var1);
    POPUP_ROWS.at(var0).put(3, POPUP_Y_LOW.get());
}

pub fn set_popup_x(var0: i32, mut var1: i32) {
    var1 = var1 * device_config::SCREEN_WIDTH.get() >> device_config::FIXED_POINT_SHIFT;
    POPUP_ROWS.at(var0).put(2, var1);
}

pub fn toggle_popup_height() {
    {
        let mut var0: i32 = 0;
        while var0 < POPUP_ROWS.len() {
            if POPUP_ROWS.at(var0).at(0) == 1 {
                POPUP_ROWS
                    .at(var0)
                    .put(3, if POPUP_ROWS.at(var0).at(3) == POPUP_Y_LOW.get() { POPUP_Y_HIGH.get() } else { POPUP_Y_LOW.get() });
            }
            var0 += 1;
        }
    }
}

pub fn hide_popup(var0: i32) {
    POPUP_ROWS.at(var0).put(0, 0);
}

pub fn draw_popups() {
    {
        let mut var0: i32 = 0;
        while var0 < POPUP_ROWS.len() {
            if POPUP_ROWS.at(var0).at(0) == 1 {
                let var1: i32 = if POPUP_ROWS.at(var0).at(1) == 0 { 19 } else { 20 };
                let sprite: Ref<animated_sprite::AnimatedSprite> = racing_game::MENU_SPRITES.at(26);
                let var3: i32 = POPUP_ROWS.at(var0).at(2) + racing_game::PLAYER_RACER.get().screen_x.get();
                let var4: i32 = POPUP_ROWS.at(var0).at(3);
                let var5: i32 = var3;
                let var6: i32 = var1;
                let graphics: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics.clone(), var6, var5, var4, 0, 0, 0);
            }
            var0 += 1;
        }
    }
}

pub fn um_f_328() {
    racing_game::release_track_hazard();
    ucls_c::um_c_285(25, 0);
    kcls_v::um_c_285(27, 0);
    kcls_v::um_c_285(30, 3);
    kcls_v::um_c_285(30, 0);
    if !EFFECT_POOL.get().is_null() {
        {
            let mut var0: i32 = 0;
            while var0 < EFFECT_POOL.len() {
                EFFECT_POOL.put(var0, Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL);
                var0 += 1;
            }
        }
    }
    EFFECT_POOL.set(Arr::<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>::NULL);
    k_ob_a.set(Ref::<sprite_animator::SpriteAnimator>::NULL);
    k_ob_b.set(Ref::<sprite_animator::SpriteAnimator>::NULL);
    SHARED_ANIMATOR_B.set(Ref::<sprite_animator::SpriteAnimator>::NULL);
    SHARED_ALPHA_ANIMATOR_B.set(Ref::<sprite_animator::SpriteAnimator>::NULL);
    k_ob_e.set(Ref::<sprite_animator::SpriteAnimator>::NULL);
}

pub fn init_effect_pool() {
    if EFFECT_POOL.get().is_null() {
        EFFECT_POOL.set(Arr::<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>::new(40));
        EFFECT_POOL_DATA.set(Arr::<i32>::new(160));
        {
            let mut var0: i32 = 0;
            while var0 < EFFECT_POOL.len() {
                EFFECT_POOL.get().put(var0, {
                    let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                    o_.init(false);
                    o_
                });
                var0 += 1;
            }
        }
    } else {
        {
            let mut var1: i32 = 0;
            while var1 < EFFECT_POOL.len() {
                EFFECT_POOL.at(var1).um_a_63();
                EFFECT_POOL.at(var1).um_c_277();
                var1 += 1;
            }
        }
        {
            let mut var2: i32 = 0;
            while var2 < EFFECT_POOL_DATA.len() {
                EFFECT_POOL_DATA.put(var2, 0);
                var2 += 1;
            }
        }
    }
}

pub fn um_a_89(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32) {
    EFFECT_POOL_DATA.put(var0 << 2, var1);
    EFFECT_POOL_DATA.put((var0 << 2) + 1, var2);
    EFFECT_POOL_DATA.put((var0 << 2) + 2, var3);
    EFFECT_POOL_DATA.put((var0 << 2) + 3, 1);
}

pub fn um_h_346() {
    if !EFFECT_POOL.get().is_null() {
        {
            let mut var0: i32 = 0;
            while var0 < EFFECT_POOL.len() {
                if !EFFECT_POOL.at(var0).is_null() {
                    let mut var1: Ref<alpha_sprite_animator::AlphaSpriteAnimator> =
                        Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL;
                    if ({
                        var1 = EFFECT_POOL.at(var0);
                        var1.clone()
                    })
                    .is_stopped
                    .get()
                    {
                        EFFECT_POOL_DATA.put((var0 << 2) + 3, 0);
                    } else if EFFECT_POOL_DATA.at((var0 << 2) + 3) == 1 {
                        EFFECT_POOL.at(var0).um_b_254(
                            EFFECT_POOL_DATA.at(var0 << 2),
                            EFFECT_POOL_DATA.at((var0 << 2) + 1),
                            EFFECT_POOL_DATA.at((var0 << 2) + 2),
                            0,
                        );
                        EFFECT_POOL_DATA.put((var0 << 2) + 3, 0);
                    }
                }
                var0 += 1;
            }
        }
    }
}

pub fn update_effects(var0: i32) {
    if !EFFECT_POOL.get().is_null() {
        let mut ints: Arr<i32> = Arr::<i32>::NULL;
        {
            let mut var2: i32 = 0;
            while var2 < EFFECT_POOL.len() {
                if !EFFECT_POOL.at(var2).is_null() && EFFECT_POOL.at(var2).is_assigned.get() {
                    let mut var3: Ref<alpha_sprite_animator::AlphaSpriteAnimator> =
                        Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL;
                    if !({
                        var3 = EFFECT_POOL.at(var2);
                        var3.clone()
                    })
                    .is_stopped
                    .get()
                    {
                        EFFECT_POOL.at(var2).um_a_72(var0);
                    } else if ({
                        var3 = EFFECT_POOL.at(var2);
                        var3.clone()
                    })
                    .is_assigned
                    .get()
                    {
                        racing_game::insert_int_descending(
                            {
                                ints = racing_game::grow_int_array(ints.clone(), 1);
                                ints.clone()
                            },
                            EFFECT_POOL.at(var2).maybe_owner_id.get(),
                        );
                        EFFECT_POOL.at(var2).um_c_277();
                    }
                }
                var2 += 1;
            }
        }
        if !ints.is_null() {
            for var4 in 0..ints.len() {
                racing_game::DYNAMIC_ROAD_OBJECTS.set(racing_game::remove_int_range(
                    racing_game::DYNAMIC_ROAD_OBJECTS.get(),
                    ints.at(var4),
                    4,
                ));
                {
                    let mut var5: i32 = 0;
                    while var5 < EFFECT_POOL.len() {
                        if EFFECT_POOL.at(var5).maybe_owner_id.get() > ints.at(var4) {
                            EFFECT_POOL.at(var5).maybe_owner_id.set(EFFECT_POOL.at(var5).maybe_owner_id.get() - 4);
                        }
                        var5 += 1;
                    }
                }
            }
        }
    }
}

pub fn find_free_effect_slot() -> i32 {
    {
        let mut var0: i32 = 0;
        while var0 < EFFECT_POOL.len() {
            let mut var1: Ref<alpha_sprite_animator::AlphaSpriteAnimator> =
                Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL;
            if !({
                var1 = EFFECT_POOL.at(var0);
                var1.clone()
            })
            .is_assigned
            .get()
            {
                return var0;
            }
            var0 += 1;
        }
    }
    return 0;
}

pub fn project_to_screen(mut var0: i32, mut var1: i32, mut var2: i32, var3: i32) -> Arr<i32> {
    let mut var4: i32 = 0;
    if ({
        var4 = game_engine::fixed_to_int(racing_game::SLOT_DIR_Z.at(var0) * var2) + racing_game::SLOT_CAMERA_DEPTH.at(var0) + 1
            >> 1
            << 1;
        var4
    }) <= 0
    {
        return Arr::<i32>::NULL;
    }
    var1 = game_engine::fixed_to_int(racing_game::SLOT_DIR_X.at(var0) * var2) + var1 + racing_game::SLOT_CAMERA_X.at(var0);
    var2 = game_engine::fixed_to_int(racing_game::SLOT_DIR_Y.at(var0) * var2) + racing_game::MAYBE_SLOT_CAMERA_Y.at(var0);
    var1 = racing_game::SCREEN_CENTER_X.get() + var1 * racing_game::MAYBE_CAMERA_PRESET_PARAM.get() / var4;
    var0 = racing_game::MAYBE_CAMERA_PRESET.get() - var2 * racing_game::MAYBE_CAMERA_PRESET_PARAM.get() / var4;
    if var3 > 0 {
        var2 += var3;
        var0 = racing_game::MAYBE_CAMERA_PRESET.get() - var2 * racing_game::MAYBE_CAMERA_PRESET_PARAM.get() / var4;
    }
    'label17: {
        var2 = racing_game::CAMERA_DISTANCE_BEHIND.get();
        if var4 > var2 {
            var4 -= 40;
            if var4 < var2 {
                var2 = game_engine::FIXED_ONE.get();
                break 'label17;
            }
        }
        var2 = 0x1c2000 / var4;
    }
    let mut ints: Arr<i32> = Arr::<i32>::NULL;
    ({
        ints = Arr::<i32>::new(3);
        ints.clone()
    })
    .put(0, var1);
    ints.put(1, var0);
    ints.put(2, var2);
    return ints.clone();
}
