use super::*;
use crate::rt::{self, *};

pub static PREVIOUS_GEAR: J<i32> = J::new(0);
pub static SPEED_DELTA: J<i32> = J::new(0);
pub static STEER_HOLD_TIME: J<i32> = J::new(0);
pub static k_i_X: J<i32> = J::new(0);
pub static k_i_Y: J<i32> = J::new(0);
pub static k_i_Z: J<i32> = J::new(0);
pub static k_i_aa: J<i32> = J::new(0);
pub static u_i_aT: J<i32> = J::new(0);
pub static u_i_aU: J<i32> = J::new(0);
pub static u_i_F: J<i32> = J::new(0);
pub static u_i_G: J<i32> = J::new(0);
pub static u_i_aV: J<i32> = J::new(0);
pub static u_i_aW: J<i32> = J::new(0);
pub static u_i_aX: J<i32> = J::new(0);
pub static u_z_t: J<bool> = J::new(false);
pub static u_i_aY: J<i32> = J::new(0);
pub static k_ok_a: J<Ref<animated_sprite::AnimatedSprite>> = J::new(Ref::<animated_sprite::AnimatedSprite>::NULL);
pub static k_ok_b: J<Ref<animated_sprite::AnimatedSprite>> = J::new(Ref::<animated_sprite::AnimatedSprite>::NULL);
pub static k_ok_c: J<Ref<animated_sprite::AnimatedSprite>> = J::new(Ref::<animated_sprite::AnimatedSprite>::NULL);
pub static u_op_a: J<Ref<alpha_sprite_animator::AlphaSpriteAnimator>> =
    J::new(Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL);
pub static k_oo_g: J<Ref<alpha_sprite_animator::AlphaSpriteAnimator>> =
    J::new(Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL);
pub static k_oo_h: J<Ref<sprite_animator::SpriteAnimator>> = J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static u_ai_d: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_e: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_f: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_g: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_bc: J<i32> = J::new(0);
pub static u_i_bd: J<i32> = J::new(0);
pub static k_aai_a: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static k_i_aN: J<i32> = J::new(0);
pub static k_i_aO: J<i32> = J::new(0);
pub static k_i_aP: J<i32> = J::new(0);
pub static k_i_bv: J<i32> = J::new(0);
pub static k_j_a: J<i64> = J::new(0);
pub static k_i_bw: J<i32> = J::new(0);
pub static k_i_bx: J<i32> = J::new(0);
pub static k_i_by: J<i32> = J::new(0);
pub static k_i_bz: J<i32> = J::new(0);
pub static k_i_bA: J<i32> = J::new(0);
pub static k_z_z: J<bool> = J::new(false);
pub static k_i_bC: J<i32> = J::new(0);
pub const k_i_aR: i32 = 4096;
pub static AI_HIT_SPIN_FRAMES: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static PLAYER_HIT_SPIN_FRAMES: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static LAST_KNOWN_SEGMENT: J<i32> = J::new(0);
pub static LAST_KNOWN_LATERAL: J<i32> = J::new(0);
pub static LAST_KNOWN_PROGRESS: J<i32> = J::new(0);
pub static HOVER_LIFT: J<i32> = J::new(0);
pub static IS_ITEM_BOX_EFFECT_ACTIVE: J<bool> = J::new(false);
pub static IS_RING_EFFECT_ACTIVE: J<bool> = J::new(false);
pub static IS_CRASH_EFFECT_ACTIVE: J<bool> = J::new(false);
pub static SLOWDOWN_DELAY_COUNTER: J<i32> = J::new(0);
pub static u_i_ak: J<i32> = J::new(0);
pub static u_i_al: J<i32> = J::new(0);
pub static u_i_am: J<i32> = J::new(0);
pub static u_i_an: J<i32> = J::new(0);
pub static u_i_ao: J<i32> = J::new(0);
pub static u_i_ap: J<i32> = J::new(0);
pub static u_i_aq: J<i32> = J::new(0);
pub static u_i_ar: J<i32> = J::new(0);
pub static u_i_as: J<i32> = J::new(0);
pub static u_i_bC: J<i32> = J::new(0);
pub static u_i_bD: J<i32> = J::new(0);
pub static u_i_bE: J<i32> = J::new(0);

pub fn init_statics() {
    u_ai_d.set(Arr::<i32>::new(8));
    u_ai_e.set(Arr::<i32>::new(8));
    u_ai_f.set(Arr::<i32>::new(8));
    u_ai_g.set(Arr::<i32>::new(8));
    k_aai_a.set(Arr::of(vec![Arr::of(vec![4, 2]), Arr::of(vec![128, 2]), Arr::of(vec![2, 4]), Arr::of(vec![64, 4])]));
    AI_HIT_SPIN_FRAMES.set(Arr::of(vec![2, 5, 8, 8, 5, 2]));
    PLAYER_HIT_SPIN_FRAMES.set(Arr::of(vec![2, 3, 5, 7, 8, 2, 3, 5, 7, 8]));
    u_i_ak.set(racing_game::kmh_to_fixed_meters_per_second(130));
    u_i_al.set(racing_game::kmh_to_fixed_meters_per_second(150));
    u_i_am.set(racing_game::kmh_to_fixed_meters_per_second(185));
    u_i_an.set(racing_game::kmh_to_fixed_meters_per_second(215));
    u_i_ao.set(racing_game::kmh_to_fixed_meters_per_second(195));
    u_i_ap.set(racing_game::kmh_to_fixed_meters_per_second(215));
}

#[derive(Default)]
pub struct RaceEntity {
    pub racer_id: J<i32>,
    pub entity_kind: J<i32>,
    pub is_active: J<bool>,
    pub maybe_is_on_second_branch: J<bool>,
    pub hitbox_widths: J<Arr<i32>>,
    pub base_deceleration: J<i32>,
    pub base_steering_rate: J<i32>,
    pub mass: J<i32>,
    pub drift_min_speed: J<i32>,
    pub maybe_boost_speed_limit: J<i32>,
    pub gear_top_speeds: J<Arr<i32>>,
    pub gear_accel_resistance: J<Arr<i32>>,
    pub current_gear: J<i32>,
    pub is_drift_sparks_active: J<bool>,
    pub is_slipstreaming: J<bool>,
    pub throttle_mode: J<i32>,
    pub speed: J<i32>,
    pub previous_speed: J<i32>,
    pub target_speed: J<i32>,
    pub last_decel_step: J<i32>,
    pub distance_this_frame: J<i32>,
    pub heading_angle: J<i32>,
    pub body_angle: J<i32>,
    pub steer_input: J<i32>,
    pub drift_direction: J<i32>,
    pub is_drift_entering: J<bool>,
    pub is_drift_end_requested: J<bool>,
    pub is_drift_recovering: J<bool>,
    pub steer_held_time: J<i32>,
    pub steering_smoothed: J<i32>,
    pub segment_index: J<i32>,
    pub previous_segment_index: J<i32>,
    pub lateral_position: J<i32>,
    pub previous_lateral_position: J<i32>,
    pub segment_progress: J<i32>,
    pub previous_segment_progress: J<i32>,
    pub lateral_bump: J<i32>,
    pub height_above_ground: J<i32>,
    pub peak_jump_height: J<i32>,
    pub lap: J<i32>,
    pub previous_lap: J<i32>,
    pub screen_x: J<i32>,
    pub screen_y: J<i32>,
    pub shadow_screen_y: J<i32>,
    pub sprite_scale: J<i32>,
    pub visible_slot: J<i32>,
    pub k_i_N: J<i32>,
    pub k_i_O: J<i32>,
    pub k_i_P: J<i32>,
    pub k_z_h: J<bool>,
    pub k_i_Q: J<i32>,
    pub k_i_R: J<i32>,
    pub k_z_i: J<bool>,
    pub k_z_j: J<bool>,
    pub k_z_k: J<bool>,
    pub k_i_S: J<i32>,
    pub k_i_T: J<i32>,
    pub k_i_U: J<i32>,
    pub k_os_a: J<Ref<RaceEntity>>,
    pub k_i_V: J<i32>,
    pub k_i_W: J<i32>,
    pub u_i_aQ: J<i32>,
    pub u_i_aR: J<i32>,
    pub u_i_aS: J<i32>,
    pub u_z_d: J<bool>,
    pub race_position: J<i32>,
    pub k_i_aq: J<i32>,
    pub k_i_ar: J<i32>,
    pub k_i_as: J<i32>,
    pub k_i_at: J<i32>,
    pub u_op_b: J<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>,
    pub u_op_c: J<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>,
    pub u_op_d: J<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>,
    pub u_ob_a: J<Ref<sprite_animator::SpriteAnimator>>,
    pub u_op_e: J<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>,
    pub u_ob_b: J<Ref<sprite_animator::SpriteAnimator>>,
    pub u_op_f: J<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>,
    pub u_z_e: J<bool>,
    pub u_z_f: J<bool>,
    pub u_i_J: J<i32>,
    pub u_i_K: J<i32>,
    pub u_i_L: J<i32>,
    pub u_i_M: J<i32>,
    pub u_i_N: J<i32>,
    pub u_i_O: J<i32>,
    pub last_used_item: J<i32>,
    pub last_used_item_timer: J<i32>,
    pub ring_count: J<i32>,
    pub is_locked_on_by_homing: J<bool>,
    pub item_uses_left: J<i32>,
    pub item_roulette_timer: J<i32>,
    pub boost_timer: J<i32>,
    pub power_state: J<i32>,
    pub power_state_timer: J<i32>,
    pub item_use_delay: J<i32>,
    pub projectile_direction: J<i32>,
    pub projectile_target_id: J<i32>,
    pub k_i_aL: J<i32>,
    pub k_i_aM: J<i32>,
    pub k_z_q: J<bool>,
    pub k_i_aQ: J<i32>,
    pub character_type: J<i32>,
    pub sprite_id: J<i32>,
    pub maybe_secondary_sprite_id: J<i32>,
    pub palette_index: J<i32>,
    pub all_star_anim_frame_count: J<i32>,
    pub all_star_loop_frames: J<i32>,
    pub driver_name: J<JStr>,
    pub is_issuing_area_attack: J<bool>,
    pub ai_pace_mode: J<i32>,
    pub u_i_bB: J<i32>,
    pub u_z_x: J<bool>,
    pub u_z_y: J<bool>,
    pub u_z_k: J<bool>,
    pub u_i_at: J<i32>,
}

impl RaceEntity {
    pub fn alloc() -> Ref<RaceEntity> {
        Ref::from(RaceEntity::default())
    }
}

pub fn ranges_overlap(mut var0: i32, mut var1: i32, var2: i32, var3: i32) -> bool {
    let mut var4: bool = false;
    let var5: i32 = if ({
        var4 = var1 - var0 >= var3 - var2;
        var4
    }) {
        var0
    } else {
        var2
    };
    let var6: i32 = if var4 { var1 } else { var3 };
    var0 = if !var4 { var0 } else { var2 };
    var1 = if !var4 { var1 } else { var3 };
    return var5 < var1 && var6 > var1 || var6 > var0 && var5 < var0 || var6 > var1 && var5 < var0;
}

pub fn draw_timed_animation_frame(
    sprite: Ref<animated_sprite::AnimatedSprite>,
    var1: i32,
    var2: i32,
    var3: i32,
    mut var4: i32,
    mut var5: i32,
) -> bool {
    let mut var6: bool = false;
    let var7: i32 = sprite.um_a_67(var1);
    if ({
        var4 = var4 * var7 / var5;
        var4
    }) > var7 - 1
    {
        var4 = var7 - 1;
        var6 = true;
    }
    var5 = var4;
    let graphics: Graphics = game_engine::GRAPHICS.get();
    sprite.um_a_164(graphics.clone(), var1, var5, var2, var3, 0, 0, 0);
    return var6;
}

pub fn reset_dust_puffs() {
    for var0 in 0..8 {
        u_ai_d.put(var0, 0);
    }
    u_i_bc.set(0);
    u_i_bd.set(0);
}

pub fn um_a_109(var0: i32, var1: i32, var2: bool, var3: i32) {
    if u_i_aV.get() == -1 || u_i_aY.get() > var3 {
        u_i_aV.set(var0);
        u_i_aW.set(0);
        u_i_aX.set(var1);
        u_z_t.set(false);
        u_i_aY.set(var3);
    }
}

pub fn um_c_277() {
    u_i_aV.set(-1);
    u_i_aW.set(0);
    u_i_aY.set(100);
}

pub fn place_racers_on_start_grid() {
    let racers: Arr<Ref<RaceEntity>> = racing_game::RACERS.get();
    let mut var1: i32 = racing_game::SEGMENT_COUNT.get() - 1;
    let mut var2: i32 = 0;
    let mut var3: i32 = -1024;
    let mut var4: i32 = racing_game::LANE_DIVISIONS.get() as i32 >> 1;
    let mut var5: i32 = racing_game::SEGMENT_ROAD_FLAGS.at(0) as i32 & 1;
    let mut var6: i32 = racing_game::SEGMENT_ROAD_FLAGS.at(0) as i32 >> 1 & 1;
    var4 = game_engine::fixed_to_int(
        (-(var4 - var5) + (var4 - var6) << device_config::FIXED_POINT_SHIFT >> 1) * racing_game::ROAD_HALF_WIDTH.get(),
    );
    var5 = racing_game::ROAD_HALF_WIDTH.get() >> 2;
    if racers.len() == 1 {
        var5 = 0;
    }
    var6 = var4 + var5;
    var4 -= var5;
    'sw1: {
        'case1_5: {
            'case1_4: {
                'case1_3: {
                    'case1_2: {
                        'case1_1: {
                            'case1_0: {
                                match racing_game::um_p_403(0) {
                                    1 | 12 => break 'case1_0,
                                    2 | 4 => break 'case1_1,
                                    3 => break 'case1_2,
                                    7 | 8 | 9 | 11 => break 'case1_4,
                                    10 => break 'case1_5,
                                    _ => break 'case1_3,
                                }
                            }
                            var1 = racing_game::TIME_ATTACK_ZONE_START.get();
                            var3 = 0;
                            break 'sw1;
                        }
                        var3 = 0;
                        break 'sw1;
                    }
                    var1 = racing_game::DRIFT_ZONE_START.get();
                    var3 = 0;
                }
                break 'sw1;
            }
            var1 = racing_game::EVENT_PARAMS.at(racing_game::um_n_393(0)).at(racing_game::um_o_399(0)).at(6);
            var3 = 0;
            break 'sw1;
        }
        var1 = racing_game::EVENT_PARAMS.at(racing_game::um_n_393(0)).at(racing_game::um_o_399(0)).at(6);
        var3 = 0;
        var6 = -500;
        var4 = 500;
    }
    for var7 in 0..racers.len() {
        racers.at(var7).um_a_89(0, var1, 512, if var7 % 2 == 0 { var6 } else { var4 }, var2);
        racers.at(var7).race_position.set(var7);
        var2 += var3;
    }
    racing_game::PLAYER_RACER.get().racer_id.set(racers.len() - 1);
    racing_game::PLAYER_RACER.get().throttle_mode.set(0);
    k_i_aO.set(compute_cosine_factor(racing_game::WEATHER_INTENSITY.get(), 15, 40, racer_tuning::ACCEL_RANDOM_RANGE));
    k_i_aN.set(compute_cosine_factor(racing_game::WEATHER_INTENSITY.get(), 15, 40, racer_tuning::DECEL_RANDOM_RANGE));
    k_i_aP.set(compute_cosine_factor(racing_game::WEATHER_INTENSITY.get(), 15, 40, racer_tuning::TOP_SPEED_RANDOM_RANGE));
    k_i_bx.set(2000);
    k_i_bA.set(0);
    k_z_z.set(false);
    k_i_bC.set(0);
}

pub fn deactivate_all_projectiles() {
    let item_projectiles: Arr<Ref<RaceEntity>> = racing_game::ITEM_PROJECTILES.get();
    for var1 in 0..item_projectiles.len() {
        let mut racer: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
        if ({
            racer = item_projectiles.at(var1);
            racer.clone()
        })
        .is_active
        .get()
        {
            racer.deactivate();
        }
    }
}

pub fn spawn_projectile(mut var0: i32, racer: Ref<RaceEntity>, var2: i32, param3: bool) -> Ref<RaceEntity> {
    let mut var3: i32 = if param3 { 1 } else { 0 };
    let item_projectiles: Arr<Ref<RaceEntity>> = racing_game::ITEM_PROJECTILES.get();
    var3 = 0;
    let mut racer2: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
    loop {
        if var3 >= item_projectiles.len() {
            racer2 = item_projectiles.at(0);
            break;
        }
        if !item_projectiles.at(var3).is_active.get() {
            racer2 = item_projectiles.at(var3);
            break;
        }
        var3 += 1;
    }
    let racer3: Ref<RaceEntity> = racer2.clone();
    racer2.um_a_89(
        racer.lap.get(),
        racer.segment_index.get(),
        racer.segment_progress.get(),
        racer.lateral_position.get(),
        racer.distance_this_frame.get(),
    );
    racer3.hitbox_widths.set(Arr::<i32>::new(12));
    racer3.hitbox_widths.put(0, 100);
    racer3.hitbox_widths.put(1, 97);
    racer3.hitbox_widths.put(2, 93);
    racer3.hitbox_widths.put(3, 87);
    racer3.hitbox_widths.put(4, 82);
    racer3.hitbox_widths.put(5, 120);
    racer3.hitbox_widths.put(6, 82);
    racer3.hitbox_widths.put(7, 87);
    racer3.hitbox_widths.put(8, 93);
    racer3.hitbox_widths.put(9, 97);
    racer3.hitbox_widths.put(10, 100);
    racer3.hitbox_widths.put(11, 240);
    racer3.projectile_direction.set(var2);
    racer3.is_active.set(true);
    racer3.u_i_L.set(var0);
    racer3.last_used_item.set(-1);
    racer3.k_i_aL.set(racer.racer_id.get());
    racer3.item_roulette_timer.set(40960);
    if var0 == 6 {
        racer3.sprite_id.set(38);
        racer3.item_roulette_timer.set(40960);
        racer3.projectile_target_id.set(-1);
        if racer.entity_kind.get() == 0 {
            racer3.um_a_79(racer.heading_angle.get(), racing_game::MAX_HEADING_ANGLE);
        } else {
            racer3.um_a_79(racing_game::SEGMENT_CURVE.at(racer3.segment_index.get()), racing_game::MAX_HEADING_ANGLE);
        }
        racer3.speed.set(0x53555);
        racer3.height_above_ground.set(0);
    } else if var0 == 0 {
        racer3.sprite_id.set(36);
        racer3.item_roulette_timer.set(20480);
        racer3.projectile_target_id.set(-1);
        if racer3.segment_index.get() < racing_game::PLAYER_RACER.get().segment_index.get()
            && racing_game::PLAYER_RACER.get().segment_index.get() - racer3.segment_index.get() < 15
        {
            racer3.last_used_item.set(race_effects::find_free_popup_row());
            var0 = racer3.lateral_position.get() - racing_game::PLAYER_RACER.get().lateral_position.get();
            race_effects::show_popup(racer3.last_used_item.get(), var0, 0);
        }
        if racer.entity_kind.get() == 0 {
            racer3.um_a_79(racer.heading_angle.get(), racing_game::MAX_HEADING_ANGLE);
        } else {
            racer3.um_a_79(racing_game::SEGMENT_CURVE.at(racer3.segment_index.get()), racing_game::MAX_HEADING_ANGLE);
        }
        racer3.speed.set(0x53555);
        racer3.height_above_ground.set(0);
    } else if var0 == 3 {
        let mut racer4: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
        if var2 == 1 {
            racer4 = get_racer_at_position(racer.get_rank_behind());
        }
        if racing_game::SELECTED_EVENT_CATEGORY.get() == 6 {
            racer4 = if racing_game::RACERS.at(0).entity_kind.get() == 0 {
                racing_game::RACERS.at(1)
            } else {
                racing_game::RACERS.at(0)
            };
        }
        if !racer4.is_null() {
            if racer4.same(&racing_game::PLAYER_RACER.get()) {
                let var8: i32 = racer3.segment_index.get() - 10;
                racer3.segment_index.set(if var8 < 0 { 0 } else { var8 });
            }
            racer4.u_ob_b.get().um_a_85(31, 3, 1000, -1);
            racer4.is_locked_on_by_homing.set(true);
        }
        racer3.projectile_target_id.set(if racer4.is_null() { -1 } else { racer4.racer_id.get() });
        racer3.sprite_id.set(37);
        racer3.height_above_ground.set(150);
    }
    return racer3.clone();
}

pub fn get_racer_at_position(var0: i32) -> Ref<RaceEntity> {
    if var0 >= 0 && var0 <= racing_game::RACERS.len() - 1 {
        {
            let mut var1: i32 = 0;
            while var1 < racing_game::RACERS.len() {
                if racing_game::RACERS.at(var1).race_position.get() == var0 {
                    return racing_game::RACERS.at(var1);
                }
                var1 += 1;
            }
        }
        return Ref::<RaceEntity>::NULL;
    } else {
        return Ref::<RaceEntity>::NULL;
    }
    unreachable!()
}

pub fn lerp_by_range(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32) -> i32 {
    if var0 <= var1 {
        return var3;
    } else {
        return if var0 >= var2 { var4 } else { var3 + (var0 - var1) * (var4 - var3) / (var2 - var1) };
    }
    unreachable!()
}

pub fn track_units_to_meters(var0: i32) -> i32 {
    return var0 * 10 >> 10;
}

pub fn distance_in_track_units(var0: i32, var1: i32) -> i32 {
    return game_engine::fixed_to_int(game_engine::fixed_multiply(var0, var1) / 10 << 10);
}

pub fn compute_cosine_factor(mut var0: i32, mut var1: i32, var2: i32, var3: i32) -> i32 {
    if var0 < 15 {
        var0 = 15;
    } else if var0 > 40 {
        var0 = 40;
    }
    var0 = -game_engine::cos((var0 - 15) * game_engine::ANGLE_180 / 25);
    var1 = game_engine::cos(0);
    if ({
        var0 = ((({
            var0 = var0 + var1;
            var0
        }) >> 1)
            * var3
            + var1 * (game_engine::FIXED_ONE.get() - var3))
            / var1;
        var0
    }) > game_engine::FIXED_ONE.get()
    {
        var0 = game_engine::FIXED_ONE.get();
    } else if var0 < game_engine::FIXED_ONE.get() - var3 {
        var0 = game_engine::FIXED_ONE.get() - var3;
    }
    return var0;
}

pub fn get_segment_distance(mut var0: i32, var1: i32, var2: i32, var3: i32) -> i32 {
    if i32::wrapping_abs({
        var0 = var0 - var2;
        var0
    }) > racing_game::SEGMENT_COUNT.get() >> 1
    {
        if var0 > 0 {
            var0 -= racing_game::SEGMENT_COUNT.get();
        } else {
            var0 += racing_game::SEGMENT_COUNT.get();
        }
    }
    return (var0 << 10) + var1 - var3;
}

pub fn get_road_center_lateral() -> i32 {
    let var0: i32 = racing_game::LANE_DIVISIONS.get() as i32 >> 1;
    let var1: i32 = racing_game::SEGMENT_ROAD_FLAGS.at(0) as i32 & 1;
    let var2: i32 = racing_game::SEGMENT_ROAD_FLAGS.at(0) as i32 >> 1 & 1;
    return game_engine::fixed_to_int(
        (-(var0 - var1) + (var0 - var2) << device_config::FIXED_POINT_SHIFT >> 1) * racing_game::ROAD_HALF_WIDTH.get(),
    );
}

impl Ref<RaceEntity> {
    pub fn is_lateral_overlap(&self, racer: Ref<RaceEntity>, var1: i32, var2: i32) -> bool {
        return self.is_lateral_overlap_wide(racer.clone(), var1, var2, false);
    }

    pub fn is_lateral_overlap_wide(&self, racer: Ref<RaceEntity>, var1: i32, var2: i32, param3: bool) -> bool {
        let mut var3: i32 = if param3 { 1 } else { 0 };
        let racer2: Ref<RaceEntity> = racer.clone();
        if racer.k_z_q.get() {
            return false;
        }
        let mut var5: i32 = self.hitbox_widths.at(5);
        let mut var6: i32 = self.hitbox_widths.at(5);
        if var3 != 0 {
            var5 <<= 1;
            var6 <<= 1;
        }
        var3 = self.lateral_position.get();
        let lateral_position2: i32 = racer2.lateral_position.get();
        if var3 == lateral_position2 {
            return true;
        } else {
            return if var3 <= lateral_position2
                || self.previous_lateral_position.get() >= racer2.previous_lateral_position.get()
                    && var3 - var5 >= lateral_position2 + var2
            {
                var3 < lateral_position2
                    && (self.previous_lateral_position.get() > racer2.previous_lateral_position.get()
                        || var3 + var6 > lateral_position2 - var1)
            } else {
                true
            };
        }
        unreachable!()
    }

    pub fn test_racer_collision(&self, mut racer: Ref<RaceEntity>, param1: bool) -> bool {
        let mut var1: i32 = if param1 { 1 } else { 0 };
        if !self.same(&racer) && self.is_active.get() && (!self.k_z_j.get() || self.entity_kind.get() == 0) {
            let mut var2: i32 = if racer.entity_kind.get() == 0 && racing_game::START_BOOST_CHARGE.get() > 0 { 1 } else { 0 };
            racer = racer.clone();
            let mut track_branch: i32 = self.get_track_branch();
            let mut track_branch2: i32 = racer.get_track_branch();
            if track_branch != 0 && track_branch != track_branch2 {
                return false;
            }
            if i32::wrapping_abs({
                track_branch = self.height_above_ground.get() - racer.height_above_ground.get();
                track_branch
            }) > 100
            {
                return false;
            }
            track_branch = self.hitbox_widths.at(5);
            track_branch2 = self.hitbox_widths.at(5);
            let var5: i32 = self.hitbox_widths.at(11);
            let mut var6: i32 = racer.hitbox_widths.at(5);
            let mut var7: i32 = racer.hitbox_widths.at(5);
            let var8: i32 = racer.hitbox_widths.at(11);
            let lateral_position2: i32 = self.lateral_position.get();
            let lateral_position3: i32 = racer.lateral_position.get();
            let segment_distance: i32 = get_segment_distance(
                self.segment_index.get(),
                self.segment_progress.get(),
                racer.segment_index.get(),
                racer.segment_progress.get(),
            );
            let segment_distance2: i32 = get_segment_distance(
                self.previous_segment_index.get(),
                self.previous_segment_progress.get(),
                racer.previous_segment_index.get(),
                racer.previous_segment_progress.get(),
            );
            let mut var13: i32 = 0;
            if i32::wrapping_abs({
                var13 = segment_distance - segment_distance2;
                var13
            }) >> 10
                > racing_game::SEGMENT_COUNT.get() >> 1
            {
                return false;
            }
            if var1 != 0 {
                if segment_distance > 0 || segment_distance < -5120 {
                    return false;
                }
                if segment_distance >= 0 && segment_distance > 5120 {}
            }
            if var1 != 0 {
                if segment_distance <= 0 {
                    if self.is_lateral_overlap_wide(racer.clone(), var6, var7, var1 != 0) {
                        return true;
                    }
                    return false;
                }
                if segment_distance > 0 {}
            }
            var13 = i32::wrapping_abs({
                var13 = racer.speed.get() - self.speed.get();
                var13
            });
            let mut body_angle2: i32 = racer.body_angle.get();
            let mut var15: i32 = 0;
            let mut var16: i32 = 0;
            let mut var17: i32 = 0;
            let mut var18: i32 = 0;
            let mut var19: i32 = 0;
            let mut var20: i32 = 0;
            let mut var21: i32 = 0;
            let mut var22: i32 = 0;
            let mut var23: i32 = 0;
            let mut var24: i32 = 0;
            let mut var25: i32 = 0;
            let mut var26: i32 = 0;
            if racer.entity_kind.get() == 0 {
                let var27: i32 = game_engine::cos(body_angle2);
                let var28: i32 = game_engine::cos(body_angle2 - game_engine::ANGLE_90);
                let var29: i32 = var8 * var27;
                var26 = (var8 >> 1) * var28;
                body_angle2 = game_engine::fixed_to_int(var29 + var6 * var28);
                var15 = game_engine::fixed_to_int(var29 - var7 * var28);
                var16 = game_engine::fixed_to_int(var26 - var6 * var27);
                var17 = game_engine::fixed_to_int(var26 + var7 * var27);
                var18 = game_engine::fixed_to_int(var6 * var28);
                var19 = game_engine::fixed_to_int(-var7 * var28);
                var20 = game_engine::fixed_to_int(-var26 - var6 * var27);
                var21 = game_engine::fixed_to_int(-var26 + var7 * var27);
                let var30: i32 = body_angle2 - var19;
                let var31: i32 = var15 - var18;
                var6 = -(if var16 < var20 { var16 } else { var20 });
                var7 = if var17 > var21 { var17 } else { var21 };
                var26 = if var30 > var31 { var30 } else { var31 };
                var22 = -track_branch;
                var23 = var5;
                var24 = track_branch + track_branch2;
                var25 = var5;
            } else {
                body_angle2 = 0;
                var15 = 0;
                var16 = -game_engine::fixed_to_int(var6);
                var17 = game_engine::fixed_to_int(var7);
                var18 = 0;
                var19 = 0;
                var20 = -game_engine::fixed_to_int(var6);
                var21 = game_engine::fixed_to_int(var7);
                var6 = -(if var16 < var20 { var16 } else { var20 });
                var7 = if var17 > var21 { var17 } else { var21 };
                var26 = 0;
                var22 = -track_branch;
                var23 = var5;
                var24 = track_branch + track_branch2;
                var25 = var5;
            }
            if segment_distance2 >= 0 && segment_distance2 - var26 < 0 && segment_distance - var26 < 0 {
                if self.is_lateral_overlap(racer.clone(), var6, var7) {
                    if var1 == 0 {
                        if self.previous_lateral_position.get() < racer.previous_lateral_position.get() {
                            let var32: i32 = lateral_position3 - lateral_position2 + var16;
                            let var33: i32 = -segment_distance + body_angle2;
                            let var34: i32 = lateral_position3 - lateral_position2 + var20;
                            var26 = -segment_distance + var18;
                            let var35: i32 = lateral_position3 - lateral_position2 + var17;
                            let var36: i32 = -segment_distance + var15;
                            if game_engine::intersect_line_with_rect(var32, var33, var34, var26, var22, var23, var24, var25) == 0
                                && game_engine::intersect_line_with_rect(var32, var33, var35, var36, var22, var23, var24, var25)
                                    == 0
                            {
                                return false;
                            }
                            var1 = (lateral_position3 + lateral_position2) / 2;
                            self.lateral_position.set(var1 - track_branch2);
                            racer.lateral_position.set(var1 + var6);
                            if racer.entity_kind.get() == 0 && self.entity_kind.get() == 1 {
                                if var2 == 0 {
                                    racer.apply_hit(k_aai_a.at(2).at(0), var13, self.clone());
                                }
                                self.apply_hit(k_aai_a.at(2).at(1), var13, racer.clone());
                            } else {
                                racer.apply_hit(k_aai_a.at(2).at(1), var13, self.clone());
                                self.apply_hit(k_aai_a.at(2).at(1), var13, racer.clone());
                            }
                        } else {
                            let var37: i32 = lateral_position3 - lateral_position2 + var17;
                            let var38: i32 = -segment_distance + var15;
                            let var39: i32 = lateral_position3 - lateral_position2 + var21;
                            var26 = -segment_distance + var19;
                            let var40: i32 = lateral_position3 - lateral_position2 + var16;
                            let var41: i32 = -segment_distance + body_angle2;
                            if game_engine::intersect_line_with_rect(var37, var38, var39, var26, var22, var23, var24, var25) == 0
                                && game_engine::intersect_line_with_rect(var37, var38, var40, var41, var22, var23, var24, var25)
                                    == 0
                            {
                                return false;
                            }
                            var1 = (lateral_position3 + self.lateral_position.get()) / 2;
                            self.lateral_position.set(var1 + track_branch);
                            racer.lateral_position.set(var1 - var7);
                            if racer.entity_kind.get() == 0 && self.entity_kind.get() == 1 {
                                if var2 == 0 {
                                    racer.apply_hit(k_aai_a.at(0).at(0), var13, self.clone());
                                }
                                self.apply_hit(k_aai_a.at(0).at(1), var13, racer.clone());
                            } else {
                                racer.apply_hit(k_aai_a.at(0).at(1), var13, self.clone());
                                self.apply_hit(k_aai_a.at(0).at(1), var13, racer.clone());
                            }
                        }
                    }
                    return true;
                }
            } else if segment_distance2 >= 0 && segment_distance - var26 < 0 && self.is_lateral_overlap(racer.clone(), var6, var7)
            {
                if var1 == 0 {
                    let var42: i32 = lateral_position3 - lateral_position2 + var17;
                    let var43: i32 = -segment_distance + var15;
                    let var44: i32 = lateral_position3 - lateral_position2 + var21;
                    var26 = -segment_distance + var19;
                    let var45: i32 = lateral_position3 - lateral_position2 + var16;
                    let var46: i32 = -segment_distance + body_angle2;
                    var1 = lateral_position3 - lateral_position2 + var20;
                    var2 = -segment_distance + var18;
                    if game_engine::intersect_line_with_rect(var42, var43, var44, var26, var22, var23, var24, var25) == 0
                        && game_engine::intersect_line_with_rect(var42, var43, var45, var46, var22, var23, var24, var25) == 0
                        && game_engine::intersect_line_with_rect(var45, var46, var1, var2, var22, var23, var24, var25) == 0
                    {
                        return false;
                    }
                    racer.apply_hit(1, var13, self.clone());
                    self.apply_hit(8, var13, racer.clone());
                }
                return true;
            }
            if segment_distance2 <= 0 && segment_distance2 > -var5 && segment_distance > -var5 {
                if self.is_lateral_overlap(racer.clone(), var6, var7) {
                    if var1 == 0 {
                        if self.previous_lateral_position.get() < racer.previous_lateral_position.get() {
                            let var47: i32 = lateral_position3 - lateral_position2 + var20;
                            let var48: i32 = -segment_distance + var18;
                            let var49: i32 = lateral_position3 - lateral_position2 + var16;
                            var26 = -segment_distance + body_angle2;
                            let var50: i32 = lateral_position3 - lateral_position2 + var21;
                            let var51: i32 = -segment_distance + var19;
                            if game_engine::intersect_line_with_rect(var47, var48, var49, var26, var22, var23, var24, var25) == 0
                                && game_engine::intersect_line_with_rect(var47, var48, var50, var51, var22, var23, var24, var25)
                                    == 0
                            {
                                return false;
                            }
                            var1 = (lateral_position3 + self.lateral_position.get()) / 2;
                            self.lateral_position.set(var1 - track_branch2);
                            racer.lateral_position.set(var1 + var6);
                            if racer.entity_kind.get() == 0 && self.entity_kind.get() == 1 {
                                if var2 == 0 {
                                    racer.apply_hit(k_aai_a.at(2).at(0), var13, self.clone());
                                }
                                self.apply_hit(k_aai_a.at(2).at(1), var13, racer.clone());
                            } else {
                                racer.apply_hit(k_aai_a.at(2).at(1), var13, self.clone());
                                self.apply_hit(k_aai_a.at(2).at(1), var13, racer.clone());
                            }
                        } else {
                            let var52: i32 = lateral_position3 - lateral_position2 + var21;
                            let var53: i32 = -segment_distance + var19;
                            let var54: i32 = lateral_position3 - lateral_position2 + var17;
                            var26 = -segment_distance + var15;
                            let var55: i32 = lateral_position3 - lateral_position2 + var20;
                            let var56: i32 = -segment_distance + var18;
                            if game_engine::intersect_line_with_rect(var52, var53, var54, var26, var22, var23, var24, var25) == 0
                                && game_engine::intersect_line_with_rect(var52, var53, var55, var56, var22, var23, var24, var25)
                                    == 0
                            {
                                return false;
                            }
                            var1 = (lateral_position3 + self.lateral_position.get()) / 2;
                            self.lateral_position.set(var1 + track_branch);
                            racer.lateral_position.set(var1 - var7);
                            if racer.entity_kind.get() == 0 && self.entity_kind.get() == 1 {
                                if var2 == 0 {
                                    racer.apply_hit(k_aai_a.at(0).at(0), var13, self.clone());
                                }
                                self.apply_hit(k_aai_a.at(0).at(1), var13, racer.clone());
                            } else {
                                racer.apply_hit(k_aai_a.at(0).at(0), var13, self.clone());
                                self.apply_hit(k_aai_a.at(0).at(1), var13, racer.clone());
                            }
                        }
                    }
                    return true;
                }
            } else if segment_distance2 <= 0 && segment_distance > -var5 && self.is_lateral_overlap(racer.clone(), var6, var7) {
                if var1 == 0 {
                    let var57: i32 = lateral_position3 - lateral_position2 + var21;
                    let var58: i32 = -segment_distance + var19;
                    let var59: i32 = lateral_position3 - lateral_position2 + var17;
                    var26 = -segment_distance + var15;
                    let var60: i32 = lateral_position3 - lateral_position2 + var20;
                    let var61: i32 = -segment_distance + var18;
                    var1 = lateral_position3 - lateral_position2 + var16;
                    var2 = -segment_distance + body_angle2;
                    if game_engine::intersect_line_with_rect(var57, var58, var59, var26, var22, var23, var24, var25) == 0
                        && game_engine::intersect_line_with_rect(var57, var58, var60, var61, var22, var23, var24, var25) == 0
                        && game_engine::intersect_line_with_rect(var60, var61, var1, var2, var22, var23, var24, var25) == 0
                    {
                        return false;
                    }
                    racer.apply_hit(8, var13, self.clone());
                    self.apply_hit(1, var13, racer.clone());
                }
                return true;
            }
            return false;
        } else {
            return false;
        }
        unreachable!()
    }

    pub fn um_a_188(&self, param0: bool) {
        let mut var0: i32 = if param0 { 1 } else { 0 };
        if !racing_game::IS_RACE_FINISHED.get() && !self.k_z_q.get() {
            if racing_game::SELECTED_EVENT_CATEGORY.get() != 6 || self.entity_kind.get() == 0 {
                var0 = 5 + k_i_Y.get();
                let mut var1: i32 = 5 - k_i_Y.get();
                let mut length: i32 = self.hitbox_widths.len();
                if var0 < 0 {
                    var0 = self.hitbox_widths.at(length - 1);
                } else if var0 > length - 1 {
                    var0 = self.hitbox_widths.at(length - 1);
                } else {
                    var0 = self.hitbox_widths.at(5 + k_i_Y.get());
                }
                if var1 < 0 {
                    var1 = self.hitbox_widths.at(length - 1);
                } else if var1 > length - 1 {
                    var1 = self.hitbox_widths.at(length - 1);
                } else {
                    var1 = self.hitbox_widths.at(5 - k_i_Y.get());
                }
                length = self.lateral_position.get() - var0;
                let var3: i32 = self.lateral_position.get() + var1;
                let mut var4: i32 = racing_game::SEGMENT_ROAD_FLAGS.at(self.segment_index.get()) as i32 & 1;
                let mut var5: i32 = racing_game::SEGMENT_ROAD_FLAGS.at(self.segment_index.get()) as i32 >> 1 & 1;
                var4 = -racing_game::ROAD_HALF_WIDTH.get() + var4 * racing_game::LANE_WIDTH.get()
                    - racing_game::SHOULDER_WIDTH.get();
                var5 =
                    racing_game::ROAD_HALF_WIDTH.get() - var5 * racing_game::LANE_WIDTH.get() + racing_game::SHOULDER_WIDTH.get();
                if self.lateral_position.get() < var4 + var0 {
                    self.lateral_position.set(var4 + var0);
                    if self.entity_kind.get() == 0 && self.drift_direction.get() != 0 {
                        self.is_drift_end_requested.set(true);
                    }
                }
                if self.lateral_position.get() > var5 - var1 {
                    self.lateral_position.set(var5 - var1);
                    if self.entity_kind.get() == 0 && self.drift_direction.get() != 0 {
                        self.is_drift_end_requested.set(true);
                    }
                }
                let var6: bool = self.u_i_at.get() != 0;
                {
                    let mut var7: i32 = 0;
                    while var7 < racing_game::OBJECT_SLOTS_PER_SEGMENT.get() {
                        'next2: {
                            let mut var8: i32 = 0;
                            let mut var9: i32 = ({
                                var8 = racing_game::k_as_n
                                    .at(self.segment_index.get() * racing_game::OBJECT_SLOTS_PER_SEGMENT.get() + var7)
                                    as i32;
                                var8
                            }) & 15;
                            let mut var10: i32 = 0;
                            if ({
                                var10 = var8 & 61440;
                                var10
                            }) == 16384
                            {
                                self.hit_boost_pad(length, var3, var9);
                            } else if var10 == 40960 {
                                self.hit_hazard(length, var3, var9);
                            } else if var10 == 20480 {
                                self.trigger_marker_jump(length, var3, var9);
                            } else if var10 == 28672 {
                                self.hit_jump_ramp(length, var3, var9);
                            } else if var10 == 4096 {
                                if racing_game::get_scenery_collision_range(var8, self.segment_index.get()) {
                                    var5 = racing_game::u_i_ae.get();
                                    let mut var11: i32 = racing_game::u_i_af.get();
                                    var9 = var5;
                                    let var12: i32 = var11;
                                    var5 = i32::min(var9, var12);
                                    var9 = ({
                                        var11 = i32::max(var9, var12);
                                        var11
                                    }) - length;
                                    var10 = var3 - var5;
                                    if var8 & 255 > 2 {
                                        if var11 < 0 && var9 > 0 {
                                            self.lateral_position.set(var11 + var0);
                                            self.previous_lateral_position.set(self.lateral_position.get());
                                            'label296: {
                                                if self.entity_kind.get() == 0 {
                                                    if self.speed.get() > racer_tuning::HARD_CRASH_MIN_SPEED.get() {
                                                        var8 = self.heading_angle.get();
                                                        if i32::wrapping_abs(self.heading_angle.get())
                                                            > racer_tuning::HARD_CRASH_MIN_ANGLE
                                                        {
                                                            self.apply_hit(16, self.speed.get(), Ref::<RaceEntity>::NULL);
                                                            break 'label296;
                                                        }
                                                    }
                                                    self.apply_hit(64, self.speed.get(), Ref::<RaceEntity>::NULL);
                                                }
                                            }
                                            if self.entity_kind.get() == 2 && self.u_i_L.get() == 0 {
                                                self.um_a_79(-self.heading_angle.get(), racing_game::MAX_HEADING_ANGLE);
                                            }
                                        } else if var5 > 0 && var10 > 0 {
                                            self.lateral_position.set(var5 - var1);
                                            self.previous_lateral_position.set(self.lateral_position.get());
                                            'label303: {
                                                if self.entity_kind.get() == 0 {
                                                    if self.speed.get() > racer_tuning::HARD_CRASH_MIN_SPEED.get() {
                                                        var8 = self.heading_angle.get();
                                                        if i32::wrapping_abs(self.heading_angle.get())
                                                            > racer_tuning::HARD_CRASH_MIN_ANGLE
                                                        {
                                                            self.apply_hit(16, self.speed.get(), Ref::<RaceEntity>::NULL);
                                                            break 'label303;
                                                        }
                                                    }
                                                    self.apply_hit(128, self.speed.get(), Ref::<RaceEntity>::NULL);
                                                }
                                            }
                                            if self.entity_kind.get() == 2 && self.u_i_L.get() == 0 {
                                                self.um_a_79(-self.heading_angle.get(), racing_game::MAX_HEADING_ANGLE);
                                            }
                                        }
                                    }
                                } else if var8 & 255 == racing_game::u_i_U.get() {
                                    let var13: bool = racing_game::k_ai_aP.at(self.segment_index.get()) != 1
                                        && racing_game::SELECTED_EVENT_CATEGORY.get() == 0;
                                    let var14: i32 = ({
                                        var5 =
                                            (if var8 & 2048 != 0 { racing_game::u_i_T.get() } else { racing_game::u_i_S.get() })
                                                - 128;
                                        var5
                                    }) + 256;
                                    let var15: bool = racing_game::u_i_V.get() == 3;
                                    if var13 && (!var6 || var15) && ranges_overlap(length, var3, var5, var14) {
                                        if self.power_state.get() != 1
                                            && self.power_state.get() != 4
                                            && self.power_state.get() != 32
                                        {
                                            if self.entity_kind.get() == 0 && racing_game::u_i_V.get() == 3 {
                                                IS_CRASH_EFFECT_ACTIVE.set(true);
                                                racing_game::um_a_109(0, 11, false, 0);
                                                racing_game::u_aop_a.at(0).um_b_241();
                                                racing_game::u_aop_a.at(1).um_b_241();
                                                racing_game::u_aop_a.at(2).um_b_241();
                                                racing_game::u_aop_a.at(3).um_b_241();
                                                racing_game::u_aop_a.at(4).um_b_241();
                                                if self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(80) {
                                                    self.speed.set(self.target_speed.assign(i32::max(
                                                        racing_game::kmh_to_fixed_meters_per_second(40),
                                                        self.speed.get() >> 1,
                                                    )));
                                                }
                                            } else if racing_game::u_i_V.get() != 13
                                                || racing_game::MOVING_HAZARD_ANIMATOR.get().elapsed_time.get() >= 2600
                                            {
                                                self.apply_hit(16384, self.speed.get(), Ref::<RaceEntity>::NULL);
                                            }
                                            if racing_game::u_i_V.get() != 13 {
                                                racing_game::k_ai_aP.put(self.segment_index.get(), 1);
                                            }
                                        } else if self.entity_kind.get() == 0 && racing_game::u_i_V.get() == 3 {
                                            IS_CRASH_EFFECT_ACTIVE.set(true);
                                            racing_game::um_a_109(0, 11, false, 0);
                                            racing_game::u_aop_a.at(0).um_b_241();
                                            racing_game::u_aop_a.at(1).um_b_241();
                                            racing_game::u_aop_a.at(2).um_b_241();
                                            racing_game::u_aop_a.at(3).um_b_241();
                                            racing_game::u_aop_a.at(4).um_b_241();
                                            racing_game::k_ai_aP.put(self.segment_index.get(), 1);
                                        }
                                    }
                                }
                            } else if var8 & 61440 == 8192
                                && racing_game::is_event_object_for_current_variant(var8)
                                && racing_game::um_s_413(var8) == racing_game::PLAYER_RACER.get().lap.get()
                            {
                                let mut var16: i32 = var8 & 255;
                                if racing_game::get_scenery_collision_range(
                                    {
                                        var9 = racing_game::EVENT_EXTRA_INTS
                                            .at(racing_game::um_n_393(0))
                                            .at(racing_game::um_o_399(0))
                                            .at(var16);
                                        var9
                                    },
                                    self.segment_index.get(),
                                ) {
                                    var5 = racing_game::u_i_ae.get();
                                    let var17: i32 = racing_game::u_i_af.get();
                                    var9 = racing_game::u_i_af.get() - length;
                                    var10 = var3 - var5;
                                    if var17 < 0 && var9 > 0 {
                                        self.lateral_position.set(var17 + var0);
                                        self.previous_lateral_position.set(self.lateral_position.get());
                                        if self.entity_kind.get() == 0 {
                                            if self.speed.get() > racer_tuning::HARD_CRASH_MIN_SPEED.get() {
                                                var8 = self.heading_angle.get();
                                                if i32::wrapping_abs(self.heading_angle.get())
                                                    > racer_tuning::HARD_CRASH_MIN_ANGLE
                                                {
                                                    self.apply_hit(16, self.speed.get(), Ref::<RaceEntity>::NULL);
                                                    break 'next2;
                                                }
                                            }
                                            self.apply_hit(64, self.speed.get(), Ref::<RaceEntity>::NULL);
                                        }
                                    } else if var5 > 0 && var10 > 0 {
                                        self.lateral_position.set(var5 - var1);
                                        self.previous_lateral_position.set(self.lateral_position.get());
                                        if self.entity_kind.get() == 0 {
                                            if self.speed.get() > racer_tuning::HARD_CRASH_MIN_SPEED.get() {
                                                var8 = self.heading_angle.get();
                                                if i32::wrapping_abs(self.heading_angle.get())
                                                    > racer_tuning::HARD_CRASH_MIN_ANGLE
                                                {
                                                    self.apply_hit(16, self.speed.get(), Ref::<RaceEntity>::NULL);
                                                    break 'next2;
                                                }
                                            }
                                            self.apply_hit(128, self.speed.get(), Ref::<RaceEntity>::NULL);
                                        }
                                    }
                                } else if var9 & -16777216 == -16777216 {
                                    var8 = var9 & 255;
                                    var5 = (var9 & 0xf0000) >> 16;
                                    let mut var18: i32 = (var9 & 0xf00000) >> 20;
                                    'sw3: {
                                        'case3_6: {
                                            'case3_5: {
                                                'case3_4: {
                                                    'case3_3: {
                                                        'case3_2: {
                                                            'case3_1: {
                                                                'case3_0: {
                                                                    match var8 {
                                                                        1 => break 'case3_0,
                                                                        2 | 10 => break 'case3_1,
                                                                        3 => break 'case3_2,
                                                                        7 => break 'case3_4,
                                                                        8 => break 'case3_5,
                                                                        11 => break 'case3_6,
                                                                        _ => break 'case3_3,
                                                                    }
                                                                }
                                                                var10 = var18;
                                                                var9 = var5;
                                                                var18 = var3;
                                                                var5 = length;
                                                                let var19: Ref<RaceEntity> = self.clone();
                                                                if self.entity_kind.get() != 2
                                                                    && (racing_game::SELECTED_EVENT_CATEGORY.get() != 6
                                                                        || racing_game::TUTORIAL_STEP.get() == 4)
                                                                {
                                                                    var16 = -1536 + (var9 << 9);
                                                                    let var20: bool =
                                                                        racing_game::k_ab_m.at(var19.segment_index.get()) as i32
                                                                            & 1 << var9
                                                                            == 0;
                                                                    var19.u_i_bB.set(-1);
                                                                    racing_game::u_ai_d.put(var9, -9999);
                                                                    if var20
                                                                        && ranges_overlap(var5, var18, var16 - 128, var16 + 128)
                                                                    {
                                                                        if var19.entity_kind.get() == 0
                                                                            && (var19.u_i_L.get() != -1
                                                                                || var19.u_i_N.get() != -1)
                                                                        {
                                                                            IS_ITEM_BOX_EFFECT_ACTIVE.set(true);
                                                                            racing_game::um_a_109(0, 15, false, 7);
                                                                        }
                                                                        if var19.u_i_L.get() == -1 && var19.u_i_N.get() == -1 {
                                                                            var19.item_roulette_timer.set(8192);
                                                                            if var10 >= 0 && var10 < 9 {
                                                                                var19.u_i_M.set(var10);
                                                                            } else {
                                                                                var19.u_i_M.set(-1);
                                                                            }
                                                                        }
                                                                        if racing_game::SELECTED_EVENT_CATEGORY.get() == 6
                                                                            && racing_game::TUTORIAL_STEP.get() == 4
                                                                        {
                                                                            var19.item_roulette_timer.set(8192);
                                                                            var19.u_i_M.set(3);
                                                                            let mut racer: Ref<RaceEntity> =
                                                                                Ref::<RaceEntity>::NULL;
                                                                            ({
                                                                                racer = if racing_game::RACERS
                                                                                    .at(0)
                                                                                    .entity_kind
                                                                                    .get()
                                                                                    == 0
                                                                                {
                                                                                    racing_game::RACERS.at(1)
                                                                                } else {
                                                                                    racing_game::RACERS.at(0)
                                                                                };
                                                                                racer.clone()
                                                                            })
                                                                            .is_active
                                                                            .set(true);
                                                                            racer.segment_index.set(
                                                                                (racing_game::PLAYER_RACER
                                                                                    .get()
                                                                                    .segment_index
                                                                                    .get()
                                                                                    + 5)
                                                                                    % racing_game::SEGMENT_COUNT.get(),
                                                                            );
                                                                            racing_game::RACERS.put(0, racer.clone());
                                                                            racing_game::RACERS
                                                                                .put(1, racing_game::PLAYER_RACER.get());
                                                                        }
                                                                        racing_game::k_ab_m.put(
                                                                            var19.segment_index.get(),
                                                                            (racing_game::k_ab_m.at(var19.segment_index.get())
                                                                                as i32
                                                                                | 1 << var9 & 255)
                                                                                as i8,
                                                                        );
                                                                    }
                                                                }
                                                                break 'sw3;
                                                            }
                                                            if if var8 == 10 {
                                                                racing_game::SELECTED_EVENT_CATEGORY.get() != 6
                                                                    || racing_game::TUTORIAL_STEP.get() >= 8
                                                            } else {
                                                                racing_game::SELECTED_EVENT_CATEGORY.get() != 6
                                                                    || racing_game::TUTORIAL_STEP.get() >= 7
                                                            } {
                                                                let var22: bool = var8 == 10;
                                                                var9 = var5;
                                                                var18 = var3;
                                                                var5 = length;
                                                                let var23: Ref<RaceEntity> = self.clone();
                                                                if self.entity_kind.get() != 2 {
                                                                    var16 = -1536 + (var9 << 9);
                                                                    let var24: bool =
                                                                        racing_game::k_ab_n.at(var23.segment_index.get()) as i32
                                                                            & 1 << var9
                                                                            == 0;
                                                                    let mut var25: i32 = 128;
                                                                    if var22 {
                                                                        var25 = 250;
                                                                        if var23.u_i_at.get() != 7
                                                                            && var23.u_i_at.get() != 3
                                                                            && var23.u_i_at.get() != 2
                                                                        {
                                                                            break 'next2;
                                                                        }
                                                                    }
                                                                    if var24
                                                                        && ranges_overlap(
                                                                            var5,
                                                                            var18,
                                                                            var16 - var25,
                                                                            var16 + var25,
                                                                        )
                                                                    {
                                                                        if var23.entity_kind.get() == 0 {
                                                                            IS_RING_EFFECT_ACTIVE.set(true);
                                                                            racing_game::um_a_109(
                                                                                0,
                                                                                21,
                                                                                false,
                                                                                if var22 { 0 } else { 15 },
                                                                            );
                                                                        }
                                                                        if var22 {
                                                                            var23.ring_count.set(var23.ring_count.get() + 10);
                                                                            if racing_game::SELECTED_EVENT_CATEGORY.get() == 6
                                                                                && racing_game::TUTORIAL_STEP.get() == 8
                                                                            {
                                                                                racing_game::IS_FIRE_HELD_AT_START
                                                                                    .set(racing_game::TUTORIAL_STEP_DONE_TIME);
                                                                            }
                                                                        } else {
                                                                            var23.ring_count.inc();
                                                                        }
                                                                        if var23.ring_count.get() > 10
                                                                            && racing_game::SELECTED_EVENT_CATEGORY.get() != 2
                                                                        {
                                                                            var23.ring_count.set(10);
                                                                        }
                                                                        if var23.ring_count.get() > racing_game::RING_LIMIT.get()
                                                                            && racing_game::SELECTED_EVENT_CATEGORY.get() == 2
                                                                        {
                                                                            var23.ring_count.set(racing_game::RING_LIMIT.get());
                                                                        }
                                                                        racing_game::k_ab_n.put(
                                                                            var23.segment_index.get(),
                                                                            (racing_game::k_ab_n.at(var23.segment_index.get())
                                                                                as i32
                                                                                | 1 << var9 & 255)
                                                                                as i8,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                            break 'sw3;
                                                        }
                                                        self.hit_boost_pad(length, var3, var5);
                                                    }
                                                    break 'sw3;
                                                }
                                                if racing_game::SELECTED_EVENT_CATEGORY.get() != 6
                                                    || racing_game::TUTORIAL_STEP.get() >= 8
                                                {
                                                    self.trigger_marker_jump(length, var3, var5);
                                                }
                                                break 'sw3;
                                            }
                                            self.hit_jump_ramp(length, var3, var5);
                                            break 'sw3;
                                        }
                                        self.hit_hazard(length, var3, var5);
                                    }
                                }
                            }
                        }
                        var7 += 1;
                    }
                }
                if !racing_game::DYNAMIC_ROAD_OBJECTS.get().is_null() {
                    let mut var26: i32 = -1;
                    {
                        let mut var27: i32 = 0;
                        'label287: while var27 < racing_game::DYNAMIC_ROAD_OBJECTS.len() {
                            let var28: i32 = racing_game::DYNAMIC_ROAD_OBJECTS.at(var27) & 65535;
                            let var29: i32 = (racing_game::DYNAMIC_ROAD_OBJECTS.at(var27) as u32 >> 24) as i32;
                            if self.segment_index.get() == var28 && self.segment_progress.get() > 400 {
                                let mut var30: i32 = 256;
                                'case5_2: {
                                    'case5_1: {
                                        'case5_0: {
                                            match var29 {
                                                2 | 3 => break 'case5_0,
                                                4 | 5 => break 'case5_2,
                                                _ => break 'case5_1,
                                            }
                                        }
                                        var30 = 2048;
                                    }
                                    let var31: i32 = ({
                                        var5 = -(var30 >> 1) + racing_game::DYNAMIC_ROAD_OBJECTS.at(var27 + 1);
                                        var5
                                    }) + var30;
                                    if ranges_overlap(length, var3, var5, var31) {
                                        if var29 == 1 {
                                            if self.character_type.get() == 5 {
                                                break 'label287;
                                            }
                                            racing_game::add_dynamic_road_object(
                                                2,
                                                var28,
                                                racing_game::DYNAMIC_ROAD_OBJECTS.at(var27 + 1),
                                                racing_game::DYNAMIC_ROAD_OBJECTS.at(var27 + 2),
                                                0,
                                            );
                                            var26 = var27;
                                        }
                                        if self.power_state.get() != 1
                                            && self.power_state.get() != 4
                                            && self.power_state.get() != 32
                                        {
                                            self.apply_hit(16384, 0, Ref::<RaceEntity>::NULL);
                                            if (var29 == 2 || var29 == 3) && !self.u_z_k.get() {
                                                self.u_z_k.set(true);
                                                self.height_above_ground.set(0);
                                                self.u_i_at.set(6);
                                            }
                                        }
                                        break 'label287;
                                    }
                                }
                            }
                            var27 += 4;
                        }
                    }
                    if var26 != -1 {
                        racing_game::DYNAMIC_ROAD_OBJECTS.set(racing_game::remove_int_range(
                            racing_game::DYNAMIC_ROAD_OBJECTS.get(),
                            var26,
                            4,
                        ));
                    }
                }
            }
        }
    }

    pub fn km_g_599(&self) {
        if racing_game::SELECTED_EVENT_CATEGORY.get() != 6 {
            if !self.u_ob_a.get().is_null() {
                let var0: Ref<sprite_animator::SpriteAnimator> = self.u_ob_a.get();
                if self.u_ob_a.get().is_stopped.get() && self.ring_count.get() > 0 {
                    self.u_ob_a.get().um_a_85(30, 2, 3000, 1);
                }
                self.ring_count.set(0);
            }
        }
    }

    pub fn hit_jump_ramp(&self, mut var0: i32, var1: i32, mut var2: i32) {
        if self.entity_kind.get() == 0 && self.speed.get() < racing_game::MIN_PLAYER_SPEED.get() {
            self.speed.set(self.target_speed.assign(racing_game::MIN_PLAYER_SPEED.get() << 1));
        }
        if self.entity_kind.get() != 0 || self.height_above_ground.get() <= 512 {
            var2 = -1536 + (var2 << 9);
            if ranges_overlap(var0, var1, var2 - 820, var2 + 820) {
                self.u_i_at.set(3);
                var0 = (self.get_top_speed() << 3) / 10;
                self.k_i_P.set(0x400000);
                if self.entity_kind.get() == 0 {
                    self.k_i_P.set(
                        (if self.boost_timer.get() <= 0 && self.speed.get() < var0 { 512 } else { 1024 })
                            << device_config::FIXED_POINT_SHIFT,
                    );
                }
                if self.entity_kind.get() == 0
                    && self.boost_timer.get() <= 0
                    && self.height_above_ground.get() <= 0
                    && self.speed.get() < var0
                {
                    self.speed.set(self.speed.get() >> 4);
                    self.k_i_P.set(self.speed.get());
                }
                if self.boost_timer.get() > 0 || self.speed.get() >= var0 {
                    self.speed.set(i32::min(racing_game::kmh_to_fixed_meters_per_second(150), self.speed.get()));
                }
                k_i_bw.set(0);
                self.throttle_mode.set(2);
                self.k_z_j.set(false);
            }
        }
    }

    pub fn trigger_marker_jump(&self, var0: i32, var1: i32, mut var2: i32) {
        if self.power_state.get() != 32 {
            let var3: bool = self.u_i_at.get() != 0;
            var2 = -1536 + (var2 << 9);
            if !var3 && ranges_overlap(var0, var1, var2 - 160, var2 + 160) && self.u_i_at.get() == 0 {
                self.u_i_at.set(7);
            }
        }
    }

    pub fn hit_boost_pad(&self, var0: i32, var1: i32, mut var2: i32) {
        if self.power_state.get() != 32 {
            if racing_game::SELECTED_EVENT_CATEGORY.get() != 6 {
                let var3: bool = self.u_i_at.get() != 0;
                let mut var4: i32 = 0;
                var2 = ({
                    var4 = racing_game::LANE_WIDTH.get() >> 1;
                    var4
                }) + var2 * racing_game::LANE_WIDTH.get()
                    - racing_game::ROAD_HALF_WIDTH.get();
                if !var3 && ranges_overlap(var0, var1, var2 - var4, var2 + var4) {
                    self.boost_timer.set(4096);
                    if self.entity_kind.get() == 0 {
                        self.speed.set(i32::max(racing_game::kmh_to_fixed_meters_per_second(135), self.speed.get()));
                        racing_game::um_a_85(racing_game::SHAKE_DURATION_HEAVY.get(), 0, 2, 1);
                        racing_game::um_a_109(0, 14, false, 0);
                        um_a_109(0, racer_tuning::HIT_RECOVERY_TIME.get() >> 1, false, 999);
                    }
                }
            }
        }
    }

    pub fn hit_hazard(&self, var0: i32, var1: i32, mut var2: i32) {
        if self.power_state.get() != 1 && self.power_state.get() != 32 {
            if racing_game::SELECTED_EVENT_CATEGORY.get() != 6 {
                let var3: bool = self.u_i_at.get() != 0;
                let mut var4: i32 = 0;
                var2 = ({
                    var4 = racing_game::LANE_WIDTH.get() >> 1;
                    var4
                }) + var2 * racing_game::LANE_WIDTH.get()
                    - racing_game::ROAD_HALF_WIDTH.get();
                if !var3 && ranges_overlap(var0, var1, var2 - var4, var2 + var4) && self.k_i_T.get() != 16384 {
                    self.apply_hit(16384, self.speed.get(), Ref::<RaceEntity>::NULL);
                }
            }
        }
    }

    pub fn apply_hit(&self, var0: i32, var1: i32, racer: Ref<RaceEntity>) {
        if !self.k_z_j.get() {
            self.k_z_i.set(true);
            self.k_z_j.set(false);
            let mut var3: bool = false;
            let mut var4: bool = false;
            if var0 & 32 != 0 {
                if self.entity_kind.get() == 0 {
                    racing_game::um_a_85(1000, 1, 0, 4);
                }
                if self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(50) {
                    self.speed.set(self.speed.get() - self.speed.get() / 25);
                }
                self.k_i_S.set(racer_tuning::HIT_RECOVERY_TIME.get());
            } else if var0 & 1 != 0 {
                if self.entity_kind.get() == 0 {
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_SIDE_HIT.get(), 1, 0, 2);
                }
            } else if var0 & 2 != 0 {
                if self.entity_kind.get() == 0 {
                    um_a_109(0, racer_tuning::HIT_RECOVERY_TIME.get() >> 1, false, 8);
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_SIDE_HIT.get(), 1, 0, 2);
                }
                if racer.is_null() || racer.entity_kind.get() != 1 {
                    var3 = true;
                } else if racer.mass.get() > self.mass.get() {
                    self.lateral_position.set(self.lateral_position.get() + 100);
                } else {
                    racer.lateral_position.set(racer.lateral_position.get() - 100);
                }
                self.lateral_bump.set(10);
                self.k_i_S.set(racer_tuning::HIT_RECOVERY_TIME.get());
            } else if var0 & 4 != 0 {
                if self.entity_kind.get() == 0 {
                    um_a_109(1, racer_tuning::HIT_RECOVERY_TIME.get() >> 1, false, 8);
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_SIDE_HIT.get(), 1, 0, 2);
                }
                if racer.is_null() || racer.entity_kind.get() != 1 {
                    var4 = true;
                } else if racer.mass.get() > self.mass.get() {
                    self.lateral_position.set(self.lateral_position.get() - 100);
                } else {
                    racer.lateral_position.set(racer.lateral_position.get() + 100);
                }
                self.lateral_bump.set(-10);
                self.k_i_S.set(racer_tuning::HIT_RECOVERY_TIME.get());
            } else if var0 & 8 != 0 {
                if self.entity_kind.get() == 0 {
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_SIDE_HIT.get(), 1, 0, 2);
                }
            } else if var0 & 64 != 0 {
                if self.entity_kind.get() == 0 {
                    um_a_109(0, racer_tuning::HIT_RECOVERY_TIME.get() >> 1, false, 8);
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_SIDE_HIT.get(), 1, 0, 2);
                    var3 = true;
                }
                if self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(50) {
                    self.speed.set(self.speed.get() - self.speed.get() / 25);
                }
                self.k_i_S.set(racer_tuning::HIT_RECOVERY_TIME.get());
            } else if var0 & 128 != 0 {
                if self.entity_kind.get() == 0 {
                    um_a_109(1, racer_tuning::HIT_RECOVERY_TIME.get() >> 1, false, 8);
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_SIDE_HIT.get(), 1, 0, 2);
                    var4 = true;
                }
                if self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(50) {
                    self.speed.set(self.speed.get() - self.speed.get() / 25);
                }
                self.k_i_S.set(racer_tuning::HIT_RECOVERY_TIME.get());
            } else if var0 & 256 != 0 {
                self.k_i_T.set(256);
                self.k_i_S.set(racer_tuning::STUN_TIME.get());
            } else if var0 & 512 != 0 {
                self.k_i_T.set(512);
                self.k_i_S.set(racer_tuning::STUN_TIME.get() >> 3);
            } else if var0 & 1024 != 0 {
                self.k_i_T.set(1024);
                self.k_i_S.set(racer_tuning::STUN_TIME.get() >> 3);
            } else if var0 & 16384 != 0 {
                self.km_g_599();
                self.k_i_T.set(16384);
                self.k_i_S.set(racer_tuning::HIT_RECOVERY_TIME.get());
                k_i_Z.set(0);
                if var1 == 0 && !self.same(&racing_game::PLAYER_RACER.get()) {
                    self.speed.set(self.target_speed.assign(racing_game::kmh_to_fixed_meters_per_second(0)));
                } else if self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(80) && self.speed.get() > var1 >> 1 {
                    self.speed.set(
                        self.target_speed
                            .assign(i32::max(racing_game::kmh_to_fixed_meters_per_second(40), self.speed.get() >> 1)),
                    );
                }
                self.um_b_274(false);
            } else if var0 & 2048 != 0 {
                self.k_i_T.set(2048);
                self.k_i_S.set(racer_tuning::BOOST_HIT_STATE_TIME.get());
            } else if var0 & 4096 != 0 {
                self.k_i_T.set(4096);
                self.k_i_S.set(racer_tuning::BOOST_HIT_STATE_TIME.get());
            }
            if var0 & 16 != 0 {
                self.k_z_k.set(self.lateral_position.get() < 0);
                self.k_z_j.set(true);
                self.k_i_S.set(racer_tuning::WALL_CRASH_TIME.get());
                self.throttle_mode.set(1);
                if self.entity_kind.get() == 0 {
                    racing_game::um_a_85(racing_game::milli_to_fixed(1000), 0, 2, 4);
                    k_oo_g.get().um_b_241();
                    k_oo_h.get().um_b_241();
                }
            }
            if self.entity_kind.get() == 0 {
                if self.drift_direction.get() != 0 && !racer.is_null() && racer.entity_kind.get() != 1 {
                    self.is_drift_end_requested.set(true);
                }
                if var3 {
                    self.lateral_position.set(self.lateral_position.get() + 200);
                }
                if var4 {
                    self.lateral_position.set(self.lateral_position.get() - 200);
                }
                if !racing_game::IS_RACE_FINISHED.get() {
                    racing_game::um_a_109(0, 11, false, 0);
                    if racing_game::IS_VIBRATION_ENABLED.get() {
                        game_engine::um_c_282(100);
                    }
                }
            }
        }
    }

    pub fn update_timers(&self, var0: i32) {
        if self.k_z_j.get() {
            if self.k_i_S.get() > var0 {
                self.k_i_S.set(self.k_i_S.get() - var0);
            } else {
                self.k_i_S.set(0);
            }
            if self.entity_kind.get() == 0 {
                let speed2: i32 = self.speed.get();
                let mut var2: i32 = 0;
                let var3: i32 = i32::max(
                    {
                        var2 = var0 << 1;
                        var2
                    },
                    0,
                );
                let var4: i32 = game_engine::FIXED_ONE.get();
                self.speed.set(speed2 + (i32::min(var3, var4) * (-self.speed.get() / 10) >> device_config::FIXED_POINT_SHIFT));
                self.heading_angle.set(self.heading_angle.get() - (self.heading_angle.get() >> 1));
                if self.k_i_S.get() == 0 {
                    let var5: Ref<RaceEntity> = self.clone();
                    self.speed.set(0);
                    var5.target_speed.set(0);
                    var5.heading_angle.set(0);
                    var5.k_z_i.set(false);
                    var5.k_z_j.set(false);
                    var5.k_i_S.set(0);
                    var5.k_i_T.set(0);
                    um_c_277();
                }
                k_oo_g.get().um_a_72(var0);
                k_oo_h.get().um_a_72(var0);
                racing_game::START_BOOST_CHARGE.set(0);
            }
        } else if self.k_i_S.get() > 0 {
            self.k_i_S.set(self.k_i_S.get() - var0);
            if self.k_i_S.get() <= 0 {
                self.k_i_T.set(0);
                self.k_z_i.set(false);
            }
            if self.entity_kind.get() == 0 {
                racing_game::START_BOOST_CHARGE.set(0);
            }
        }
        if self.lateral_bump.get() != 0 {
            self.lateral_position.set(self.lateral_position.get() + (if self.lateral_bump.get() > 0 { 5 } else { -5 }));
            self.lateral_bump.set(self.lateral_bump.get() + (if self.lateral_bump.get() > 0 { -5 } else { 5 }));
        }
        if self.entity_kind.get() == 0 {
            if !race_effects::SHARED_ANIMATOR_B.get().is_null() {
                race_effects::SHARED_ANIMATOR_B.get().um_a_72(var0);
                if race_effects::SHARED_ANIMATOR_B.get().is_stopped.get() {
                    race_effects::SHARED_ANIMATOR_B.get().um_b_241();
                }
            }
            if !race_effects::SHARED_ALPHA_ANIMATOR_B.get().is_null() {
                race_effects::SHARED_ALPHA_ANIMATOR_B.get().um_a_72(var0);
                if race_effects::SHARED_ALPHA_ANIMATOR_B.get().is_stopped.get() {
                    race_effects::SHARED_ALPHA_ANIMATOR_B.get().um_b_241();
                }
            }
        }
        if !racing_game::MOVING_HAZARD_ANIMATOR.get().is_null() && self.entity_kind.get() == 0 {
            if racing_game::um_n_393(0) == 5 && racing_game::RACE_FRAME_COUNT.get() % 10 < 8 {
                return;
            }
            if racing_game::GAME_STATE.get() == 42 {
                racing_game::MOVING_HAZARD_ANIMATOR.get().um_a_72(var0);
            }
        }
    }

    pub fn project_to_screen(&self, mut var0: i32) -> bool {
        let mut var1: i32 = 0;
        let mut var2: i32 = 0;
        if self.entity_kind.get() == 0
            && (!racing_game::IS_RACE_FINISHED.get() || racing_game::um_p_403(0) != 0 && racing_game::um_p_403(0) != 2)
            && (racing_game::um_b_240() != 0 || racing_game::um_b_240() == 0)
            && racing_game::get_stacked_state(racing_game::STATE_STACK_DEPTH.get()) != 39
            && racing_game::get_stacked_state(racing_game::STATE_STACK_DEPTH.get()) != 40
        {
            racing_game::convert_to_segment_frame(
                self.lateral_position.get(),
                self.segment_progress.get(),
                self.segment_index.get(),
                racing_game::CAMERA_SEGMENT.get(),
            );
            var1 = racing_game::CONVERTED_LATERAL.get();
            let mut converted_progress: i32 = racing_game::CONVERTED_PROGRESS.get();
            var1 -= racing_game::CAMERA_LATERAL.get();
            let mut var4: i32 = 0;
            let var5: i32 = game_engine::atan2(
                {
                    var4 = converted_progress - racing_game::CAMERA_PROGRESS.get();
                    var4
                },
                var1,
            );
            var1 = racing_game::CAMERA_YAW.get() + racing_game::CAMERA_YAW_EXTRA.get();
            var1 = var5 - var1;
            if ({
                var2 = {
                    converted_progress = racing_game::CAMERA_DISTANCE_BEHIND.get() + racing_game::MAYBE_BOOST_CAMERA_LAG.get();
                    converted_progress
                };
                var2
            }) <= 0
            {
                return false;
            }
            var1 = game_engine::fixed_to_int(game_engine::cos(var1 - game_engine::ANGLE_90) * var2);
        } else {
            if ({
                var2 = game_engine::fixed_to_int(racing_game::SLOT_DIR_Z.at(var0) * self.segment_progress.get())
                    + racing_game::SLOT_CAMERA_DEPTH.at(var0)
                    + 1
                    >> 1
                    << 1;
                var2
            }) <= 0
            {
                return false;
            }
            var1 = game_engine::fixed_to_int(racing_game::SLOT_DIR_X.at(var0) * self.segment_progress.get())
                + self.lateral_position.get()
                + racing_game::SLOT_CAMERA_X.at(var0);
        }
        let mut var6: i32 = game_engine::fixed_to_int(racing_game::SLOT_DIR_Y.at(var0) * self.segment_progress.get())
            + racing_game::MAYBE_SLOT_CAMERA_Y.at(var0);
        var1 = racing_game::SCREEN_CENTER_X.get() + var1 * racing_game::MAYBE_CAMERA_PRESET_PARAM.get() / var2;
        var0 = racing_game::MAYBE_CAMERA_PRESET.get() - var6 * racing_game::MAYBE_CAMERA_PRESET_PARAM.get() / var2;
        let mut var7: i32 = 0;
        if self.height_above_ground.get() == 0 {
            var7 = var0;
            if self.sprite_id.get() == 47 {
                var6 += HOVER_LIFT.get();
                var7 = racing_game::MAYBE_CAMERA_PRESET.get() - var6 * racing_game::MAYBE_CAMERA_PRESET_PARAM.get() / var2;
            }
        } else {
            var6 += self.height_above_ground.get();
            var7 = racing_game::MAYBE_CAMERA_PRESET.get() - var6 * racing_game::MAYBE_CAMERA_PRESET_PARAM.get() / var2;
        }
        'label36: {
            var6 = racing_game::CAMERA_DISTANCE_BEHIND.get();
            if var2 > var6 {
                var2 -= 40;
                if var2 < var6 {
                    var6 = game_engine::FIXED_ONE.get();
                    break 'label36;
                }
            }
            var6 = 0x1c2000 / var2;
        }
        self.screen_x.set(var1);
        self.screen_y.set(var7);
        self.shadow_screen_y.set(var0);
        self.sprite_scale.set(var6);
        return true;
    }

    pub fn um_a_63(&self) {
        let mut var74: bool = false;
        match self.entity_kind.get() {
            0 => {
                if racing_game::um_b_240() != 0 && racing_game::um_b_240() != 0 {
                    if racing_game::um_b_240() == 0 {
                        return;
                    }
                } else {
                    let mut screen_y2: i32 = self.screen_y.get();
                    let mut screen_x2: i32 = self.screen_x.get();
                    let mut var2: Ref<RaceEntity> = self.clone();
                    if u_i_G.get() > 0 {
                        draw_timed_animation_frame(
                            racing_game::MENU_SPRITES.at(0),
                            0,
                            screen_x2,
                            screen_y2,
                            racer_tuning::OVERLAY_ANIM_TIME.get() - u_i_G.get(),
                            racer_tuning::OVERLAY_ANIM_TIME.get(),
                        );
                    }
                    if racing_game::u_i_Y.get() > 0
                        && (racing_game::u_i_Y.get() / racing_game::u_i_X.get() % 2 == 1
                            || racing_game::u_i_Y.get() < racing_game::u_i_W.get())
                    {
                        game_engine::set_translucent_fill_color(i32::MIN);
                        game_engine::fill_rect_translucent(
                            game_engine::GRAPHICS.get(),
                            0,
                            0,
                            device_config::SCREEN_WIDTH.get(),
                            device_config::SCREEN_HEIGHT.get(),
                        );
                    }
                    screen_y2 = screen_y2;
                    if var2.height_above_ground.get() == 0
                        && var2.power_state.get() != 32
                        && (u_i_F.get() > 0 || var2.drift_direction.get() != 0)
                        && var2.speed.get() > 0
                    {
                        var2.draw_dust_and_skid_effects(2, 0);
                    }
                    let mut var3: i32 = 0;
                    let mut var4: i32 = k_i_Y.get();
                    let mut var5: i32 = var4 + 5;
                    if k_i_Y.get() == 1 && u_i_aT.get() == -1 || k_i_Y.get() == -1 && u_i_aT.get() == 1 {
                        k_i_Y.set(0);
                        var5 = 5;
                    }
                    if var2.power_state.get() == 32 {
                        var4 = var2.all_star_anim_frame_count.get();
                        if var2.u_i_aR.get() == 0 {
                            var3 = 3;
                            if k_i_Z.get() >= var4 {
                                var2.u_i_aR.inc();
                                k_i_Z.set(0);
                            }
                            var5 = k_i_Z.get();
                        }
                        if var2.u_i_aR.get() == 1 {
                            k_i_Z.set(k_i_Z.get() % var2.all_star_loop_frames.get());
                            var3 = 4;
                            if var2.power_state_timer.get() < 2457 {
                                var2.u_i_aR.inc();
                                k_i_Z.set(0);
                            }
                            if k_i_Y.get() > 1 {
                                var5 = 3;
                            } else if k_i_Y.get() < -1 {
                                var5 = 2;
                            } else {
                                var5 = 0;
                            }
                        }
                        if var2.u_i_aR.get() == 2 {
                            var3 = 3;
                            if k_i_Z.get() >= var4 {
                                var2.power_state_timer.set(0);
                                var2.power_state.set(0);
                                var2.u_i_aR.set(0);
                                k_i_Z.set(0);
                                if !racing_game::IS_RACE_FINISHED.get()
                                    && (racing_game::k_i_y.get() == 4 || sound_manager::get_channel_sound_id(0) == 4)
                                {
                                    racing_game::show_on_display_0();
                                }
                            }
                            var5 = k_i_Z.get();
                        }
                        var5 = k_ok_a.get().um_d_305(var3, var5);
                    }
                    if var2.k_i_T.get() == 16384
                        || var2.k_i_T.get() == 1024
                        || var2.k_i_T.get() == 512
                        || var2.k_i_T.get() == 2048
                        || var2.k_i_T.get() == 4096
                    {
                        let mut ints: Arr<i32> = Arr::<i32>::NULL;
                        if var2.same(&racing_game::PLAYER_RACER.get()) {
                            ints = PLAYER_HIT_SPIN_FRAMES.get();
                        } else {
                            ints = AI_HIT_SPIN_FRAMES.get();
                        }
                        var5 = ints.at(k_i_Z.get());
                    }
                    let var7: i32 = var5;
                    var3 = screen_y2;
                    let mut var8: i32 = screen_x2;
                    let racer: Ref<RaceEntity> = var2.clone();
                    let mut var10: i32 = -1;
                    if var7 >= 0 && var7 <= 10 {
                        var10 = var7 + 11;
                    }
                    let var11b: bool = racing_game::GAME_STATE.get() == 42
                        && racing_game::RACE_FRAME_COUNT.get() & 2 == 0
                        && var10 > 0
                        && racer.speed.get() > 0;
                    let mut var11: i32 = 0;
                    let mut var12: i32 = 0;
                    if racer.power_state.get() == 64 {
                        var12 = 3;
                    } else {
                        var12 = 0;
                    }
                    if IS_ITEM_BOX_EFFECT_ACTIVE.get() && !racer.u_z_d.get() && !racer.k_z_q.get() {
                        race_effects::k_ob_b.get().um_b_254(var8, var3, racer.sprite_scale.get(), 0);
                    }
                    if IS_RING_EFFECT_ACTIVE.get() && !racer.u_z_d.get() && !racer.k_z_q.get() {
                        race_effects::k_ob_e.get().um_b_254(var8, var3, racer.sprite_scale.get(), 0);
                    }
                    if IS_CRASH_EFFECT_ACTIVE.get() {
                        racing_game::u_aop_a.at(0).um_b_254(var8, var3, racer.sprite_scale.get(), 0);
                        racing_game::u_aop_a.at(1).um_b_254(var8, var3, racer.sprite_scale.get(), 0);
                        racing_game::u_aop_a.at(2).um_b_254(var8, var3, racer.sprite_scale.get(), 0);
                        racing_game::u_aop_a.at(3).um_b_254(var8, var3, racer.sprite_scale.get(), 0);
                        racing_game::u_aop_a.at(4).um_b_254(var8, var3, racer.sprite_scale.get(), 0);
                    }
                    if racer.k_z_j.get() && racer.power_state.get() != 32 {
                        racer.um_a_78(var8, var3);
                    } else {
                        racer.shadow_screen_y.set(racer.shadow_screen_y.get());
                        let mut var13: i32 = if racer.is_sprite_scaled() || racer.u_z_d.get() { 1 } else { 0 };
                        if racer.k_i_T.get() == 16384 {
                            var13 = 1;
                        }
                        if !racer.u_z_d.get()
                            && racer.power_state.get() != 4
                            && racer.k_i_T.get() != 512
                            && (racing_game::um_b_240() != 0 || racing_game::um_b_240() == 0)
                            && racing_game::get_stacked_state(racing_game::STATE_STACK_DEPTH.get()) != 39
                            && racing_game::get_stacked_state(racing_game::STATE_STACK_DEPTH.get()) != 40
                        {
                            if !racing_game::IS_RACE_FINISHED.get() && !racer.u_z_e.get() {
                                let mut shadow_frame_offset: i32 = racer.get_shadow_frame_offset(var7 << 2);
                                if racer.power_state.get() == 32 {
                                    shadow_frame_offset = 44;
                                }
                                if racer.k_i_P.get() > 0 && i32::wrapping_abs(k_i_Y.get()) < 3 {
                                    shadow_frame_offset = racer.get_shadow_frame_offset(20);
                                }
                                let sprite: Ref<animated_sprite::AnimatedSprite> = racing_game::MENU_SPRITES.at(55);
                                let shadow_screen_y2: i32 = racer.shadow_screen_y.get();
                                let var17: i32 = shadow_frame_offset;
                                let graphics: Graphics = game_engine::GRAPHICS.get();
                                sprite.um_a_163(graphics.clone(), var17, var8, shadow_screen_y2, 0, 0, 0);
                            } else if racer.power_state.get() == 32 {
                            }
                        }
                        if var13 != 0 {
                            ucls_c::um_a_72(var12);
                            if racer.u_z_d.get() {
                                racer.u_i_aS.inc();
                                if racer.u_i_aS.get() == 0 {
                                    racer.u_i_aS.set(1);
                                }
                                racer.sprite_scale.set(racer.sprite_scale.get() / racer.u_i_aS.get());
                                var3 += 8;
                                if racer.u_i_aS.get() == 20 {
                                    let mut segment_index2: i32 = racer.segment_index.get();
                                    while racing_game::SEGMENT_ROADSIDE_IMAGE.at((pre_inc(&mut segment_index2) << 1) + 1) as i32
                                        == 6
                                    {}
                                    racer.segment_index.set(segment_index2);
                                    racer.speed.set(0);
                                    racer.target_speed.set(0);
                                    racer.heading_angle.set(0);
                                    racer.lateral_position.set(racer.k_i_aQ.get());
                                    racer.u_z_d.set(false);
                                    racer.um_j_363();
                                    racer.k_z_q.set(true);
                                }
                            }
                            if racer.power_state.get() == 4 {
                                ucls_c::um_a_72(1);
                            }
                            ucls_c::um_a_90(racer.sprite_id.get(), var7, racer.sprite_scale.get(), var8, var3, 0);
                            let mut var20: i32 = 0;
                            if ({
                                var20 = racer.get_steering_overlay_frame();
                                var20
                            }) >= 0
                            {
                                ucls_c::um_a_90(racer.sprite_id.get(), var20, racer.sprite_scale.get(), var8, var3, 0);
                            }
                            if var11b {
                                ucls_c::um_a_90(racer.sprite_id.get(), var10, racer.sprite_scale.get(), var8, var3, 0);
                            }
                            ucls_c::um_a_63();
                        } else if racer.power_state.get() == 4 {
                            ucls_c::um_a_72(1);
                            ucls_c::um_a_90(racer.sprite_id.get(), var7, racer.sprite_scale.get(), var8, var3, 0);
                            let mut var21: i32 = 0;
                            if ({
                                var21 = racer.get_steering_overlay_frame();
                                var21
                            }) >= 0
                            {
                                ucls_c::um_a_90(racer.sprite_id.get(), var21, racer.sprite_scale.get(), var8, var3, 0);
                            }
                            if var11b {
                                ucls_c::um_a_90(racer.sprite_id.get(), var10, racer.sprite_scale.get(), var8, var3, 0);
                            }
                            ucls_c::um_a_63();
                        } else {
                            if racer.power_state.get() == 1
                                && racer.power_state.get() != 64
                                && racing_game::GAME_STATE.get() != 33
                                && racing_game::GAME_STATE.get() != 34
                            {
                                if k_ok_a.get().um_e_316() != 1 {
                                    k_ok_a.get().um_a_72(1);
                                } else {
                                    k_ok_a.get().um_a_72(0);
                                }
                            } else {
                                k_ok_a.get().um_a_72(var12);
                            }
                            let var22: i32 = var3;
                            var12 = var8;
                            let graphics2: Graphics = game_engine::GRAPHICS.get();
                            let sprite2: Ref<animated_sprite::AnimatedSprite> = k_ok_a.get();
                            k_ok_a.get().um_a_163(graphics2.clone(), var7, var8, var3, 0, 0, 0);
                            let mut var25: i32 = 0;
                            if ({
                                var25 = racer.get_steering_overlay_frame();
                                var25
                            }) >= 0
                            {
                                var8 = var25;
                                let graphics3: Graphics = game_engine::GRAPHICS.get();
                                let sprite3: Ref<animated_sprite::AnimatedSprite> = k_ok_a.get();
                                k_ok_a.get().um_a_163(graphics3.clone(), var8, var12, var22, 0, 0, 0);
                            }
                            if var11b {
                                var13 = var10;
                                let graphics4: Graphics = game_engine::GRAPHICS.get();
                                let sprite4: Ref<animated_sprite::AnimatedSprite> = k_ok_a.get();
                                k_ok_a.get().um_a_163(graphics4.clone(), var13, var12, var22, 0, 0, 0);
                            }
                        }
                    }
                    if racer.k_z_q.get() {
                        ucls_c::um_a_90(
                            29,
                            racing_game::RACE_FRAME_COUNT.get() / 8 % 3,
                            racer.sprite_scale.get(),
                            racer.screen_x.get(),
                            racer.screen_y.get() - k_ok_a.get().um_g_339(5) / 2,
                            0,
                        );
                    } else if racer.k_i_aQ.get() > 0 {
                        racer.k_i_aQ.set(racer.k_i_aQ.get() - 16);
                        ucls_c::um_a_90(
                            29,
                            racing_game::RACE_FRAME_COUNT.get() / 8 % 3,
                            racer.sprite_scale.get(),
                            racer.screen_x.get(),
                            racer.k_i_aQ.get(),
                            0,
                        );
                    }
                    if !racing_game::IS_RACE_FINISHED.get() {
                        var11 = 0;
                        if var2.height_above_ground.get() == 0 {
                            var11 = 1;
                        }
                        var2.draw_dust_and_skid_effects(var11, 0);
                        if u_i_aV.get() >= 0 {
                            var3 = 5 + k_i_Y.get();
                            let mut var30: i32 = if u_i_aV.get() == 0 { 0 } else { 1 };
                            if var2.is_sprite_scaled() {
                                let var31: i32 = k_ok_a.get().um_b_248(var3, var30);
                                var30 = k_ok_a.get().um_c_284(var3, var30);
                                screen_x2 += game_engine::fixed_to_int(var31 * var2.sprite_scale.get());
                                screen_y2 += game_engine::fixed_to_int(var30 * var2.sprite_scale.get());
                            } else {
                                screen_x2 += k_ok_a.get().um_b_248(var3, var30);
                                screen_y2 += k_ok_a.get().um_c_284(var3, var30);
                            }
                        }
                        var8 = screen_y2;
                        let var32: i32 = screen_x2;
                        if u_i_aV.get() >= 0 && u_i_aY.get() < 999 {
                            draw_timed_animation_frame(k_ok_b.get(), u_i_aV.get(), var32, var8, u_i_aW.get(), u_i_aX.get());
                        }
                        var8 = racing_game::PLAYER_RACER.get().screen_y.get() + 30;
                        let screen_x3: i32 = racing_game::PLAYER_RACER.get().screen_x.get();
                        if u_i_aV.get() >= 0 && u_i_aY.get() >= 999 {
                            draw_timed_animation_frame(k_ok_c.get(), u_i_aV.get(), screen_x3, var8, u_i_aW.get(), u_i_aX.get());
                        }
                        var2.um_i_355();
                    }
                    if !racing_game::IS_RACE_FINISHED.get() && self.u_i_N.get() != -1 {
                        var2 = self.clone();
                        let mut var34: i32 = 9;
                        let mut var35: i32 = 31;
                        'sw3: {
                            'case3_3: {
                                'case3_2: {
                                    'case3_1: {
                                        'case3_0: {
                                            match var2.u_i_N.get() {
                                                2 => break 'case3_0,
                                                3 => break 'case3_1,
                                                5 => break 'case3_3,
                                                _ => break 'case3_2,
                                            }
                                        }
                                        var35 = 26;
                                        var34 = 21;
                                        break 'sw3;
                                    }
                                    var34 = 9;
                                    var35 = 31;
                                }
                                break 'sw3;
                            }
                            var35 = 26;
                            var34 = 21;
                        }
                        {
                            let mut var36: i32 = 0;
                            while var36 < var2.u_i_O.get() {
                                var3 = k_i_Y.get() * -8;
                                if var2.u_i_N.get() == 4 {
                                    race_effects::k_ob_f.get().um_b_254(
                                        var2.screen_x.get() + game_engine::fixed_to_int(var3 * var2.sprite_scale.get()),
                                        var2.screen_y.get()
                                            + game_engine::fixed_to_int(((var36 + 1 << 3) + 25) * var2.sprite_scale.get()),
                                        var2.sprite_scale.get(),
                                        0,
                                    );
                                } else {
                                    kcls_v::um_a_97(
                                        var35,
                                        var34,
                                        var2.sprite_scale.get(),
                                        var2.screen_x.get() + game_engine::fixed_to_int(var3 * var2.sprite_scale.get()),
                                        var2.screen_y.get()
                                            + game_engine::fixed_to_int(((var36 + 1 << 3) + 25) * var2.sprite_scale.get()),
                                        0,
                                        false,
                                    );
                                }
                                var36 += 1;
                            }
                        }
                        return;
                    }
                }
            }
            1 => {
                if self.racer_id.get() == racing_game::PLAYER_RACER.get().u_i_K.get()
                    && racing_game::PLAYER_RACER.get().u_z_e.get()
                {
                    self.screen_x.set(racing_game::SCREEN_CENTER_X.get());
                }
                'label748: {
                    let mut sprite_scale2: i32 = self.sprite_scale.get();
                    let mut screen_y3: i32 = self.screen_y.get();
                    let screen_x4: i32 = self.screen_x.get();
                    let var40: Ref<RaceEntity> = self.clone();
                    if self.k_z_j.get() && var40.power_state.get() != 32 {
                        var40.um_a_78(screen_x4, screen_y3);
                    } else {
                        let mut var41: bool = true;
                        let mut var42: i32 = 0;
                        if racing_game::SEGMENT_CURVE.at(var40.segment_index.get()) != 0 {
                            var41 = false;
                            if ({
                                var42 = racing_game::get_curve_run_sum(var40.segment_index.get());
                                var42
                            }) < 0
                            {
                                var42 = -var42;
                            }
                            if var42 < 85 {
                                var41 = true;
                            }
                            var42 = racing_game::get_curve_run_sum(var40.segment_index.get());
                        }
                        let mut var43: i32 = 0;
                        let mut var44: i32 = 0;
                        'label652: {
                            let mut var45: i32 = 0;
                            'label750: {
                                if !var41 && !var40.u_z_k.get() {
                                    let visible_slot2: i32 = var40.visible_slot.get();
                                    if var40.visible_slot.get() < 0 {
                                        break 'label748;
                                    }
                                    let var47: i32 = racing_game::k_ai_aQ.at(visible_slot2)
                                        - racing_game::CAMERA_YAW.get()
                                        - racing_game::CAMERA_YAW_EXTRA.get();
                                    let var48: i32 =
                                        var40.lateral_position.get() - racing_game::PLAYER_RACER.get().lateral_position.get();
                                    if i32::wrapping_abs(var47) < racer_tuning::SPRITE_STRAIGHT_VIEW_ANGLE {
                                        if i32::wrapping_abs(var48) >= 50 + visible_slot2 * 10 {
                                            var43 = 2;
                                            var44 = if var42 < 0 { 1 } else { 0 };
                                            break 'label652;
                                        }
                                        var43 = 5;
                                    } else {
                                        var43 = 2;
                                        if var42 < 0 {
                                            var45 = 1;
                                            break 'label750;
                                        }
                                    }
                                } else {
                                    var43 = 5;
                                }
                                var45 = 0;
                            }
                            var44 = var45;
                        }
                        var40.shadow_screen_y.set(var40.shadow_screen_y.get());
                        if racing_game::PLAYER_RACER.get().is_slipstreaming.get()
                            && var40.race_position.get() == racing_game::PLAYER_RACER.get().race_position.get() - 1
                        {
                            u_op_a.get().um_b_254(screen_x4, screen_y3, sprite_scale2, 0);
                        }
                        if var40.k_i_T.get() == 512 {
                            var40.u_i_aQ.inc();
                            if var40.u_i_aQ.get() > 3 {
                                var40.u_i_aQ.set(0);
                            }
                        } else if (var40.k_i_T.get() == 16384
                            || var40.k_i_T.get() == 1024
                            || var40.k_i_T.get() == 2048
                            || var40.k_i_T.get() == 4096)
                            && var40.k_z_i.get()
                        {
                            var40.u_i_aQ.inc();
                            if var40.u_i_aQ.get() > 5 {
                                var40.u_i_aQ.set(0);
                            }
                        } else if var40.power_state.get() == 32 {
                            var40.u_i_aQ.inc();
                        } else if var40.power_state.get() != 1 {
                            var40.u_i_aQ.set(0);
                        }
                        ucls_c::um_a_72(0);
                        if var40.u_z_d.get() {
                            if var40.u_i_aS.get() == 0 {
                                var40.u_i_aS.set(1);
                            }
                            sprite_scale2 /= var40.u_i_aS.get();
                            screen_y3 += 8;
                        }
                        if var40.k_i_T.get() != 16384
                            && var40.k_i_T.get() != 1024
                            && var40.k_i_T.get() != 512
                            && var40.k_i_T.get() != 2048
                            && var40.k_i_T.get() != 4096
                        {
                            if var40.power_state.get() == 32 {
                                let all_star_anim_frame_count2: i32 = var40.all_star_anim_frame_count.get();
                                let mut var50: i32 = 0;
                                if var40.u_i_aR.get() == 0 {
                                    var50 = 3;
                                    if var40.u_i_aQ.get() >= all_star_anim_frame_count2 {
                                        var40.u_i_aR.inc();
                                    }
                                }
                                if var40.u_i_aR.get() == 1 {
                                    var40.u_i_aQ.set(var40.u_i_aQ.get() % var40.all_star_loop_frames.get());
                                    var50 = 4;
                                    if var40.power_state_timer.get() < 2457 {
                                        var40.u_i_aR.inc();
                                    }
                                    var40.u_i_aQ.set(var40.u_i_aQ.get() & 1);
                                }
                                if var40.u_i_aR.get() == 2 {
                                    var50 = 3;
                                    if var40.u_i_aQ.get() >= all_star_anim_frame_count2 {
                                        var40.power_state_timer.set(0);
                                        var40.power_state.set(0);
                                        var40.u_i_aR.set(0);
                                    }
                                }
                                var43 = k_ok_a.get().um_d_305(var50, var40.u_i_aQ.get());
                                if var40.power_state.get() == 4 {
                                    ucls_c::um_a_72(1);
                                    ucls_c::um_a_90(var40.sprite_id.get(), var43, sprite_scale2, screen_x4, screen_y3, var44);
                                    ucls_c::um_a_72(0);
                                } else {
                                    ucls_c::um_a_90(var40.sprite_id.get(), var43, sprite_scale2, screen_x4, screen_y3, var44);
                                }
                                ucls_c::um_a_72(0);
                            } else if var40.power_state.get() == 4 {
                                ucls_c::um_a_72(1);
                                ucls_c::um_a_90(var40.sprite_id.get(), var43, sprite_scale2, screen_x4, screen_y3, var44);
                                ucls_c::um_a_72(0);
                            } else {
                                ucls_c::um_a_90(var40.sprite_id.get(), var43, sprite_scale2, screen_x4, screen_y3, var44);
                            }
                        } else {
                            let mut var51: i32 = 0;
                            if var40.u_i_aQ.get() & 1 == 0 {
                                var51 = 2;
                            } else {
                                var51 = 5;
                            }
                            if var40.k_i_T.get() == 512 || var40.k_i_T.get() == 4096 {
                                ucls_c::um_a_98(
                                    var40.sprite_id.get(),
                                    var51,
                                    sprite_scale2,
                                    screen_x4,
                                    screen_y3,
                                    var44,
                                    false,
                                    -1,
                                    true,
                                );
                            } else if var40.power_state.get() == 4 {
                                ucls_c::um_a_72(1);
                                ucls_c::um_a_90(var40.sprite_id.get(), var51, sprite_scale2, screen_x4, screen_y3, var44);
                                ucls_c::um_a_72(0);
                            } else {
                                ucls_c::um_a_90(var40.sprite_id.get(), var51, sprite_scale2, screen_x4, screen_y3, var44);
                            }
                        }
                        if racing_game::GAME_STATE.get() == 42 && racing_game::RACE_FRAME_COUNT.get() & 2 == 0 {
                            ucls_c::um_a_90(var40.sprite_id.get(), var43 + 11, sprite_scale2, screen_x4, screen_y3, var44);
                        }
                        ucls_c::um_a_63();
                        let var52: i32 = sprite_scale2;
                        let mut var53: i32 = var43;
                        let var54: i32 = screen_y3;
                        var44 = screen_x4;
                        let racer2: Ref<RaceEntity> = var40.clone();
                        if !racing_game::IS_RACE_FINISHED.get()
                            && racer2.race_position.get() <= racing_game::PLAYER_RACER.get().race_position.get()
                        {
                            let race_position2: i32 = racer2.race_position.get();
                            var42 = racing_game::u_ol_a.get().um_f_330(race_position2 + 0);
                            let var57: i32 = racing_game::u_ol_a.get().um_g_339(0);
                            var53 = ucls_c::um_a_84(racer2.sprite_id.get(), var53, 1, var52);
                            var53 = var54 - var53 - var57;
                            var43 = var44 - (var42 >> 1);
                            racing_game::draw_sprite_frame_and_measure(
                                racing_game::u_ol_a.get(),
                                0,
                                race_position2,
                                var43,
                                var53,
                            );
                        }
                    }
                    var40.um_i_355();
                    if var40.k_z_q.get() {
                        ucls_c::um_a_90(
                            29,
                            racing_game::RACE_FRAME_COUNT.get() / 8 % 3,
                            sprite_scale2,
                            screen_x4,
                            screen_y3 - 10,
                            0,
                        );
                    } else if var40.k_i_aQ.get() > 0 {
                        var40.k_i_aQ.set(var40.k_i_aQ.get() - 16);
                        ucls_c::um_a_90(
                            29,
                            racing_game::RACE_FRAME_COUNT.get() / 8 % 3,
                            sprite_scale2,
                            screen_x4,
                            var40.k_i_aQ.get(),
                            0,
                        );
                    }
                }
                if !racing_game::IS_RACE_FINISHED.get() && self.u_i_N.get() != -1 {
                    let var58: Ref<RaceEntity> = self.clone();
                    let mut var59: i32 = 9;
                    let mut var60: i32 = 31;
                    'sw6: {
                        'case6_3: {
                            'case6_2: {
                                'case6_1: {
                                    'case6_0: {
                                        match var58.u_i_N.get() {
                                            2 => break 'case6_0,
                                            3 => break 'case6_1,
                                            5 => break 'case6_3,
                                            _ => break 'case6_2,
                                        }
                                    }
                                    var60 = 26;
                                    var59 = 21;
                                    break 'sw6;
                                }
                                var59 = 9;
                                var60 = 31;
                            }
                            break 'sw6;
                        }
                        var60 = 26;
                        var59 = 21;
                    }
                    let mut var61: i32 = -10;
                    let mut var62: i32 = 0;
                    if i32::wrapping_abs({
                        var62 = racing_game::get_curve_run_sum(var58.segment_index.get());
                        var62
                    }) > 85
                    {
                        var61 = -10 + (if var62 > 0 { 8 } else { -8 });
                    }
                    if var58.u_i_N.get() != 4 {
                        kcls_v::um_a_97(
                            var60,
                            var59,
                            var58.sprite_scale.get(),
                            var58.screen_x.get() + game_engine::fixed_to_int(var61 * var58.sprite_scale.get()),
                            var58.screen_y.get() + game_engine::fixed_to_int(23 * var58.sprite_scale.get()),
                            0,
                            false,
                        );
                        return;
                    }
                    race_effects::k_ob_f.get().um_b_254(
                        var58.screen_x.get() + game_engine::fixed_to_int(var61 * var58.sprite_scale.get()),
                        var58.screen_y.get() + game_engine::fixed_to_int(23 * var58.sprite_scale.get()),
                        var58.sprite_scale.get(),
                        0,
                    );
                }
            }
            2 => {
                if self.projectile_direction.get() == 0 {
                    let sprite_scale3: i32 = self.sprite_scale.get();
                    let screen_y4: i32 = self.screen_y.get();
                    let screen_x5: i32 = self.screen_x.get();
                    let var66: Ref<RaceEntity> = self.clone();
                    let mut var67: i32 = 1;
                    let mut var68: i32 = 0;
                    if var66.projectile_direction.get() == 1 {
                        var67 = 3;
                        var68 = 2;
                    }
                    let mut var69: i32 = 1;
                    let mut var70: i32 = 0;
                    if racing_game::SEGMENT_CURVE.at(var66.segment_index.get()) != 0 {
                        var69 = 0;
                        if ({
                            var70 = racing_game::get_curve_run_sum(var66.segment_index.get());
                            var70
                        }) < 0
                        {
                            var70 = -var70;
                        }
                        if var70 < 85 {
                            var69 = 1;
                        }
                        var70 = racing_game::get_curve_run_sum(var66.segment_index.get());
                    }
                    'label676: {
                        let mut var71: bool = false;
                        'label752: {
                            if var69 == 0 && var66.u_i_L.get() != 0 {
                                var69 = var66.visible_slot.get();
                                if var66.visible_slot.get() < 0 {
                                    return;
                                }
                                let var72: i32 = racing_game::k_ai_aQ.at(var69)
                                    - racing_game::CAMERA_YAW.get()
                                    - racing_game::CAMERA_YAW_EXTRA.get();
                                let var73: i32 =
                                    var66.lateral_position.get() - racing_game::PLAYER_RACER.get().lateral_position.get();
                                if i32::wrapping_abs(var72) < racer_tuning::SPRITE_STRAIGHT_VIEW_ANGLE {
                                    if i32::wrapping_abs(var73) >= 50 + var69 * 10 {
                                        var67 = var68;
                                        var74 = var70 < 0;
                                        break 'label676;
                                    }
                                    var67 = var67;
                                } else {
                                    var67 = var68;
                                    if var70 < 0 {
                                        var71 = true;
                                        break 'label752;
                                    }
                                }
                            } else {
                                var67 = var67;
                            }
                            var71 = false;
                        }
                        var74 = var71;
                    }
                    if var66.u_i_L.get() == 6 {
                        var67 = game_engine::u_i_d2.get() % 3;
                        var74 = false;
                    }
                    var66.shadow_screen_y.set(var66.shadow_screen_y.get());
                    if var66.u_i_L.get() != 0 {
                        ucls_c::um_a_90(55, 44, sprite_scale3, screen_x5, var66.shadow_screen_y.get(), if var74 { 1 } else { 0 });
                    }
                    ucls_c::um_a_72(0);
                    ucls_c::um_a_90(var66.sprite_id.get(), var67, sprite_scale3, screen_x5, screen_y4, if var74 { 1 } else { 0 });
                    ucls_c::um_a_63();
                }
            }
            _ => {}
        }
    }

    pub fn um_b_243(&self, mut var0: i32) -> i32 {
        if (racing_game::PLAYER_RACER.get().power_state.get() == 32 || racing_game::PLAYER_RACER.get().power_state.get() == 2048)
            && !self.same(&racing_game::PLAYER_RACER.get())
        {
            var0 = 0;
        }
        if self.power_state.get() == 32 {
            self.speed.set(self.get_top_speed() * 130 / 100);
            self.target_speed.set(self.speed.get());
        }
        if self.power_state.get() == 2048 {
            self.speed.set(self.get_top_speed() * 115 / 100);
            self.target_speed.set(self.speed.get());
        }
        if self.power_state.get() == 64 {
            var0 >>= 1;
        }
        if self.power_state.get() == 256 {
            var0 >>= 1;
        }
        if self.power_state.get() == 1 {
            self.u_i_aQ.inc();
            if self.u_i_aQ.get() > 1 {
                self.u_i_aQ.set(0);
            }
        }
        if self.power_state.get() == 1024 {
            let var1: Ref<RaceEntity> = self.clone();
            let var2: Ref<alpha_sprite_animator::AlphaSpriteAnimator> = self.u_op_d.get();
            if self.u_op_d.get().is_assigned.get() {
                if var1.u_i_L.get() == -1 {
                    if var1.u_op_d.get().animation_id.get() == 2 {
                        var1.u_i_L.set(5);
                    }
                    if var1.u_i_L.get() != -1 {
                        var1.item_uses_left
                            .set(item_tables::ITEM_PARAMS.at(var1.character_type.get()).at(var1.u_i_L.get()).at(0));
                        if var1.item_uses_left.get() > 1 {
                            var1.item_use_delay
                                .set(item_tables::ITEM_PARAMS.at(var1.character_type.get()).at(var1.u_i_L.get()).at(2));
                        }
                    }
                }
                var1.u_op_d.get().um_c_277();
            }
            {
                let mut var3: i32 = 0;
                while var3 < racing_game::ITEM_PROJECTILES.len() {
                    if racing_game::ITEM_PROJECTILES.at(var3).is_active.get() {
                        if racing_game::ITEM_PROJECTILES.at(var3).u_i_L.get() == 3
                            && racing_game::ITEM_PROJECTILES.at(var3).projectile_target_id.get() == var1.racer_id.get()
                            && racing_game::ITEM_PROJECTILES.at(var3).projectile_direction.get() == 0
                        {
                            if var1.u_i_L.get() == -1 {
                                var1.u_i_L.set(3);
                                var1.item_uses_left
                                    .set(item_tables::ITEM_PARAMS.at(var1.character_type.get()).at(var1.u_i_L.get()).at(0));
                                if var1.item_uses_left.get() > 1 {
                                    var1.item_use_delay
                                        .set(item_tables::ITEM_PARAMS.at(var1.character_type.get()).at(var1.u_i_L.get()).at(2));
                                }
                            }
                            racing_game::ITEM_PROJECTILES.at(var3).deactivate();
                            break;
                        }
                        if racing_game::ITEM_PROJECTILES.at(var3).u_i_L.get() == 0 {
                            if var1.u_i_L.get() == -1 {
                                var1.u_i_L.set(0);
                                var1.item_uses_left
                                    .set(item_tables::ITEM_PARAMS.at(var1.character_type.get()).at(var1.u_i_L.get()).at(0));
                                if var1.item_uses_left.get() > 1 {
                                    var1.item_use_delay
                                        .set(item_tables::ITEM_PARAMS.at(var1.character_type.get()).at(var1.u_i_L.get()).at(2));
                                }
                            }
                            racing_game::ITEM_PROJECTILES.at(var3).deactivate();
                            break;
                        }
                    }
                    var3 += 1;
                }
            }
        }
        self.u_op_b.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        self.u_ob_a.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        self.u_op_e.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        let mut var4: Ref<alpha_sprite_animator::AlphaSpriteAnimator> = self.u_op_d.get();
        if self.u_op_d.get().is_stopped.get() {
            var4 = self.u_op_d.get();
            if self.u_op_d.get().is_assigned.get() {
                self.u_op_d.get().um_c_277();
                if self.u_op_d.get().animation_id.get() == 2 && self.u_op_d.get().sprite_id.get() == 31 {
                    if self.same(&racing_game::PLAYER_RACER.get()) {
                        racing_game::um_a_109(0, 11, false, 0);
                    }
                    if self.power_state.get() != 1 && self.power_state.get() != 32 {
                        self.set_power_state(256, 6144 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(5).at(1));
                        self.u_op_b.get().um_a_85(31, 0, 1536, -1);
                    }
                }
            }
        } else {
            self.u_op_d.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        }
        var4 = self.u_op_c.get();
        if self.u_op_c.get().is_stopped.get() {
            var4 = self.u_op_c.get();
            if self.u_op_c.get().is_assigned.get() {
                self.u_op_c.get().um_c_277();
                if self.u_op_c.get().animation_id.get() == 0 && self.u_op_c.get().sprite_id.get() == 33 {
                    self.power_state.set(0);
                } else if self.u_op_c.get().animation_id.get() == 1 && self.u_op_c.get().sprite_id.get() == 32 {
                    self.set_power_state(4, 18432 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(7).at(1));
                } else if self.u_op_c.get().animation_id.get() == 1 && self.u_op_c.get().sprite_id.get() == 31 {
                    {
                        let mut var5: i32 = 0;
                        while var5 < racing_game::RACERS.len() {
                            if !self.same(&racing_game::RACERS.at(var5))
                                && racing_game::RACERS.at(var5).character_type.get() != 2
                                && (!racing_game::RACERS.at(var5).same(&racing_game::PLAYER_RACER.get())
                                    || racing_game::RACERS.at(var5).same(&racing_game::PLAYER_RACER.get())
                                        && game_engine::random_range(1, 10) > 8)
                            {
                                racing_game::RACERS.at(var5).u_op_d.get().um_a_85(31, 2, 3000, 1);
                            }
                            var5 += 1;
                        }
                    }
                }
            }
        } else {
            self.u_op_c.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        }
        if !self.u_ob_b.get().is_null() {
            self.u_ob_b.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        }
        var4 = self.u_op_f.get();
        if !self.u_op_f.get().is_stopped.get() {
            self.u_op_f.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        }
        return var0;
    }

    pub fn um_i_355(&self) {
        if !racing_game::u_z_e.get() {
            if self.power_state.get() == 256 {
                self.u_op_b.get().um_b_254(self.screen_x.get(), self.screen_y.get(), self.sprite_scale.get(), 0);
            }
            if self.power_state.get() == 1 {
                kcls_v::um_a_97(
                    32,
                    self.u_i_aQ.get(),
                    self.sprite_scale.get(),
                    self.screen_x.get(),
                    self.screen_y.get(),
                    0,
                    false,
                );
            }
            if (self.power_state.get() == 2048 || self.power_state.get() == 4096)
                && self.same(&racing_game::PLAYER_RACER.get())
                && self.k_i_T.get() != 16384
            {
                if self.power_state.get() == 4096 {
                    ucls_c::um_a_72(1);
                }
                let mut var0: i32 = 5 + k_i_Y.get();
                let mut var1: i32 = racing_game::MENU_SPRITES.at(self.sprite_id.get()).um_b_248(var0, 6);
                let mut var2: i32 = racing_game::MENU_SPRITES.at(self.sprite_id.get()).um_c_284(var0, 6);
                let mut var3: i32 = racing_game::MENU_SPRITES.at(self.sprite_id.get()).um_b_248(var0, 7);
                var0 = racing_game::MENU_SPRITES.at(self.sprite_id.get()).um_c_284(var0, 7);
                var1 = game_engine::fixed_to_int(var1 * self.sprite_scale.get());
                var2 = game_engine::fixed_to_int(var2 * self.sprite_scale.get());
                var3 = game_engine::fixed_to_int(var3 * self.sprite_scale.get());
                var0 = game_engine::fixed_to_int(var0 * self.sprite_scale.get());
                let var4: bool = k_i_Y.get() > 0;
                let mut var5: i32 = k_i_Y.get();
                var5 = i32::wrapping_abs(k_i_Y.get()) / 2;
                kcls_v::km_a_128(
                    56,
                    var5,
                    -1,
                    racing_game::u_i_D.get() - 5,
                    self.sprite_scale.get(),
                    var3 + self.screen_x.get(),
                    var0 + self.screen_y.get(),
                    if var4 { 1 } else { 0 },
                    false,
                    false,
                );
                kcls_v::km_a_128(
                    56,
                    var5,
                    -1,
                    racing_game::u_i_D.get() - 5,
                    self.sprite_scale.get(),
                    var1 + self.screen_x.get(),
                    var2 + self.screen_y.get(),
                    if var4 { 1 } else { 0 },
                    false,
                    false,
                );
                kcls_v::km_a_128(
                    56,
                    var5,
                    -1,
                    racing_game::u_i_D.get(),
                    self.sprite_scale.get(),
                    var3 + self.screen_x.get(),
                    var0 + self.screen_y.get(),
                    if var4 { 1 } else { 0 },
                    false,
                    false,
                );
                kcls_v::km_a_128(
                    56,
                    var5,
                    -1,
                    racing_game::u_i_D.get(),
                    self.sprite_scale.get(),
                    var1 + self.screen_x.get(),
                    var2 + self.screen_y.get(),
                    if var4 { 1 } else { 0 },
                    false,
                    false,
                );
                if self.power_state.get() == 4096 {
                    ucls_c::um_a_72(0);
                }
            }
            let mut var6: Ref<alpha_sprite_animator::AlphaSpriteAnimator> = self.u_op_c.get();
            if self.u_op_c.get().is_assigned.get() {
                self.u_op_c.get().um_b_254(self.screen_x.get(), self.screen_y.get(), self.sprite_scale.get(), 0);
            }
            var6 = self.u_op_d.get();
            if self.u_op_d.get().is_assigned.get() {
                self.u_op_d.get().um_b_254(self.screen_x.get(), self.screen_y.get(), self.sprite_scale.get(), 0);
            }
            self.u_ob_a.get().um_b_254(self.screen_x.get(), self.screen_y.get(), self.sprite_scale.get(), 0);
            self.u_op_e.get().um_b_254(self.screen_x.get(), self.screen_y.get(), self.sprite_scale.get(), 0);
            if self.is_locked_on_by_homing.get() {
                let sprite_scale2: i32 = self.sprite_scale.get();
                self.u_ob_b.get().um_b_254(self.screen_x.get(), self.screen_y.get(), i32::max(self.sprite_scale.get(), 1024), 0);
            }
            var6 = self.u_op_f.get();
            if !self.u_op_f.get().is_stopped.get() {
                self.u_op_f.get().um_b_254(self.screen_x.get(), self.screen_y.get(), self.sprite_scale.get(), 0);
            }
        }
    }

    pub fn get_shadow_frame_offset(&self, mut var0: i32) -> i32 {
        var0 = var0;
        match self.sprite_id.get() {
            43 => {
                var0 += 2;
            }
            47 => {
                var0 += 1;
            }
            51 => {
                var0 += 3;
            }
            _ => {}
        }
        return var0;
    }

    pub fn um_a_78(&self, var0: i32, var1: i32) {
        let var2: i32 = 0;
        let var3: Ref<alpha_sprite_animator::AlphaSpriteAnimator> = k_oo_g.get();
        k_oo_g.get().palette_index.set(var2);
        k_oo_g.get().um_b_254(var0, var1, self.sprite_scale.get(), if self.k_z_k.get() { 0 } else { 1 });
        k_oo_h.get().um_b_254(var0, var1, self.sprite_scale.get(), if self.k_z_k.get() { 0 } else { 1 });
    }

    pub fn um_a_107(&self, var0: i32, mut var1: i32, var2: bool) {
        for var3 in 0..8 {
            if u_ai_d.at(var3) > 0 {
                u_ai_d.put(var3, u_ai_d.at(var3) - var0);
            }
        }
        if var2 {
            if u_i_bc.get() > 0 {
                u_i_bc.set(u_i_bc.get() - var0);
            }
            if u_i_bc.get() <= 0 {
                var1 = racer_tuning::DUST_PUFF_LIFETIME.get();
                if self.drift_direction.get() != 0 {
                    var1 = racer_tuning::DRIFT_DUST_PUFF_LIFETIME.get();
                }
                u_ai_d.put(u_i_bd.get(), var1);
                u_ai_e.put(u_i_bd.get(), var1);
                u_i_bc.set(racer_tuning::DUST_PUFF_INTERVAL.get());
                u_ai_f.get().put(u_i_bd.get(), self.screen_x.get() + game_engine::random_range(-1, 2));
                u_ai_g.put(u_i_bd.get(), self.screen_y.get());
                u_i_bd.set((u_i_bd.get() + 1) % 8);
            }
        }
    }

    pub fn draw_dust_and_skid_effects(&self, var0: i32, var1: i32) {
        if self.height_above_ground.get() <= 0 && !self.u_z_d.get() {
            let mut var2: i32 = 0;
            let mut var3: i32 = 0;
            let mut var4: i32 = 0;
            let mut var5: i32 = game_engine::fixed_to_int(game_engine::cos(self.heading_angle.get()) * 40);
            let surface_type: i32 = self.get_surface_type(self.segment_index.get(), true);
            while var2 < racer_tuning::DUST_ANCHOR_POINTS.len() {
                var2 += 1;
                let mut var7: i32 = 0;
                let mut var8: i32 = var1;
                if (self.sprite_id.get() != 47 || HOVER_LIFT.get() <= 15) && var0 & 1 != 0 {
                    let mut var9: i32 = 5 + k_i_Y.get();
                    let mut var10: i32 = -1;
                    let mut var11: i32 = 0;
                    if ({
                        var11 = var2 - 1;
                        var11
                    }) <= 1
                    {
                        if var11 == 0 {
                            if var9 < 5 {
                                var10 = racer_tuning::DUST_ANCHOR_POINTS.at(0);
                            } else if var9 > 5 {
                                var10 = racer_tuning::DUST_ANCHOR_POINTS.at(1);
                            }
                        }
                    } else {
                        var10 = racer_tuning::DUST_ANCHOR_POINTS.at(var11);
                    }
                    if var10 >= 0 {
                        if self.character_type.get() != 0 && self.character_type.get() != 1 && self.character_type.get() != 4
                            || self.power_state.get() != 32
                        {
                            if self.is_sprite_scaled() {
                                let var12: i32 = k_ok_a.get().um_b_248(var9, var10);
                                var9 = k_ok_a.get().um_c_284(var9, var10);
                                var7 = game_engine::fixed_to_int(var12 * self.sprite_scale.get());
                                var8 = var1 + game_engine::fixed_to_int(var9 * self.sprite_scale.get());
                            } else {
                                var7 = k_ok_a.get().um_b_248(var9, var10);
                                var8 = var1 + k_ok_a.get().um_c_284(var9, var10);
                            }
                        }
                        for var13 in 0..8 {
                            if u_ai_d.at(var13) > 0 && self.k_i_T.get() & -7 == 0 {
                                var9 = racer_tuning::DUST_PUFF_END_SCALE.get();
                                let var14: i32 = racing_game::SURFACE_TYPES.at(surface_type).at(2);
                                let var15: i32 =
                                    (u_ai_e.at(var13) - u_ai_d.at(var13) << device_config::FIXED_POINT_SHIFT) / u_ai_e.at(var13);
                                var9 = racer_tuning::DUST_PUFF_START_SCALE.get()
                                    + game_engine::fixed_to_int((var9 - racer_tuning::DUST_PUFF_START_SCALE.get()) * var15);
                                let var16: i32 = game_engine::fixed_to_int(var5 * var15);
                                kcls_v::um_a_97(
                                    53,
                                    var14,
                                    var9,
                                    u_ai_f.at(var13) + var7,
                                    u_ai_g.at(var13) + var8 + var16,
                                    0,
                                    false,
                                );
                            }
                        }
                    }
                }
            }
            var2 = 0;
            while var2 < 2 {
                var2 += 1;
                if var0 & 4 != 0 {
                    let mut var17: i32 = 5 + k_i_Y.get();
                    let mut var18: i32 = 0;
                    let mut var19: i32 = 0;
                    if self.is_sprite_scaled() {
                        let var20: i32 = k_ok_a.get().um_b_248(var17, if var2 == 2 { 7 } else { 6 });
                        let var21: i32 = k_ok_a.get().um_c_284(var17, if var2 == 2 { 7 } else { 6 });
                        var18 = game_engine::fixed_to_int(var20 * self.sprite_scale.get());
                        var19 = var1 + game_engine::fixed_to_int(var21 * self.sprite_scale.get());
                    } else {
                        var18 = k_ok_a.get().um_b_248(var17, if var2 == 2 { 7 } else { 6 });
                        var19 = var1 + k_ok_a.get().um_c_284(var17, if var2 == 2 { 7 } else { 6 });
                    }
                    if var18 != var3 || var19 != var4 {
                        var3 = var18;
                        var4 = var19;
                        var5 = k_i_Y.get();
                        let var22: i32 = i32::min((i32::wrapping_abs(k_i_Y.get()) << 1) + game_engine::random_range(0, 2), 9);
                        let var23: i32 = self.screen_x.get() + var18;
                        let var24: i32 = self.screen_y.get() + var19;
                        let var25: i32 = if k_i_Y.get() < 0 { 1 } else { 0 };
                        let var26: i32 = var24;
                        var17 = var23;
                        var5 = var22;
                        let graphics: Graphics = game_engine::GRAPHICS.get();
                        let sprite: Ref<animated_sprite::AnimatedSprite> = k_ok_c.get();
                        k_ok_c.get().um_a_163(graphics.clone(), var5, var17, var26, var25, 0, 0);
                    }
                }
            }
            var2 = 0;
            if !self.u_z_e.get() && !racing_game::IS_RACE_FINISHED.get() {
                while var2 < 2 {
                    var2 += 1;
                    if (self.sprite_id.get() != 47 || HOVER_LIFT.get() <= 15) && var0 & 2 != 0 {
                        let mut var29: i32 = 5 + k_i_Y.get();
                        let mut var30: i32 = 0;
                        let mut var31: i32 = 0;
                        if self.is_sprite_scaled() {
                            let var32: i32 = k_ok_a.get().um_b_248(var29, if var2 == 2 { 5 } else { 4 });
                            let var33: i32 = k_ok_a.get().um_c_284(var29, if var2 == 2 { 5 } else { 4 });
                            var30 = game_engine::fixed_to_int(var32 * self.sprite_scale.get());
                            var31 = var1 + game_engine::fixed_to_int(var33 * self.sprite_scale.get());
                        } else {
                            var30 = k_ok_a.get().um_b_248(var29, if var2 == 2 { 5 } else { 4 });
                            var31 = var1 + k_ok_a.get().um_c_284(var29, if var2 == 2 { 5 } else { 4 });
                        }
                        let var34: i32 = 8 * self.heading_angle.get() / racing_game::MAX_HEADING_ANGLE;
                        let mut var35: i32 = var30;
                        var3 = var31;
                        if self.drift_direction.get() != 0 {
                            if self.is_sprite_scaled() {
                                let var36: i32 = k_ok_a.get().um_b_248(var29, if var2 == 2 { 3 } else { 2 });
                                var29 = k_ok_a.get().um_c_284(var29, if var2 == 2 { 3 } else { 2 });
                                var35 = game_engine::fixed_to_int(var36 * self.sprite_scale.get());
                                var3 = game_engine::fixed_to_int(var29 * self.sprite_scale.get());
                            } else {
                                var35 = k_ok_a.get().um_b_248(var29, if var2 == 2 { 3 } else { 2 });
                                var3 = k_ok_a.get().um_c_284(var29, if var2 == 2 { 3 } else { 2 });
                            }
                        }
                        var4 = racing_game::SURFACE_TYPES.at(surface_type).at(0);
                        game_engine::GRAPHICS.get().set_color(var4);
                        let var37: i32 = self.screen_x.get() + var30;
                        let var38: i32 = self.screen_y.get() + var31;
                        let var39: i32 = (var37 - (device_config::SCREEN_WIDTH.get() >> 1)) * 60 / 100;
                        var29 = var37;
                        let mut var40: i32 = var38;
                        var30 = var39;
                        for var41 in -4..4 {
                            game_engine::GRAPHICS.get().draw_line(
                                var37 + var41,
                                var38,
                                var37 + var41 + var34 + var39,
                                var38 + 70,
                            );
                        }
                        if self.drift_direction.get() != 0 {
                            var29 = self.screen_x.get() + var35;
                            var40 = self.screen_y.get() + var3;
                            var30 = (var29 - (device_config::SCREEN_WIDTH.get() >> 1)) * 60 / 100;
                        }
                        if self.drift_direction.get() != 0 {
                            for var42 in -4..4 {
                                game_engine::GRAPHICS.get().draw_line(
                                    var29 + var42,
                                    var40,
                                    var29 + var42 + var34 + var30,
                                    var40 + 70,
                                );
                            }
                        }
                        var31 = racing_game::SURFACE_TYPES.at(surface_type).at(1);
                        game_engine::GRAPHICS.get().set_color(var31);
                        game_engine::GRAPHICS.get().draw_line(var37 - 4, var38, var37 - 4 + var34 + var39, var38 + 70);
                        game_engine::GRAPHICS.get().draw_line(var37 + 4, var38, var37 + 4 + var34 + var39, var38 + 70);
                        if self.drift_direction.get() != 0 {
                            game_engine::GRAPHICS.get().draw_line(var29 - 4, var40, var29 - 4 + var34 + var30, var40 + 70);
                            game_engine::GRAPHICS.get().draw_line(var29 + 4, var40, var29 + 4 + var34 + var30, var40 + 70);
                        }
                    }
                }
            }
        }
    }

    pub fn is_sprite_scaled(&self) -> bool {
        return self.sprite_scale.get() > game_engine::FIXED_ONE.get() + (game_engine::FIXED_ONE.get() >> 5)
            || self.sprite_scale.get() < game_engine::FIXED_ONE.get() - (game_engine::FIXED_ONE.get() >> 5);
    }

    pub fn init(&self, var0: i32) {
        self.k_i_U.set(0);
        self.k_os_a.set(Ref::<RaceEntity>::NULL);
        self.k_i_V.set(-1);
        self.u_i_L.set(-1);
        self.u_i_M.set(-1);
        self.last_used_item.set(-1);
        self.ring_count.set(0);
        self.is_locked_on_by_homing.set(false);
        self.is_issuing_area_attack.set(false);
        self.ai_pace_mode.set(-1);
        self.u_z_x.set(false);
        self.entity_kind.set(var0);
    }

    pub fn init_0(&self) {
        self.k_i_U.set(0);
        self.k_os_a.set(Ref::<RaceEntity>::NULL);
        self.k_i_V.set(-1);
        self.u_i_L.set(-1);
        self.u_i_M.set(-1);
        self.last_used_item.set(-1);
        self.ring_count.set(0);
        self.is_locked_on_by_homing.set(false);
        self.is_issuing_area_attack.set(false);
        self.ai_pace_mode.set(-1);
        self.u_z_x.set(false);
        self.entity_kind.set(-1);
    }

    pub fn get_top_speed(&self) -> i32 {
        return self.gear_top_speeds.at(self.gear_top_speeds.len() - 1) * racing_game::ENGINE_CLASS_PERCENT.get() / 100;
    }

    pub fn init_as_ai_racer(&self, mut var0: i32) {
        self.entity_kind.set(1);
        racing_game::apply_driver_stats(self.k_i_aq.get(), self.clone());
        self.is_active.set(true);
        var0 %= 5;
        self.k_i_ar.set(racing_game::AI_SKILL_TABLE.at(var0 * 7 + 1));
        self.k_i_as.set(racing_game::AI_SKILL_TABLE.at(var0 * 7 + 2));
        self.k_i_at.set(racing_game::AI_SKILL_TABLE.at(var0 * 7 + 3));
    }

    pub fn um_a_89(&self, mut var0: i32, mut var1: i32, mut var2: i32, mut var3: i32, mut var4: i32) {
        let var5: bool = false;
        var4 = var4;
        var3 = var3;
        var2 = var2;
        var1 = var1;
        var0 = var0;
        let var6: Ref<RaceEntity> = self.clone();
        self.u_i_bB.set(-1);
        var6.u_z_x.set(false);
        racing_game::u_i_T.set(racing_game::ROAD_HALF_WIDTH.get() - racing_game::LANE_WIDTH.get());
        racing_game::u_i_S.set(-racing_game::ROAD_HALF_WIDTH.get() + racing_game::LANE_WIDTH.get());
        var6.u_z_d.set(false);
        var6.k_z_q.set(false);
        var6.k_i_aQ.set(0);
        var6.u_z_e.set(false);
        var6.u_z_f.set(false);
        var6.u_i_K.set(-1);
        var6.boost_timer.set(0);
        var6.item_roulette_timer.set(0);
        var6.u_i_L.set(-1);
        var6.u_i_M.set(-1);
        var6.last_used_item.set(-1);
        var6.u_i_N.set(-1);
        var6.u_i_O.set(0);
        var6.power_state_timer.set(0);
        var6.power_state.set(0);
        var6.k_i_S.set(0);
        var6.k_i_T.set(0);
        var6.ring_count.set(0);
        var6.u_z_k.set(false);
        var6.u_i_at.set(0);
        k_i_Y.set(0);
        var6.heading_angle.set(0);
        var6.body_angle.set(0);
        var6.lateral_position.set(var3);
        var6.previous_lateral_position.set(var6.lateral_position.get());
        var6.lateral_bump.set(0);
        var6.lap.set(var0);
        var6.segment_index.set(var1);
        var6.segment_progress.set(var2);
        var6.move_along_track(var6.segment_index.get(), var4, true, false);
        var6.heading_angle.set(0);
        var6.body_angle.set(0);
        var6.previous_lap.set(var6.lap.get());
        var6.previous_segment_progress.set(var6.segment_progress.get());
        var6.previous_segment_index.set(var6.segment_index.get());
        var6.height_above_ground.set(0);
        var6.k_i_P.set(0);
        var6.k_i_O.set(0);
        var6.speed.set(0);
        var6.previous_speed.set(0);
        SPEED_DELTA.set(0);
        var6.last_decel_step.set(0);
        var6.distance_this_frame.set(0);
        var6.throttle_mode.set(2);
        var6.target_speed.set(var6.get_top_speed());
        HOVER_LIFT.set(0);
        var6.current_gear.set(1);
        PREVIOUS_GEAR.set(1);
        var6.k_z_i.set(false);
        var6.k_z_j.set(false);
        var6.k_i_S.set(0);
        var6.drift_direction.set(0);
        var6.is_drift_entering.set(false);
        var6.is_drift_end_requested.set(false);
        var6.is_drift_recovering.set(false);
        if var6.entity_kind.get() == 0 {
            u_i_aU.set(0);
            u_i_F.set(0);
        }
        var6.k_i_Q.set(0);
        var6.is_active.set(true);
        var6.maybe_is_on_second_branch.set(false);
        if racing_game::SELECTED_EVENT_CATEGORY.get() == 6 {
            var6.is_active.set(false);
        }
        game_engine::random_range(0, 2);
        var6.k_i_aM.set(0);
        var6.k_i_aM.set(racing_game::find_mini_map_point(var6.segment_index.get(), var6.k_i_aM.get()));
        var6.is_drift_sparks_active.set(false);
        if !u_op_a.get().is_null() {
            u_op_a.get().um_a_63();
        }
        if !var6.u_op_b.get().is_null() {
            var6.u_op_b.get().um_a_63();
            var6.u_op_b.get().um_c_277();
        }
        if !var6.u_ob_a.get().is_null() {
            var6.u_ob_a.get().um_a_63();
        }
        if !var6.u_ob_a.get().is_null() {
            var6.u_op_e.get().um_a_63();
        }
        if !var6.u_op_d.get().is_null() {
            var6.u_op_d.get().um_a_63();
            var6.u_op_d.get().um_c_277();
        }
        if !var6.u_op_c.get().is_null() {
            var6.u_op_c.get().um_a_63();
            var6.u_op_c.get().um_c_277();
        }
        if !var6.u_op_f.get().is_null() {
            var6.u_op_f.get().um_a_63();
            var6.u_op_f.get().um_c_277();
        }
    }

    pub fn compute_surface_top_speed(&self) -> i32 {
        let mut var0: i32 = 0;
        if self.k_i_Q.get() != 0 && self.k_i_Q.get() != 3 {
            var0 = racing_game::get_road_palette_value(self.k_i_R.get(), self.segment_index.get(), 8);
        }
        var0 = self.gear_top_speeds.at(self.current_gear.get()) * (100 - var0) / 100;
        if self.k_i_Q.get() == 0 && self.current_gear.get() == self.gear_top_speeds.len() - 1 {
            let mut var1: i32 = 0;
            var0 = game_engine::fixed_to_int({
                var1 = var0 * k_i_aP.get();
                var1
            });
        }
        let top_speed: i32 = self.get_top_speed() * racing_game::SURFACE_TYPES.at(0).at(7) / 100;
        var0 = i32::min(var0, top_speed);
        if self.entity_kind.get() == 0 && self.is_slipstreaming.get() {
            var0 += var0 >> 4;
        }
        return var0;
    }

    pub fn um_c_282(&self, mut var0: i32) {
        self.update_timers(var0);
        if self.sprite_id.get() == 47 {
            if self.speed.get() >= self.target_speed.get() + (if self.entity_kind.get() == 0 { 0 } else { 1 }) {
                HOVER_LIFT.set(i32::max(HOVER_LIFT.get() - i32::max(15, self.speed.get() - self.target_speed.get() >> 12), 0));
            } else {
                HOVER_LIFT.set(i32::min(HOVER_LIFT.get() + 10, 75));
            }
        }
        if self.entity_kind.get() == 0 {
            let var1: i32 = var0;
            let var2: Ref<RaceEntity> = self.clone();
            let mut var3: i32 = var1;
            if u_i_aV.get() >= 0 && u_i_aW.assign(u_i_aW.get() + var3) > u_i_aX.get() {
                if u_z_t.get() {
                    u_i_aW.set(u_i_aW.get() - u_i_aX.get());
                } else {
                    um_c_277();
                }
            }
            let mut var4: i32 = var1;
            var3 = var2.k_i_W.get();
            if var2.k_i_W.get() > 0
                && ({
                    var3 -= var4;
                    var3
                }) <= 0
            {
                var3 = 0;
            }
            var2.k_i_W.set(var3);
            if u_i_G.get() > 0 {
                u_i_G.set(u_i_G.get() - var1);
            }
            if racing_game::IS_RACE_FINISHED.get() {
                var3 = var2.heading_angle.get() - var2.body_angle.get();
                var2.body_angle.set(var2.body_angle.get() + (var3 >> 1));
                'sw1: {
                    'case1_2: {
                        'case1_1: {
                            'case1_0: {
                                match racing_game::um_p_403(0) {
                                    0 => break 'case1_0,
                                    1 | 2 | 3 | 4 | 7 | 8 | 9 | 10 | 11 | 12 => break 'case1_1,
                                    5 | 6 => break 'case1_2,
                                    _ => break 'sw1,
                                }
                            }
                            var2.target_speed.set(var2.gear_top_speeds.at(3));
                            break 'sw1;
                        }
                        var2.target_speed.set(0);
                    }
                }
                var2.heading_angle.set(45);
                var3 = get_road_center_lateral() - var2.lateral_position.get();
                var2.heading_angle.set(var2.heading_angle.get() * var3 / racing_game::ROAD_HALF_WIDTH.get());
                var2.um_g_340(var1);
                if racing_game::um_p_403(0) != 10 {
                    racing_game::um_a_72(var1);
                    var2.update_steer_lean();
                }
                reset_dust_puffs();
                var2.update_gear();
            } else {
                var2.update_gear();
                if !var2.k_z_j.get() {
                    var2.throttle_mode.set(2);
                    var4 = var1;
                    let racer: Ref<RaceEntity> = var2.clone();
                    if !game_engine::is_key_held(1) && !game_engine::is_key_held(8) {
                        racing_game::um_a_64();
                    }
                    let mut key_held: bool =
                        game_engine::is_key_held(16) || racing_game::km_f_587() && racing_game::COUNTDOWN_TIMER_MS.get() <= 0;
                    let mut var7: i32 = if game_engine::is_key_held(3) || game_engine::is_key_held(10) || racing_game::km_b_408()
                    {
                        1
                    } else {
                        0
                    };
                    let mut var8: i32 = if game_engine::is_key_held(4) || game_engine::is_key_held(12) || racing_game::km_e_570()
                    {
                        1
                    } else {
                        0
                    };
                    if racer.k_i_W.get() > 0 || racing_game::IS_RACE_FINISHED.get() {
                        key_held = false;
                        var8 = 0;
                        var7 = 0;
                    }
                    if racer.power_state.get() == 256 {
                        let var9: i32 = var7;
                        var7 = var8;
                        var8 = var9;
                    }
                    if var7 == 0 && var8 == 0 {
                        racer.steering_smoothed.set(racing_game::um_b_251(racer.steering_smoothed.get(), 0, var4 << 2));
                        racer.steer_held_time.set(0);
                        racer.steer_input.set(0);
                    }
                    if racer.u_z_d.get() {
                        STEER_HOLD_TIME.set(0);
                    } else {
                        if (var7 != 0 || var8 != 0) && racer.speed.get() > racer_tuning::MIN_STEER_SPEED.get() {
                            if var7 != 0 {
                                racer.steer_input.set(-1);
                                if STEER_HOLD_TIME.get() <= 0 {
                                    STEER_HOLD_TIME.set(STEER_HOLD_TIME.get() - var4);
                                } else {
                                    STEER_HOLD_TIME.set(0);
                                }
                                racer.steering_smoothed.set(racing_game::um_b_251(
                                    racer.steering_smoothed.get(),
                                    -racing_game::k_i_ct.get(),
                                    var4 << 3,
                                ));
                            } else if var8 != 0 {
                                racer.steer_input.set(1);
                                if STEER_HOLD_TIME.get() >= 0 {
                                    STEER_HOLD_TIME.set(STEER_HOLD_TIME.get() + var4);
                                } else {
                                    STEER_HOLD_TIME.set(0);
                                }
                                racer.steering_smoothed.set(racing_game::um_b_251(
                                    racer.steering_smoothed.get(),
                                    racing_game::k_i_ct.get(),
                                    var4 << 3,
                                ));
                            }
                            let var10: i32 = var4;
                            let racer2: Ref<RaceEntity> = racer.clone();
                            racer.steer_held_time.set(racer.steer_held_time.get() + var10);
                            if racer2.is_on_ground()
                                && racing_game::IS_SHARP_CURVE_AHEAD.get()
                                && racer2.steer_held_time.get() > k_i_bx.get()
                                && racer2.speed.get() >= racer2.drift_min_speed.get()
                            {
                                var8 = if racing_game::SEGMENT_CURVE.at(racer2.segment_index.get()) > 0 {
                                    -1
                                } else {
                                    if racing_game::SEGMENT_CURVE.at(racer2.segment_index.get()) < 0 {
                                        1
                                    } else {
                                        0
                                    }
                                };
                                if (racer2.steer_input.get() >= 0 || var8 <= 0)
                                    && (racer2.steer_input.get() <= 0 || var8 >= 0)
                                    && var8 != 0
                                {
                                    let var12: i32 = if racer2.steer_input.get() < 0 { -1 } else { 1 };
                                    let racer3: Ref<RaceEntity> = racer2.clone();
                                    if racer2.drift_direction.get() == 0 {
                                        racer3.drift_direction.set(var12);
                                        racer3.is_drift_entering.set(true);
                                        racing_game::DRIFT_CAMERA_YAW.set(racing_game::DRIFT_CAMERA_YAW_DEFAULT);
                                        racer3.is_drift_end_requested.set(false);
                                        racer3.is_drift_recovering.set(false);
                                        k_i_bv.set(i32::wrapping_abs(racer3.heading_angle.get() - racer3.body_angle.get()));
                                        let racer4: Ref<RaceEntity> = racer3.clone();
                                        let var15: i32 = racer_tuning::DRIFT_TIME_HIGH_SPEED.get();
                                        let var16: i32 = racer_tuning::DRIFT_TIME_LOW_SPEED.get();
                                        let var17: i32 = racer_tuning::DRIFT_TIME_AT_HIGH_SPEED.get();
                                        let var18: i32 = racer_tuning::DRIFT_TIME_AT_LOW_SPEED.get();
                                        if racer4.speed.get() <= var16 {
                                            k_i_X.set(var18);
                                        } else if racer4.speed.get() >= var15 {
                                            k_i_X.set(var17);
                                        } else {
                                            k_i_X.set(var18 + (racer4.speed.get() - var16) * (var17 - var18) / (var15 - var16));
                                        }
                                        if !racing_game::IS_RACE_FINISHED.get() && racer3.power_state.get() != 32 {
                                            racing_game::um_a_109(0, 20, false, 7);
                                        }
                                    }
                                }
                            }
                        } else {
                            STEER_HOLD_TIME.set(0);
                        }
                        if game_engine::is_key_held(2) || game_engine::is_key_held(14) || racing_game::um_d_299() {
                            let mut var19: bool = false;
                            if racing_game::SELECTED_EVENT_CATEGORY.get() == 6 && racing_game::TUTORIAL_STEP.get() != 6 {
                                var19 = true;
                            }
                            let mut racer5: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
                            let var21: bool = !({
                                racer5 = get_racer_at_position(racing_game::PLAYER_RACER.get().get_rank_behind());
                                racer5.clone()
                            })
                            .is_null()
                                && racer5.is_active.get();
                            if !var19
                                && var21
                                && racer.u_i_K.get() == -1
                                && racer.u_i_N.get() == 4
                                && racer.race_position.get() != racing_game::RACERS.len() - 1
                            {
                                racing_game::PLAYER_RACER.get().u_z_e.set(true);
                                racing_game::PLAYER_RACER.get().u_z_f.set(false);
                                racing_game::MAYBE_BOOST_CAMERA_LAG.set(0);
                                racing_game::PLAYER_RACER.get().u_i_K.set(racer5.racer_id.get());
                            }
                        }
                        if (key_held || racing_game::IS_STOP_AND_GO_PENALTY_ACTIVE.get())
                            && !racing_game::PLAYER_RACER.get().u_z_e.get()
                            && racer.height_above_ground.get() <= 0
                        {
                            k_j_a.set(rt::host_now_0());
                            k_i_bw.set(k_i_bw.get() + var4);
                            if racer.throttle_mode.get() != 1 {
                                u_i_F.set(racer_tuning::BRAKE_SKID_TIME.get());
                                racer.throttle_mode.set(1);
                                if racing_game::PLAYER_RACER.get().speed.get() != 0 && racing_game::km_f_587() {
                                    racing_game::um_a_109(0, 19, false, 0);
                                }
                            }
                            if racer.speed.get() <= racing_game::MIN_PLAYER_SPEED.get() {
                                racer.is_drift_end_requested.set(true);
                            }
                        } else {
                            k_i_bw.set(0);
                            if game_engine::is_key_just_pressed(6) || racing_game::um_a_64() {
                                let var22: bool = true;
                                let current_gear2: i32 = racer.current_gear.get();
                                let racer6: Ref<RaceEntity> = racer.clone();
                                let var25: i32 =
                                    racer.gear_top_speeds.at(current_gear2) - racer6.gear_top_speeds.at(current_gear2 - 1);
                                let var26: i32 = if var22 {
                                    racer6.gear_top_speeds.at(current_gear2 - 1)
                                        + var25 * racer_tuning::GEAR_SHIFT_WINDOW_PERCENT.at(current_gear2 << 1) / 100
                                } else {
                                    racer6.gear_top_speeds.at(current_gear2 - 1)
                                        + var25 * racer_tuning::GEAR_SHIFT_WINDOW_PERCENT.at((current_gear2 << 1) + 1) / 100
                                };
                                if racer.u_i_at.get() == 0 && racer.power_state.get() != 32 {
                                    racer.u_i_at.set(5);
                                }
                                if racer.speed.get() >= var26 && racer.current_gear.get() < racer.gear_top_speeds.len() - 1 {
                                    racer.current_gear.inc();
                                }
                            }
                        }
                    }
                    if racing_game::START_BOOST_CHARGE.get() > 0
                        && racing_game::START_BOOST_CHARGE.assign(racing_game::START_BOOST_CHARGE.get() - var4) < 0
                    {
                        racing_game::START_BOOST_CHARGE.set(0);
                    }
                    if var2.is_on_ground() {
                        match var2.throttle_mode.get() {
                            0 | 3 => {
                                var2.target_speed.set(0);
                            }
                            1 => {
                                var2.target_speed.set(0);
                            }
                            2 | 4 => {
                                var2.target_speed.set(var2.compute_surface_top_speed());
                                if var2.drift_direction.get() != 0 && var2.target_speed.get() < var2.speed.get() {
                                    var2.target_speed.set(var2.speed.get());
                                }
                            }
                            _ => {}
                        }
                    } else {
                        var2.target_speed.set(var2.speed.get());
                    }
                } else {
                    var2.target_speed.set(0);
                }
                var4 = var1;
                let racer7: Ref<RaceEntity> = var2.clone();
                let mut var28: i32 = var4;
                let racer8: Ref<RaceEntity> = var2.clone();
                let mut var30: i32 = racing_game::SURFACE_TYPES
                    .at(racing_game::SEGMENT_ROADSIDE_IMAGE.at((racer8.segment_index.get() << 1) + 1) as i32)
                    .at(8);
                if racer8.k_i_Q.get() != 0 && racer8.k_i_Q.get() != 3 {
                    var30 = racing_game::get_road_palette_value(racer8.k_i_R.get(), racer8.segment_index.get(), 5);
                }
                let mut var31: i32 =
                    game_engine::fixed_multiply(racer8.base_steering_rate.get() * (100 - var30) / 100 << 1, var28) >> 1;
                if racer7.drift_direction.get() != 0 {
                    var31 <<= 1;
                }
                let mut var32: i32 = racer7.steer_input.get() * var31;
                if k_i_bA.get() != 1 && k_i_bA.get() != -1 {
                    if i32::wrapping_abs(k_i_by.get()) == 1 {
                        k_i_by.set(0);
                    } else {
                        k_i_by.set(k_i_by.get() >> 1);
                    }
                    k_i_bA.set(-3);
                    k_z_z.set(false);
                } else {
                    var28 = racer7.speed.get();
                    let var33: i32 = var32;
                    let var34: i32 = racing_game::MIN_PLAYER_SPEED.get();
                    let var35: i32 = racing_game::STEER_GAIN_MID_SPEED.get();
                    let var36: i32 = racing_game::STEER_GAIN_HIGH_SPEED.get();
                    let var37: i32 = racing_game::STEERING_ASSIST_GAIN.get();
                    var30 = racing_game::STEERING_ASSIST_GAIN.get();
                    if var28 < var34 {
                        var30 = var37;
                    } else if var28 < var35 {
                        var30 = lerp_by_range(var28, var34, var35, var37, var37);
                    } else if var28 >= var36 {
                        var30 = var30;
                    } else {
                        var30 = lerp_by_range(var28, var35, var36, var37, var30);
                    }
                    k_i_by.set(game_engine::fixed_to_int(var33 * var30));
                    if i32::wrapping_abs(k_i_bA.get()) == 1 {
                        if racer7.steer_input.get() != k_i_bA.get() {
                            k_i_by.set(0);
                            k_i_bA.set(-2);
                        }
                    } else if k_i_bA.get() != -2 {
                        k_i_bA.set(racer7.steer_input.get());
                    }
                    k_z_z.set(true);
                }
                if k_i_bz.get() != k_i_by.get() {
                    k_i_bz.set(k_i_by.get());
                }
                'label779: {
                    if racer7.drift_direction.get() == 0 {
                        let mut var38: i32 = 0;
                        u_i_bC.set(game_engine::FIXED_ONE.get());
                        u_i_bD.set(game_engine::FIXED_ONE.get());
                        u_i_bE.set(game_engine::FIXED_ONE.get());
                        if var32 == 0 || racer7.speed.get() == 0 {
                            var38 = racer7.heading_angle.get() - racer7.body_angle.get();
                            racer7.um_b_250(racer7.body_angle.get() + (var38 >> 1), racing_game::MAX_HEADING_ANGLE);
                            break 'label779;
                        }
                        var38 = racer7.speed.get();
                        let var39: i32 = var32;
                        var30 = racing_game::MIN_PLAYER_SPEED.get();
                        let var40: i32 = racing_game::STEER_GAIN_MID_SPEED.get();
                        let var41: i32 = racing_game::STEER_GAIN_HIGH_SPEED.get();
                        let var42: i32 = racing_game::STEERING_GAIN.get();
                        let var43: i32 = racing_game::STEERING_GAIN.get();
                        if var38 < var30 {
                            var4 = var42;
                        } else if var38 < var40 {
                            var4 = lerp_by_range(var38, var30, var40, var42, var42);
                        } else if var38 >= var41 {
                            var4 = var43;
                        } else {
                            var4 = lerp_by_range(var38, var40, var41, var42, var43);
                        }
                        var32 = game_engine::fixed_to_int(var39 * var4);
                        if racer7.steer_input.get() == k_i_bA.get() {
                            var32 += k_i_bz.get();
                        }
                        racer7.um_a_79(racer7.heading_angle.get() + var32, racing_game::MAX_HEADING_ANGLE);
                        racer7.um_b_250(racer7.body_angle.get() + var32, racing_game::MAX_HEADING_ANGLE);
                    } else {
                        k_i_X.set(k_i_X.get() - var4);
                        var28 = (racer7.segment_index.get() + 3) % racing_game::SEGMENT_COUNT.get();
                        var30 = (racer7.segment_index.get() + 4) % racing_game::SEGMENT_COUNT.get();
                        let mut var44: i32 = (racer7.segment_index.get() + 5) % racing_game::SEGMENT_COUNT.get();
                        let mut var45: i32 = ({
                            var4 = racing_game::SEGMENT_CURVE.at(var28);
                            var4
                        }) * 360
                            >> device_config::ANGLE_SHIFT;
                        let var46: i32 = ({
                            var4 = racing_game::SEGMENT_CURVE.at(var30);
                            var4
                        }) * 360
                            >> device_config::ANGLE_SHIFT;
                        let var47: i32 = ({
                            var4 = racing_game::SEGMENT_CURVE.at(var44);
                            var4
                        }) * 360
                            >> device_config::ANGLE_SHIFT;
                        if i32::wrapping_abs(var45) < 2 && i32::wrapping_abs(var46) < 2 && i32::wrapping_abs(var47) < 2 {
                            racer7.boost_timer.set(4096);
                            racer7.is_drift_end_requested.set(true);
                        }
                        if var32 != 0 {
                            let mut var48: i32 = 0;
                            if (racer7.drift_direction.get() != -1 || var32 >= 0)
                                && (racer7.drift_direction.get() != 1 || var32 <= 0)
                            {
                                var48 = racer_tuning::DRIFT_SLIP_GAIN_NEUTRAL_OR_COUNTER.get();
                            } else {
                                var48 = racer_tuning::DRIFT_SLIP_GAIN_STEER_INTO.get();
                            }
                            if racer7.drift_direction.get() == -1 {
                                var48 = -var48;
                            }
                            var28 = game_engine::fixed_to_int(var32 * var48);
                            k_i_bv.set(k_i_bv.get() + var28);
                            let var49: i32 = racer_tuning::DRIFT_STEER_GAIN_LOW_SPEED_KMH.get();
                            let var50: i32 = racer_tuning::DRIFT_STEER_GAIN_HIGH_SPEED_KMH.get();
                            let var51: i32 = racer_tuning::DRIFT_STEER_GAIN_AT_HIGH_SPEED.get();
                            let var52: i32 = racer_tuning::DRIFT_STEER_GAIN_AT_LOW_SPEED.get();
                            var45 = lerp_by_range(racer7.speed.get(), var49, var50, var52, var51);
                            var32 = game_engine::fixed_to_int(var32 * var45);
                            racer7.heading_angle.set(racer7.heading_angle.get() + var32);
                            if i32::wrapping_abs(racer7.heading_angle.get()) > racing_game::MAX_HEADING_ANGLE {
                                var4 = racer7.heading_angle.get() - racer7.body_angle.get();
                                racer7.heading_angle.set(if racer7.heading_angle.get() > 0 {
                                    racing_game::MAX_HEADING_ANGLE
                                } else {
                                    -142
                                });
                                racer7.body_angle.set(racer7.heading_angle.get() - var4);
                            }
                        }
                        var4 = 28;
                        var32 = 341;
                        let var53: i32 = game_engine::FIXED_ONE.get() / 10;
                        var28 = game_engine::FIXED_ONE.get() / 2;
                        let var54: i32 = lerp_by_range(k_i_bv.get(), var4, var32, var53, var28);
                        let var55: i32 = racer_tuning::SLIP_SPEED_RANGE_LOW.get();
                        let var56: i32 = racer_tuning::SLIP_SPEED_RANGE_HIGH.get();
                        let var57: i32 = racer_tuning::SLIP_SPEED_RANGE_LOW.get();
                        var45 = racer_tuning::SLIP_SPEED_RANGE_HIGH.get();
                        if racer7.is_drift_entering.get() {
                            var4 = 0;
                            var44 = game_engine::fixed_to_int(var31 * racer_tuning::DRIFT_ENTRY_YAW_GAIN_AT_HIGH_SPEED.get());
                            var32 = var31;
                            var31 = var31 * 7 / 5;
                        } else {
                            var4 = -var31 / 5;
                            var44 = -var31 / 10;
                            var32 = game_engine::fixed_to_int(var31 * racer_tuning::DRIFT_YAW_GAIN_AT_HIGH_SPEED.get());
                            var31 = game_engine::fixed_to_int(var31 * racer_tuning::DRIFT_YAW_GAIN_AT_LOW_SPEED.get());
                        }
                        let var58: i32 = lerp_by_range(racer7.speed.get(), var55, var56, var4, var44);
                        k_i_bv.set(k_i_bv.get() + var58);
                        let var59: i32 =
                            game_engine::fixed_to_int(lerp_by_range(racer7.speed.get(), var57, var45, var31, var32) * var54);
                        if racer7.drift_direction.get() == -1 {
                            racer7.heading_angle.set(racer7.heading_angle.get() - var59);
                        } else {
                            racer7.heading_angle.set(racer7.heading_angle.get() + var59);
                        }
                        if racer7.is_drift_entering.get() && var58 == 0 {
                            racer7.is_drift_entering.set(false);
                        }
                        var4 = racer_tuning::MAX_DRIFT_SLIP_ANGLE;
                        if k_i_bv.get() <= 0 {
                            k_i_bv.set(0);
                            racer7.boost_timer.set(4096);
                        } else if k_i_bv.get() > var4 {
                            k_i_bv.set(var4);
                            racer7.is_drift_entering.set(false);
                        }
                        if racer7.drift_direction.get() == -1 {
                            racer7.body_angle.set(racer7.heading_angle.get() - k_i_bv.get());
                        } else {
                            racer7.body_angle.set(racer7.heading_angle.get() + k_i_bv.get());
                        }
                    }
                    var28 = racer7.body_angle.get() - racer7.heading_angle.get();
                    if i32::wrapping_abs(racer7.heading_angle.get()) > racing_game::MAX_HEADING_ANGLE {
                        racer7.heading_angle.set(if racer7.heading_angle.get() > 0 {
                            racing_game::MAX_HEADING_ANGLE
                        } else {
                            -142
                        });
                        racer7.body_angle.set(racer7.heading_angle.get() + var28);
                    }
                }
                var2.um_g_340(var1);
                if var2.k_z_h.get() {
                    var2.k_i_W.set(racer_tuning::LANDING_CONTROL_LOCK_TIME.get());
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_HEAVY.get(), 0, 2, 1);
                }
                if u_i_F.get() > 0 {
                    u_i_F.set(u_i_F.get() - var1);
                }
                if var2.drift_direction.get() != 0 && (var2.is_drift_end_requested.get() || var2.k_z_j.get()) {
                    racing_game::POST_DRIFT_LEAN_DIRECTION.set(var2.drift_direction.get());
                    var2.drift_direction.set(0);
                    var2.is_drift_entering.set(false);
                    var2.is_drift_end_requested.set(false);
                    var2.is_drift_recovering.set(true);
                    racing_game::POST_DRIFT_LEAN_FRAME.set(0);
                    var2.steer_held_time.set(0);
                }
                if var2.is_drift_recovering.get() {
                    racing_game::POST_DRIFT_LEAN_FRAME.inc();
                    var2.body_angle.set(
                        var2.body_angle.get()
                            + (racing_game::SEGMENT_CURVE.at(var2.segment_index.get()) - var2.body_angle.get() >> 2),
                    );
                    var2.heading_angle.set(
                        var2.heading_angle.get()
                            + (racing_game::SEGMENT_CURVE.at(var2.segment_index.get()) - var2.heading_angle.get() >> 2),
                    );
                    var2.target_speed.set(var2.target_speed.get() + 10);
                    var2.speed.set(var2.target_speed.get());
                    if racing_game::POST_DRIFT_LEAN_FRAME.get() > 16 {
                        var2.body_angle.set(var2.heading_angle.assign(racing_game::SEGMENT_CURVE.at(var2.segment_index.get())));
                        if k_i_Y.get() == 0 {
                            var2.is_drift_recovering.set(false);
                        }
                    }
                }
                var2.update_dust_emission(var1);
                if var2.k_i_Q.get() != 0 && var2.k_i_Q.get() != 3 && racing_game::u_i_aG.get() <= 0 && var2.speed.get() > 0 {
                    let racer9: Ref<RaceEntity> = var2.clone();
                    var4 = 0;
                    if racer9.k_i_Q.get() != 0 && racer9.k_i_Q.get() != 3 {
                        var4 = racing_game::get_road_palette_value(racer9.k_i_R.get(), racer9.segment_index.get(), 11);
                    }
                    if var4 != 0 {
                        racing_game::um_a_85(racing_game::SHAKE_DURATION_LIGHT.get(), 0, 1, 1);
                    }
                }
            }
            if !racing_game::IS_RACE_FINISHED.get()
                && self.segment_index.get() != self.previous_segment_index.get()
                && ({
                    var0 = racing_game::um_a_77_2(self.segment_index.get(), self.lap.get());
                    var0
                }) >= 0
            {
                racing_game::record_checkpoint_time(var0, racing_game::u_ai_s.at(self.racer_id.get()), true);
            }
            LAST_KNOWN_SEGMENT.set(self.segment_index.get());
            LAST_KNOWN_LATERAL.set(self.lateral_position.get());
            LAST_KNOWN_PROGRESS.set(self.segment_progress.get());
            SPEED_DELTA.set(self.speed.get() - self.previous_speed.get());
        } else if self.entity_kind.get() == 1 {
            let mut var61: i32 = var0;
            let var62: Ref<RaceEntity> = self.clone();
            if self.is_active.get() {
                if racing_game::SELECTED_EVENT_CATEGORY.get() == 6 && racing_game::TUTORIAL_STEP.get() > 6 {
                    if racing_game::PLAYER_RACER.get().u_z_e.get() {
                        racing_game::PLAYER_RACER.get().u_i_J.set(0x64000);
                        racing_game::PLAYER_RACER.get().u_z_e.set(false);
                    }
                    var62.is_active.set(false);
                } else {
                    if (racing_game::PLAYER_RACER.get().u_z_e.get()
                        || racing_game::SELECTED_EVENT_CATEGORY.get() == 6 && racing_game::TUTORIAL_STEP.get() == 6)
                        && var62.racer_id.get() == racing_game::PLAYER_RACER.get().u_i_K.get()
                    {
                        var62.previous_segment_index.set(var62.segment_index.assign(
                            (racing_game::SEGMENT_COUNT.get() + racing_game::PLAYER_RACER.get().segment_index.get() - 3)
                                % racing_game::SEGMENT_COUNT.get(),
                        ));
                        var62.speed.set(racing_game::PLAYER_RACER.get().speed.get());
                        if racing_game::PLAYER_RACER.get().segment_index.get() - 3 >= 0 {
                            var62.previous_lap.set(var62.lap.assign(racing_game::PLAYER_RACER.get().lap.get()));
                        }
                        var62.segment_progress.set(racing_game::PLAYER_RACER.get().segment_progress.get() + 512);
                        var62.lateral_position.set(0);
                    }
                    if racing_game::SELECTED_EVENT_CATEGORY.get() == 6
                        && racing_game::TUTORIAL_STEP.get() >= 4
                        && !racing_game::PLAYER_RACER.get().u_z_e.get()
                    {
                        var62
                            .segment_index
                            .set((racing_game::PLAYER_RACER.get().segment_index.get() + 6) % racing_game::SEGMENT_COUNT.get());
                        var62.segment_progress.set(racing_game::PLAYER_RACER.get().segment_progress.get());
                        var62.lateral_position.set(racing_game::PLAYER_RACER.get().lateral_position.get());
                    }
                    if var62.u_z_d.get() {
                        var62.u_i_aS.inc();
                        if var62.u_i_aS.get() == 20 {
                            let mut segment_index2: i32 = var62.segment_index.get();
                            while racing_game::SEGMENT_ROADSIDE_IMAGE.at((pre_inc(&mut segment_index2) << 1) + 1) as i32 == 6 {}
                            var62.segment_index.set(segment_index2);
                            var62.speed.set(0);
                            var62.target_speed.set(0);
                            var62.heading_angle.set(0);
                            var62.lateral_position.set(var62.k_i_aQ.get());
                            let var64: i32 = 1;
                            var62.ai_pace_mode.set(var64);
                            var62.u_z_d.set(false);
                            var62.um_j_363();
                            var62.k_z_q.set(true);
                        }
                    }
                    if racing_game::IS_RACE_FINISHED.get() {
                        var62.speed.set(var62.target_speed.assign(racing_game::PLAYER_RACER.get().speed.get()));
                        var62.um_g_340(var61);
                    } else if var62.k_z_j.get() {
                        var62.um_g_340(var61);
                    } else {
                        while var62.current_gear.get() < var62.gear_top_speeds.len() - 1
                            && var62.speed.get() >= var62.gear_top_speeds.at(var62.current_gear.get())
                        {
                            var62.current_gear.inc();
                        }
                        while var62.current_gear.get() > 1
                            && var62.speed.get() < var62.gear_top_speeds.at(var62.current_gear.get() - 1)
                        {
                            var62.current_gear.dec();
                        }
                        let mut var65: i32 = var62.compute_surface_top_speed();
                        var62.target_speed.set(var62.k_i_ar.get() * var65 / 100);
                        let mut racer10: Ref<RaceEntity> = var62.clone();
                        if var62.is_active.get()
                            && !racer10.k_z_j.get()
                            && !racer10.k_z_q.get()
                            && !racer10.u_z_d.get()
                            && racer10.k_i_T.get() != 16384
                            && racer10.height_above_ground.get() <= 0
                            && racer10.u_i_at.get() == 0
                        {
                            if racer10.k_i_V.get() != -1 {
                                racer10.target_speed.set(racer10.speed.get());
                            }
                            let player_racer: Ref<RaceEntity> = racing_game::PLAYER_RACER.get();
                            let racers: Arr<Ref<RaceEntity>> = racing_game::RACERS.get();
                            if !player_racer.u_z_e.get() {
                                let top_speed: i32 = player_racer.get_top_speed();
                                let top_speed2: i32 = player_racer.get_top_speed();
                                let mut speed2: i32 = player_racer.speed.get();
                                if player_racer.speed.get() > top_speed {
                                    speed2 = top_speed;
                                }
                                let var72: i32 = racer10.um_a_180(player_racer.clone());
                                let mut var73: i32 =
                                    game_engine::FIXED_ONE.get() * (racers.len() - racer10.race_position.get()) / racers.len();
                                speed2 = racing_game::um_b_251((speed2 << 1) / 3, speed2, var73);
                                let var74: i32 =
                                    racing_game::um_b_251(-2, 8, game_engine::FIXED_ONE.get() * racing_game::u_i_aD.get() / 100);
                                let mut var75: i32 = 0;
                                if player_racer.k_z_j.get() || player_racer.speed.get() > player_racer.target_speed.get() {
                                    var75 = 10;
                                }
                                let var76: i32 = racing_game::k_as_b.at(18) as i32;
                                let mut var77: i32 = 0;
                                let mut var78: i32 = 0;
                                if ({
                                    var77 = if player_racer.lap.get() - 1 < 0 {
                                        0
                                    } else {
                                        (player_racer.lap.get() - 1) * racing_game::SEGMENT_COUNT.get()
                                            + player_racer.segment_index.get()
                                    };
                                    var77
                                }) <= 20
                                {
                                    var78 = 0;
                                } else if var77 <= racing_game::TOTAL_SEGMENTS.get() / 3 {
                                    var78 = 1;
                                } else if var77 <= (racing_game::TOTAL_SEGMENTS.get() << 1) / 3 {
                                    var78 = 2;
                                } else {
                                    var78 = 3;
                                }
                                if player_racer.lap.get() - 1 < 0 {
                                    var78 = 0;
                                }
                                let mut var79: i32 = 0;
                                if var78 == 3 {
                                    var79 = 0;
                                } else if var78 == 2 {
                                    var79 = 1;
                                } else {
                                    var79 = 3;
                                }
                                if player_racer.race_position.get() <= var79 {
                                    if racer10.race_position.get() > player_racer.race_position.get() {
                                        let mut var80: i32 = 4;
                                        racer10.ai_pace_mode.set(var80);
                                        if var72 < -8192 {
                                            var80 = 3;
                                            racer10.ai_pace_mode.set(var80);
                                            if var72 < -6144
                                                && player_racer.segment_index.get() > 6
                                                && racer10.race_position.get() == player_racer.race_position.get() + 1
                                            {
                                                racer10.segment_index.set(player_racer.segment_index.get() - 4);
                                                racer10.lap.set(player_racer.lap.get());
                                            }
                                        }
                                    } else {
                                        match var76 {
                                            0 | 1 => {
                                                let var81: i32 = 2;
                                                racer10.ai_pace_mode.set(var81);
                                            }
                                            2 => {
                                                let var82: i32 = 4;
                                                racer10.ai_pace_mode.set(var82);
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                                let mut var83: bool = false;
                                if ({
                                    var83 = var72 < -1024 * racing_game::SEGMENT_COUNT.get() / 2;
                                    var83
                                }) && player_racer.segment_index.get() > 6
                                {
                                    racer10.segment_index.set(player_racer.segment_index.get() - 4);
                                    racer10.lap.set(player_racer.lap.get());
                                }
                                if var78 == 3 {
                                    'label990: {
                                        match var76 {
                                            0 => {
                                                if racer10.race_position.get() <= player_racer.race_position.get() {
                                                    let var84: i32 = 2;
                                                    racer10.ai_pace_mode.set(var84);
                                                    break 'label990;
                                                }
                                                if racer10.ai_pace_mode.get() != 3 {
                                                    break 'label990;
                                                }
                                            }
                                            1 => {
                                                if racer10.race_position.get() <= player_racer.race_position.get() {
                                                    let var85: i32 = 4;
                                                    racer10.ai_pace_mode.set(var85);
                                                    break 'label990;
                                                }
                                                if racer10.ai_pace_mode.get() != 3 {
                                                    break 'label990;
                                                }
                                            }
                                            2 => {
                                                if racer10.race_position.get() > player_racer.race_position.get() {
                                                    let var86: i32 = 3;
                                                    racer10.ai_pace_mode.set(var86);
                                                    break 'label990;
                                                }
                                            }
                                            _ => {
                                                break 'label990;
                                            }
                                        }
                                        let var87: i32 = 4;
                                        racer10.ai_pace_mode.set(var87);
                                    }
                                    if racing_game::SEGMENT_COUNT.get() - player_racer.segment_index.get() <= 50
                                        && racer10.ai_pace_mode.get() == 3
                                    {
                                        let var88: i32 = 4;
                                        racer10.ai_pace_mode.set(var88);
                                    }
                                }
                                if racer10.race_position.get() > racing_game::PLAYER_RACER.get().race_position.get()
                                    && player_racer.u_z_e.get()
                                {
                                    let var89: i32 = 2;
                                    racer10.ai_pace_mode.set(var89);
                                }
                                match racer10.ai_pace_mode.get() {
                                    1 => {
                                        var73 = racing_game::um_b_251(90, 100, var73);
                                        racer10.target_speed.set(speed2 * var73 / 100);
                                        if racer10.target_speed.get() <= top_speed2 * 20 / 100 {
                                            racer10.target_speed.set(top_speed2 * 20 / 100);
                                        }
                                        racer10.throttle_mode.set(2);
                                    }
                                    2 => {
                                        var73 = racing_game::um_b_251(85, 90, var73) + var74;
                                        racer10.target_speed.set(speed2 * (var73 - var75) / 100);
                                        if racer10.target_speed.get() < u_i_aq.get() / 2 {
                                            racer10.target_speed.set(u_i_aq.get() / 2);
                                        }
                                        racer10.throttle_mode.set(2);
                                        racer10.speed.set(racer10.target_speed.get());
                                    }
                                    3 => {
                                        if !player_racer.k_z_j.get() {
                                            if var72 > 1024 {
                                                var73 = racing_game::um_b_251(95, 100, var73) + var74;
                                                racer10.target_speed.set(speed2 * (var73 - var75) / 100);
                                            } else {
                                                var73 = racing_game::um_b_251(100, 105, var73) + var74;
                                                racer10.target_speed.set(speed2 * (var73 - var75) / 100);
                                            }
                                        } else {
                                            racer10.target_speed.set(top_speed2);
                                        }
                                        if racer10.target_speed.get() < u_i_as.get() {
                                            racer10.target_speed.set(u_i_as.get());
                                        }
                                        if racer10.target_speed.get() < top_speed2 {
                                            racer10.target_speed.set(top_speed2);
                                        }
                                        racer10.throttle_mode.set(2);
                                        racer10.speed.set(racer10.target_speed.get());
                                        if var72 > 0 || racer10.race_position.get() < player_racer.race_position.get() {
                                            let var90: i32 = 2;
                                            racer10.ai_pace_mode.set(var90);
                                            racer10.target_speed.set(racer10.target_speed.get() >> 1);
                                        }
                                    }
                                    4 => {
                                        racer10.throttle_mode.set(2);
                                        var73 = racing_game::um_b_251(95, 100, var73) + var74;
                                        racer10.target_speed.set(speed2 * (var73 - var75) / 100);
                                        if racer10.target_speed.get() < u_i_ar.get() {
                                            racer10.target_speed.set(u_i_ar.get());
                                        }
                                        if racer10.target_speed.get() > top_speed2 {
                                            racer10.target_speed.set(top_speed2);
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        var62.u_z_y.set(false);
                        let mut var91: i32 = 100;
                        racer10 = var62.clone();
                        let mut var92: i32 = 15;
                        racer10.k_i_V.set(-1);
                        let racer11: Ref<RaceEntity> = racer10.clone();
                        var91 = -1;
                        let mut var94: i32 = 5120;
                        let mut var95: i32 = 0;
                        let mut racer12: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
                        if !({
                            racer12 = get_racer_at_position(racer11.race_position.get() - 1);
                            racer12.clone()
                        })
                        .is_null()
                        {
                            let mut var97: i32 = 0;
                            let racer13: Ref<RaceEntity> = racer12.clone();
                            let racer14: Ref<RaceEntity> = racer11.clone();
                            var97 = -1;
                            'label962: {
                                if racer14.test_racer_collision(racer13.clone(), true) {
                                    if racer13.previous_lateral_position.get() >= racer13.lateral_position.get() {
                                        if racer13.previous_lateral_position.get() > racer13.lateral_position.get() {
                                            var97 = 1;
                                            break 'label962;
                                        }
                                        if racer14.lateral_position.get() > racer13.lateral_position.get() {
                                            var97 = 1;
                                            break 'label962;
                                        }
                                    }
                                    var97 = 0;
                                }
                            }
                            let var100: i32 = var97;
                            let mut var101: i32 = 0;
                            if var97 != -1
                                && ({
                                    var101 = i32::wrapping_abs(racer11.um_a_180(racer12.clone()));
                                    var101
                                }) < 5120
                                && var101 > 0
                            {
                                var91 = var100;
                                var94 = var101;
                                var95 = racer12.speed.get();
                                if racer11.entity_kind.get() == 1 && racer12.entity_kind.get() == 0 {
                                    racer11.u_z_y.set(true);
                                }
                            }
                        }
                        if var94 < 512 && racer11.speed.get() > var95 && racer12.entity_kind.get() != 0 {
                            var91 = 2;
                        }
                        let var102: i32 = var91;
                        if var91 != -1 {
                            racer10.u_i_bB.set(-1);
                            racer10.k_i_V.set(var102);
                            racer10.k_i_U.set(racer10.segment_index.get());
                            if racer10.k_i_V.get() == 0 {
                                let var103: i32 = racing_game::LANE_WIDTH.get() / 10;
                                racer10.lateral_position.set(racer10.lateral_position.get() - 25);
                                if racer10.lateral_position.get()
                                    < racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var103
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var103);
                                } else if racer10.lateral_position.get()
                                    > racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var103
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var103);
                                }
                            } else if racer10.k_i_V.get() == 1 {
                                let var104: i32 = racing_game::LANE_WIDTH.get() / 10;
                                racer10.lateral_position.set(racer10.lateral_position.get() + 25);
                                if racer10.lateral_position.get()
                                    < racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var104
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var104);
                                } else if racer10.lateral_position.get()
                                    > racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var104
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var104);
                                }
                            }
                            if racer10.u_z_y.get() {
                                racer10.speed.set(racer10.speed.get() - racing_game::kmh_to_fixed_meters_per_second(50));
                            }
                        } else {
                            if racer10.segment_index.get() < racer10.k_i_U.get() {
                                racer10.k_i_V.set(-1);
                                if racer10.k_i_U.get() == racer10.segment_index.get() + 1 {
                                    var92 = 20;
                                }
                                if racer10.k_i_V.get() == -1 {
                                    racer10.k_i_V.set(3);
                                }
                            } else if racer10.segment_index.get() > racer10.k_i_U.get() || racer10.segment_index.get() == 0 {
                                racer10.k_i_V.set(-1);
                            }
                            if racer10.k_i_V.get() == 0 {
                                let var105: i32 = racing_game::LANE_WIDTH.get() / 10;
                                racer10.lateral_position.set(racer10.lateral_position.get() - var92);
                                if racer10.lateral_position.get()
                                    < racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var105
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var105);
                                } else if racer10.lateral_position.get()
                                    > racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var105
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var105);
                                }
                            } else if racer10.k_i_V.get() == 1 {
                                let var106: i32 = racing_game::LANE_WIDTH.get() / 10;
                                racer10.lateral_position.set(racer10.lateral_position.get() + var92);
                                if racer10.lateral_position.get()
                                    < racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var106
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_left_lane_block_edge(racer10.segment_index.get()) + var106);
                                } else if racer10.lateral_position.get()
                                    > racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var106
                                {
                                    racer10
                                        .lateral_position
                                        .set(racing_game::get_right_lane_block_edge(racer10.segment_index.get()) - var106);
                                }
                            }
                            if racer10.k_i_V.get() == -1 {
                                racer10.k_i_U.set(-1);
                            }
                        }
                        var62.um_g_340(var61);
                        'label915: {
                            if !var62.k_z_q.get() {
                                if var62.u_i_bB.get() != -1 {
                                    var61 = 25 * var62.speed.get() / var62.get_top_speed() << 2;
                                    if var62.lateral_position.get() < var62.u_i_bB.get() {
                                        var62
                                            .lateral_position
                                            .set(i32::min(var62.u_i_bB.get(), var62.lateral_position.get() + var61));
                                        break 'label915;
                                    }
                                    if var62.lateral_position.get() > var62.u_i_bB.get() {
                                        var62
                                            .lateral_position
                                            .set(i32::max(var62.u_i_bB.get(), var62.lateral_position.get() - var61));
                                        break 'label915;
                                    }
                                } else {
                                    racer10 = var62.clone();
                                    if racing_game::u_z_a.get() {
                                        racer10.u_i_bB.set(-1);
                                        {
                                            let mut var107: i32 = 0;
                                            while var107 < racing_game::u_ai_d.len() {
                                                if racing_game::u_ai_d.at(var107) != -99999 {
                                                    if racing_game::u_ai_d.at(var107) != -9999 {
                                                        racer10.u_i_bB.set(racing_game::u_ai_d.at(var107));
                                                    }
                                                    racing_game::u_ai_d.put(var107, -99999);
                                                    break;
                                                }
                                                var107 += 1;
                                            }
                                        }
                                    }
                                }
                                if !var62.u_z_y.get() {
                                    if !var62.u_z_x.get()
                                        && racing_game::SEGMENT_CURVE.at(var62.segment_index.get()) != 0
                                        && racing_game::SEGMENT_CURVE.at(racing_game::previous_segment(var62.segment_index.get()))
                                            == 0
                                    {
                                        var62.u_z_x.set(game_engine::random_range(0, 100) < 10);
                                    } else if var62.u_z_x.get()
                                        && racing_game::SEGMENT_CURVE.at(var62.segment_index.get()) == 0
                                        && racing_game::SEGMENT_CURVE.at(racing_game::previous_segment(var62.segment_index.get()))
                                            != 0
                                    {
                                        var62.u_z_x.set(false);
                                    } else if var62.u_z_x.get() {
                                        var61 = 25 * var62.speed.get() / var62.get_top_speed();
                                        var65 = var62.hitbox_widths.at(5);
                                        if racing_game::SEGMENT_CURVE.at(var62.segment_index.get()) > 0 {
                                            let mut right_road_edge: i32 =
                                                racing_game::get_right_road_edge(var62.segment_index.get()) - (var65 << 1);
                                            let var109: i32 = racing_game::ROAD_HALF_WIDTH.get() - (var65 << 1);
                                            right_road_edge = if right_road_edge < var109 { right_road_edge } else { var109 };
                                            if var62.lateral_position.get() < right_road_edge {
                                                var62.lateral_position.set(var62.lateral_position.get() + (var61 << 1));
                                            }
                                        } else if racing_game::SEGMENT_CURVE.at(var62.segment_index.get()) < 0 {
                                            let mut left_road_edge: i32 =
                                                racing_game::get_left_road_edge(var62.segment_index.get()) + (var65 << 1);
                                            let var111: i32 = -racing_game::ROAD_HALF_WIDTH.get() + (var65 << 1);
                                            left_road_edge = if left_road_edge > var111 { left_road_edge } else { var111 };
                                            if var62.lateral_position.get() > left_road_edge {
                                                var62.lateral_position.set(var62.lateral_position.get() - (var61 << 1));
                                            }
                                        }
                                    }
                                    var61 = racing_game::get_left_lane_block_edge(var62.segment_index.get()) + 100;
                                    var65 = racing_game::get_right_lane_block_edge(var62.segment_index.get()) - 100;
                                    if var62.lateral_position.get() < var61 {
                                        var62.lateral_position.set(var61);
                                    }
                                    if var62.lateral_position.get() > var65 {
                                        var62.lateral_position.set(var65);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if racing_game::SELECTED_EVENT_CATEGORY.get() == 6 {
                return;
            }
            if !self.k_z_j.get() && racing_game::PLAYER_RACER.get().power_state.get() != 4 && self.power_state.get() != 4 {
                if self.test_racer_collision(racing_game::PLAYER_RACER.get(), false) {
                    if (racing_game::PLAYER_RACER.get().power_state.get() == 2048
                        || racing_game::PLAYER_RACER.get().power_state.get() == 1
                        || racing_game::PLAYER_RACER.get().power_state.get() == 32)
                        && self.power_state.get() != 1
                        && self.power_state.get() != 32
                    {
                        self.apply_hit(16384, self.speed.get(), Ref::<RaceEntity>::NULL);
                    }
                    if (self.power_state.get() == 2048 || self.power_state.get() == 1 || self.power_state.get() == 32)
                        && racing_game::PLAYER_RACER.get().power_state.get() == 2048
                        && racing_game::PLAYER_RACER.get().power_state.get() != 1
                        && racing_game::PLAYER_RACER.get().power_state.get() != 32
                    {
                        racing_game::PLAYER_RACER.get().apply_hit(
                            16384,
                            racing_game::PLAYER_RACER.get().speed.get(),
                            Ref::<RaceEntity>::NULL,
                        );
                    }
                    if racing_game::PLAYER_RACER.get().race_position.get() > self.race_position.get()
                        && racing_game::PLAYER_RACER.get().u_i_N.get() != -1
                    {
                        self.apply_hit(16384, self.speed.get(), Ref::<RaceEntity>::NULL);
                        racing_game::PLAYER_RACER.get().um_b_274(true);
                    }
                    if racing_game::PLAYER_RACER.get().race_position.get() < self.race_position.get() && self.u_i_N.get() != -1 {
                        racing_game::PLAYER_RACER.get().apply_hit(
                            16384,
                            racing_game::PLAYER_RACER.get().speed.get(),
                            Ref::<RaceEntity>::NULL,
                        );
                        self.um_b_274(true);
                    }
                }
                let mut racer15: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
                if self.race_position.get() >= 1
                    && !({
                        racer15 = racing_game::um_c_281(self.race_position.get() - 1);
                        racer15.clone()
                    })
                    .is_null()
                    && self.test_racer_collision(racer15.clone(), false)
                {
                    if racer15.u_i_N.get() != -1 {
                        if self.power_state.get() != 1 && self.power_state.get() != 32 {
                            self.apply_hit(16384, self.speed.get(), Ref::<RaceEntity>::NULL);
                        }
                        racer15.um_b_274(true);
                    }
                    if (self.power_state.get() == 1 || self.power_state.get() == 32)
                        && racer15.power_state.get() != 1
                        && racer15.power_state.get() != 32
                    {
                        racer15.apply_hit(16384, racer15.speed.get(), Ref::<RaceEntity>::NULL);
                    }
                }
            }
            if !racing_game::IS_RACE_FINISHED.get()
                && self.segment_index.get() != self.previous_segment_index.get()
                && ({
                    var0 = racing_game::um_a_77_2(self.segment_index.get(), self.lap.get());
                    var0
                }) >= 0
            {
                racing_game::record_checkpoint_time(var0, racing_game::u_ai_s.at(self.racer_id.get()), false);
            }
        }
        self.um_a_188(false);
        self.k_i_aM.set(racing_game::find_mini_map_point(self.segment_index.get(), self.k_i_aM.get()));
    }

    pub fn um_g_340(&self, mut var0: i32) {
        if self.u_z_d.get() {
            self.u_ob_a.get().um_a_72(racing_game::FRAME_DELTA_FIXED.get());
        } else if self.k_z_q.get() {
            let var1: Ref<RaceEntity> = self.clone();
            if self.k_z_q.get() {
                if var1.height_above_ground.get() < 384 {
                    var1.height_above_ground.set(var1.height_above_ground.get() + 64);
                    return;
                }
                if var1.height_above_ground.get() < 400 {
                    var1.height_above_ground.set(var1.height_above_ground.get() + 2);
                } else {
                    var1.height_above_ground.set(var1.height_above_ground.get() - 2);
                }
                if var1.lateral_position.get() < 0 {
                    var1.lateral_position.set(i32::min(var1.lateral_position.get() + 48, 0));
                    return;
                }
                if var1.lateral_position.get() > 0 {
                    var1.lateral_position.set(i32::max(var1.lateral_position.get() - 48, 0));
                    return;
                }
                var1.k_z_q.set(false);
                var1.k_i_aQ.set(var1.screen_y.get());
            }
        } else {
            self.previous_lateral_position.set(self.lateral_position.get());
            self.previous_segment_progress.set(self.segment_progress.get());
            self.previous_segment_index.set(self.segment_index.get());
            self.previous_lap.set(self.lap.get());
            self.previous_speed.set(self.speed.get());
            if var0 <= 0 {
                var0 = 1;
            }
            let mut var2: i32 = var0;
            let mut var3: Ref<RaceEntity> = self.clone();
            if self.item_roulette_timer.get() <= 0 {
                if var3.item_use_delay.get() > 0 && var3.item_use_delay.assign(var3.item_use_delay.get() - var2) <= 0 {
                    var3.item_use_delay.set(0);
                }
                var3.item_roulette_timer.set(0);
            } else {
                if var3.item_roulette_timer.get() == 8192 && var3.entity_kind.get() == 0 {
                    racing_game::um_a_109(0, 16, false, 0);
                }
                var3.item_roulette_timer.set(var3.item_roulette_timer.get() - var2);
                racing_game::um_a_181(var3.clone());
                if var3.item_roulette_timer.get() <= 0 {
                    if var3.entity_kind.get() == 0 {
                        racing_game::um_a_109(0, 17, false, 0);
                    }
                    if var3.u_i_M.get() != -1 {
                        var3.u_i_L.set(var3.u_i_M.get());
                        var3.u_i_M.set(-1);
                    } else {
                        let mut race_position2: i32 = var3.race_position.get();
                        let var5: i32 = if var3.same(&racing_game::PLAYER_RACER.get()) { 0 } else { 1 };
                        let mut var6: i32 = race_position2;
                        var2 = var5;
                        race_position2 = -1;
                        let mut var7: i32 = 0;
                        let var8: i32 = game_engine::random_range(1, 100);
                        if var6 > item_tables::ITEM_ROLL_WEIGHTS.at(var2).len() - 1 {
                            var6 = item_tables::ITEM_ROLL_WEIGHTS.at(var2).len() - 1;
                        }
                        while var7 < var8 {
                            if pre_inc(&mut race_position2) >= 9 {
                                race_position2 = 0;
                            }
                            let var9: i32 = item_tables::ITEM_ROLL_WEIGHTS.at(var2).at(var6).at(race_position2) as i32;
                            var7 += var9;
                        }
                        var3.u_i_L.set(race_position2);
                    }
                    var3.item_uses_left.set(item_tables::ITEM_PARAMS.at(var3.character_type.get()).at(var3.u_i_L.get()).at(0));
                    if var3.item_uses_left.get() > 1 {
                        var3.item_use_delay
                            .set(item_tables::ITEM_PARAMS.at(var3.character_type.get()).at(var3.u_i_L.get()).at(2));
                    }
                    if var3.power_state.get() != 32 {
                        match var3.u_i_L.get() {
                            0 | 3 | 6 => {
                                var3.um_h_349(var3.u_i_L.get());
                                var3.last_used_item.set(var3.u_i_L.get());
                                var3.last_used_item_timer.set(item_tables::LAST_ITEM_DISPLAY_TIME.get());
                            }
                            _ => {}
                        }
                    }
                } else {
                    var3.u_i_L.inc();
                    if var3.u_i_L.get() >= 9 {
                        var3.u_i_L.set(0);
                    }
                }
            }
            var3 = self.clone();
            var2 = racing_game::SURFACE_TYPES
                .at(racing_game::SEGMENT_ROADSIDE_IMAGE.at((var3.segment_index.get() << 1) + 1) as i32)
                .at(6);
            if var3.k_i_Q.get() != 0 && var3.k_i_Q.get() != 3 {
                var2 = racing_game::get_road_palette_value(var3.k_i_R.get(), var3.segment_index.get(), 10);
            }
            let mut var10: i32 = racing_game::um_j_365(var3.segment_index.get()) * 360 >> device_config::ANGLE_SHIFT;
            let mut base_deceleration2: i32 = var3.base_deceleration.get();
            if var3.throttle_mode.get() == 3 {
                base_deceleration2 = 32000;
            }
            base_deceleration2 = base_deceleration2 * (100 - var2) / 100 * (100 + (var10 << 2)) / 100;
            if var3.k_i_Q.get() == 0 || var3.k_i_Q.get() == 3 {
                let mut var12: i32 = 0;
                base_deceleration2 = game_engine::fixed_to_int({
                    var12 = base_deceleration2 * k_i_aN.get();
                    var12
                });
            }
            let mut var13: i32 = base_deceleration2;
            var3 = self.clone();
            var2 = racing_game::SURFACE_TYPES
                .at(racing_game::SEGMENT_ROADSIDE_IMAGE.at((var3.segment_index.get() << 1) + 1) as i32)
                .at(5);
            if var3.k_i_Q.get() != 0 && var3.k_i_Q.get() != 3 {
                var2 = racing_game::get_road_palette_value(var3.k_i_R.get(), var3.segment_index.get(), 9);
            }
            var10 = var3.current_gear.get();
            base_deceleration2 = var3.gear_accel_resistance.at(var10);
            let mut var14: i32 = if var10 <= 1 { 0 } else { var3.gear_top_speeds.at(var10 - 1) };
            let mut var15: i32 = var3.gear_top_speeds.at(var10);
            base_deceleration2 = var2 * base_deceleration2;
            var2 = ((var15 - var14) * 100 << 4) / base_deceleration2;
            var10 = racing_game::um_j_365(var3.segment_index.get()) * 360 >> device_config::ANGLE_SHIFT;
            var2 = var2 * (100 + (var10 << 2)) / 100;
            if var3.k_i_Q.get() == 0 || var3.k_i_Q.get() == 3 {
                let mut var16: i32 = 0;
                var2 = game_engine::fixed_to_int({
                    var16 = var2 * k_i_aO.get();
                    var16
                });
            }
            if var3.entity_kind.get() == 0 && var3.is_slipstreaming.get() {
                var2 += var2 >> 4;
            }
            if var2 == 0 {
                var2 = 1;
            }
            let mut var17: i32 = var2;
            if self.boost_timer.get() > 0 || racing_game::START_BOOST_CHARGE.get() > 0 {
                var13 <<= 2;
                var17 <<= 4;
            }
            let mut var18: i32 = 0;
            if self.entity_kind.get() == 1 {
                if self.k_z_j.get() {
                    self.target_speed.set(0);
                    self.speed.set(0);
                }
                var13 = var13 * self.k_i_as.get() / 100;
                if self.segment_index.get() < racing_game::SEGMENT_COUNT.get() >> 3 && self.lap.get() == 1 || self.lap.get() == 0
                {
                    var2 = var17 >> 1;
                    var17 += var2 - var2 * self.race_position.get() / racing_game::RACERS.len();
                }
                let var19: i32 = var17 * self.k_i_at.get() / 100;
                var18 = self.um_b_243(var19);
                if self.can_use_item() && (self.u_i_L.get() != -1 || self.u_i_N.get() != -1) && self.item_use_delay.get() == 0 {
                    self.um_c_278();
                }
            } else {
                base_deceleration2 = racing_game::um_j_365(self.segment_index.get());
                if self.boost_timer.get() <= 0 && base_deceleration2 < 0 {
                    self.boost_timer.set(1);
                }
                let mut var20: i32 = if game_engine::is_key_held(3) || game_engine::is_key_held(10) { 1 } else { 0 };
                let key_held: bool = game_engine::is_key_held(4) || game_engine::is_key_held(12);
                if base_deceleration2 > 0 || var20 != 0 || key_held && self.boost_timer.get() <= 0 {
                    let mut var22: i32 = 0;
                    var17 = ({
                        var22 = var17 << 3;
                        var22
                    }) / 10;
                    if k_z_z.get() {
                        var17 >>= 1;
                    }
                }
                let var23: i32 = self.um_b_243(var17);
                if (game_engine::is_key_held(8) || game_engine::is_key_just_pressed(1) || racing_game::um_c_278())
                    && racing_game::GAME_STATE.get() == 42
                    && self.power_state.get() != 32
                    && self.ring_count.get() > 0
                    && racing_game::SELECTED_EVENT_CATEGORY.get() != 2
                {
                    self.set_power_state(
                        2048,
                        9830 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(2).at(1) * self.ring_count.get() / 10,
                    );
                    let var24: i32 =
                        9830 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(2).at(1) * self.ring_count.get() / 10;
                    var20 = 1;
                    var20 = var24;
                    self.boost_timer.set(var20);
                    self.speed.set(self.speed.get() * 115 / 100);
                    self.target_speed.set(self.target_speed.get() * 115 / 100);
                    if self.entity_kind.get() == 0 {
                        racing_game::um_a_85(racing_game::SHAKE_DURATION_HEAVY.get(), 0, 2, 1);
                        racing_game::um_a_109(0, 14, false, 0);
                        um_a_109(0, racer_tuning::HIT_RECOVERY_TIME.get() >> 1, false, 999);
                    }
                    self.ring_count.set(0);
                }
                if racing_game::ARE_CHEATS_ENABLED.get() && game_engine::is_key_just_pressed(15) {
                    self.u_i_L.inc();
                    if self.u_i_L.get() >= 9 {
                        self.u_i_L.set(0);
                    }
                    self.item_uses_left.set(item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(0));
                    if self.item_uses_left.get() > 1 {
                        self.item_use_delay
                            .set(item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(2));
                    }
                }
                if (game_engine::is_key_just_pressed(11) || game_engine::is_key_just_pressed(5) || racing_game::um_g_338())
                    && self.can_use_item()
                {
                    self.um_c_278();
                }
                var18 = game_engine::fixed_to_int(u_i_bD.get() * var23);
                if self.target_speed.get() != 0
                    && self.steer_input.get() != 0
                    && self.boost_timer.get() <= 0
                    && self.current_gear.get() == self.gear_top_speeds.len() - 1
                    && self.speed.get()
                        >= self.gear_top_speeds.at(self.current_gear.get() - 1)
                            + (self.gear_top_speeds.at(self.current_gear.get())
                                - self.gear_top_speeds.at(self.current_gear.get() - 1)
                                >> 1)
                {
                    self.target_speed
                        .set(game_engine::fixed_to_int(self.speed.get() * racer_tuning::TOP_GEAR_STEER_SPEED_FACTOR.get()));
                    if self.target_speed.get() < self.gear_top_speeds.at(self.current_gear.get() - 1) {
                        self.target_speed.set(self.gear_top_speeds.at(self.current_gear.get() - 1) + 1);
                    }
                }
                if self.target_speed.get() <= self.speed.get() {
                    k_i_bC.set(-1);
                } else if k_i_bC.get() >= 0 && k_i_bC.assign(k_i_bC.get() + var0) > racer_tuning::UPSHIFT_WINDOW_TIME.get() {
                    k_i_bC.set(-1);
                }
            }
            if self.target_speed.get() == 0 {
                self.last_decel_step.set(-game_engine::fixed_to_int(var13 * var0));
                if k_i_bw.get() != 0 && self.entity_kind.get() == 0 {
                    if k_i_bw.get() > racer_tuning::BRAKE_RAMP_TIME.get() {
                        k_i_bw.set(racer_tuning::BRAKE_RAMP_TIME.get());
                    }
                    self.last_decel_step.set(
                        self.last_decel_step.get()
                            + game_engine::fixed_to_int(
                                self.last_decel_step.get() * racer_tuning::BRAKE_RAMP_EXTRA_DECEL.get()
                                    / racer_tuning::BRAKE_RAMP_TIME.get()
                                    * k_i_bw.get(),
                            ),
                    );
                }
                self.speed.set(self.speed.get() + self.last_decel_step.get());
                var2 = self.get_top_speed();
                if self.speed.get() > var2 {
                    self.speed.set(var2);
                }
                if self.speed.get() < 0 {
                    self.speed.set(0);
                }
            } else if self.target_speed.get() < self.speed.get() {
                self.last_decel_step.set(game_engine::fixed_to_int(var13 * var0) >> 2);
                if racing_game::SEGMENT_CURVE.at(self.segment_index.get()) != 0
                    && (self.drift_direction.get() == 0 || self.k_i_Q.get() == 2)
                {
                    if self.entity_kind.get() != 0
                        || (racing_game::SEGMENT_CURVE.at(self.segment_index.get()) <= 0 || self.steer_input.get() == 0)
                            && (racing_game::SEGMENT_CURVE.at(self.segment_index.get()) >= 0 || self.steer_input.get() == 0)
                    {
                        self.speed.set(self.speed.get() - (self.last_decel_step.get() + (self.last_decel_step.get() >> 2)));
                    } else {
                        self.speed.set(
                            self.speed.get()
                                - (self.last_decel_step.get()
                                    + (self.last_decel_step.get() >> 1)
                                    + (self.last_decel_step.get() >> 2)),
                        );
                    }
                } else {
                    self.speed.set(self.speed.get() - self.last_decel_step.get());
                }
                if self.speed.get() < self.target_speed.get() {
                    self.speed.set(self.target_speed.get());
                }
            } else {
                self.speed.set(self.speed.get() + (var0 * var18 >> 4));
                if self.speed.get() > self.target_speed.get() {
                    self.speed.set(self.target_speed.get());
                }
            }
            if self.boost_timer.get() > 0 && self.boost_timer.assign(self.boost_timer.get() - var0) < 0 {
                self.boost_timer.set(0);
            }
            if self.power_state_timer.get() > 0 && self.power_state_timer.assign(self.power_state_timer.get() - var0) <= 0 {
                self.power_state_timer.set(0);
                if self.power_state.get() == 32 || self.power_state.get() == 2048 {
                    self.speed.set(self.get_top_speed());
                    self.target_speed.set(self.speed.get());
                }
                self.power_state.set(0);
                self.u_i_aR.set(0);
            }
            var2 = self.speed.get();
            if self.entity_kind.get() == 0 {
                if self.speed.get() >= self.gear_top_speeds.at(self.gear_top_speeds.len() - 1) {
                    racing_game::um_a_85(racing_game::SHAKE_DURATION_SIDE_HIT.get(), 0, 2, 1);
                }
                if self.k_i_T.get() == 256 && self.k_z_i.get() {
                    self.lateral_position.set(self.lateral_position.get());
                    self.speed.set(0);
                }
                self.distance_this_frame.set(game_engine::fixed_to_int(distance_in_track_units(var2, var0) * u_i_bE.get()));
                var13 = racing_game::um_j_365(self.segment_index.get());
                self.advance_along_track(self.distance_this_frame.get());
                self.k_i_O.set(racing_game::um_j_365(self.segment_index.get()));
                if self.power_state.get() == 128 && SLOWDOWN_DELAY_COUNTER.pre_inc() > 30 {
                    self.set_power_state(64, 19660);
                    SLOWDOWN_DELAY_COUNTER.set(0);
                }
            } else {
                if self.power_state.get() == 64 {
                    var2 >>= 1;
                }
                var10 = self.heading_angle.get();
                self.distance_this_frame.set(distance_in_track_units(var2, var0));
                base_deceleration2 =
                    game_engine::fixed_multiply(game_engine::cos(var10 - game_engine::ANGLE_90), self.distance_this_frame.get());
                let mut var25: i32 = game_engine::fixed_to_int(
                    game_engine::cos(if var10 < 0 { var10 + game_engine::ANGLE_FULL_CIRCLE } else { var10 })
                        * self.distance_this_frame.get(),
                );
                if (self.k_i_T.get() == 256 || self.k_i_T.get() == 2048 || self.k_i_T.get() == 4096) && self.k_z_i.get() {
                    let var26: u16 = 36864;
                    let var27: i32 = 300;
                    let var28: i32 = self.k_i_S.get();
                    let var29: i32 =
                        if self.k_i_S.get() <= 18432 { var28 * 300 / 18432 } else { (var26 as i32 - var28) * 300 / 18432 };
                    let var30: i32 = 18432;
                    var13 = 0;
                    if self.k_i_T.get() == 256 {
                        var13 = var29;
                    }
                    base_deceleration2 += var13;
                    var25 = 0;
                    self.speed.set(0);
                }
                self.lateral_position.set(self.lateral_position.get() + base_deceleration2);
                var13 = racing_game::um_j_365(self.segment_index.get());
                self.advance_along_track(var25);
                self.k_i_O.set(racing_game::um_j_365(self.segment_index.get()));
            }
            if self.u_i_at.get() != 3 && self.height_above_ground.get() == 0 {
                if ({
                    var10 = self.get_surface_type(self.segment_index.get() + 1, false);
                    var10
                }) == 6
                {
                    self.u_i_at.set(2);
                } else if var10 == 5 {
                    self.u_i_at.set(1);
                }
                if var13 - self.k_i_O.get() > racer_tuning::HILL_CREST_LAUNCH_ANGLE
                    && self.distance_this_frame.get() > 0
                    && self.power_state.get() != 32
                {
                    self.u_i_at.set(4);
                }
            }
            if !self.u_z_k.get() {
                self.u_z_k.set(self.u_i_at.get() != 0);
                if self.speed.get() > 0
                    && self.entity_kind.get() == 0
                    && self.get_surface_type(self.segment_index.get(), false) == 4
                    && racing_game::u_i_aG.get() <= 0
                    && self.sprite_id.get() != 47
                {
                    racing_game::um_a_85(1000, 0, 2, 1);
                }
            }
            self.k_z_h.set(false);
            if self.height_above_ground.get() == 0 {
                if !self.u_z_d.get()
                    && self.get_surface_type(self.segment_index.get(), false) == 6
                    && self.get_surface_type(self.previous_segment_index.get(), false) != 6
                {
                    self.u_z_d.set(true);
                    self.um_j_363();
                    if self.entity_kind.get() == 0 {
                        racing_game::um_a_62();
                    }
                    self.k_i_aQ.set(
                        (if self.lateral_position.get() <= 0 {
                            -racing_game::ROAD_HALF_WIDTH.get()
                        } else {
                            racing_game::ROAD_HALF_WIDTH.get()
                        }) * 6
                            / 5,
                    );
                    self.u_i_aS.set(0);
                }
                if self.u_z_k.get() {
                    if self.entity_kind.get() == 0 && self.u_i_at.get() != 6 && racing_game::GAME_STATE.get() == 42 {
                        racing_game::um_a_109(0, 13, false, 7);
                    }
                    self.k_i_P.set(0x200000);
                    if self.u_i_at.get() == 7 {
                        self.k_i_P.set(0x400000);
                    }
                    if self.u_i_at.get() == 4 || self.u_i_at.get() == 1 {
                        self.k_i_P.set(0x300000);
                    }
                    self.height_above_ground.set(game_engine::fixed_to_int(game_engine::fixed_to_int(self.k_i_P.get()) * var0));
                    self.peak_jump_height.set(self.height_above_ground.get());
                }
            } else {
                self.height_above_ground.set(
                    self.height_above_ground.get()
                        + game_engine::fixed_to_int(game_engine::fixed_to_int(self.k_i_P.get()) * var0),
                );
                if self.height_above_ground.get() > self.peak_jump_height.get() {
                    self.peak_jump_height.set(self.height_above_ground.get());
                }
                var10 = if self.u_i_at.get() == 3 { 1800 } else { 2200 };
                if self.entity_kind.get() == 0 && self.character_type.get() == 2 && self.u_i_at.get() == 3 {
                    var10 >>= 1;
                }
                self.k_i_P.set(self.k_i_P.get() - var0 * var10);
                if self.height_above_ground.get() <= 0 {
                    if !self.u_z_d.get() && self.get_surface_type(self.segment_index.get(), false) == 6 {
                        self.u_z_d.set(true);
                        self.um_j_363();
                        if self.entity_kind.get() == 0 {
                            racing_game::um_a_62();
                        }
                        self.k_i_aQ.set(
                            (if self.lateral_position.get() <= 0 {
                                -racing_game::ROAD_HALF_WIDTH.get()
                            } else {
                                racing_game::ROAD_HALF_WIDTH.get()
                            }) * 6
                                / 5,
                        );
                        self.u_i_aS.set(0);
                    }
                    self.k_z_h.set(true);
                    self.u_z_k.set(false);
                    self.u_i_at.set(0);
                    if self.k_i_P.get() < -game_engine::FIXED_ONE.get() * 1200 && self.k_i_O.get() == 0 {
                        self.k_i_P.set(-(self.k_i_P.get() / 3));
                        self.height_above_ground.set(1);
                    } else {
                        self.k_i_P.set(0);
                        self.height_above_ground.set(0);
                    }
                }
            }
            var3 = self.clone();
            self.k_i_Q.set(0);
            base_deceleration2 = 5 + k_i_Y.get();
            var14 = 5 - k_i_Y.get();
            var15 = var3.hitbox_widths.len();
            if base_deceleration2 < 0 {
                var2 = var3.hitbox_widths.at(var15 - 1);
            } else if base_deceleration2 > var15 - 1 {
                var2 = var3.hitbox_widths.at(var15 - 1);
            } else {
                var2 = var3.hitbox_widths.at(5 + k_i_Y.get());
            }
            var2 = var3.lateral_position.get() - var2;
            if var14 < 0 {
                var10 = var3.hitbox_widths.at(var15 - 1);
            } else if var14 > var15 - 1 {
                var10 = var3.hitbox_widths.at(var15 - 1);
            } else {
                var10 = var3.hitbox_widths.at(5 - k_i_Y.get());
            }
            var10 = var3.lateral_position.get() + var10;
            base_deceleration2 = racing_game::get_left_lane_block_edge(var3.segment_index.get());
            'label461: {
                if var2 < base_deceleration2 {
                    var3.k_i_R.set(1);
                    if racing_game::k_ab_k.at(var3.segment_index.get()) as i32 & 2 != 0 {
                        if var10 < base_deceleration2 - racing_game::k_i_dU.get() {
                            var3.k_i_Q.set(2);
                            break 'label461;
                        }
                        if var2 >= base_deceleration2 - racing_game::k_i_dU.get() {
                            var3.k_i_Q.set(3);
                            break 'label461;
                        }
                    } else if var10 < base_deceleration2 {
                        var3.k_i_Q.set(2);
                        break 'label461;
                    }
                    var3.k_i_Q.set(1);
                }
            }
            base_deceleration2 = racing_game::get_right_lane_block_edge(var3.segment_index.get());
            'label452: {
                if var10 > base_deceleration2 {
                    var3.k_i_R.set(2);
                    if racing_game::k_ab_k.at(var3.segment_index.get()) as i32 & 1 != 0 {
                        if var2 > base_deceleration2 + racing_game::k_i_dU.get() {
                            var3.k_i_Q.set(2);
                            break 'label452;
                        }
                        if var10 <= base_deceleration2 + racing_game::k_i_dU.get() {
                            var3.k_i_Q.set(3);
                            break 'label452;
                        }
                    } else if var2 > base_deceleration2 {
                        var3.k_i_Q.set(2);
                        break 'label452;
                    }
                    var3.k_i_Q.set(1);
                }
            }
            if self.entity_kind.get() == 0 && IS_ITEM_BOX_EFFECT_ACTIVE.get() {
                race_effects::k_ob_b.get().um_a_72(var0);
                if race_effects::k_ob_b.get().is_stopped.get() {
                    race_effects::k_ob_b.get().um_b_241();
                    IS_ITEM_BOX_EFFECT_ACTIVE.set(false);
                }
            }
            if self.entity_kind.get() == 0 && IS_RING_EFFECT_ACTIVE.get() {
                race_effects::k_ob_e.get().um_a_72(var0);
                if race_effects::k_ob_e.get().is_stopped.get() {
                    race_effects::k_ob_e.get().um_b_241();
                    IS_RING_EFFECT_ACTIVE.set(false);
                }
            }
            if self.entity_kind.get() == 0 && IS_CRASH_EFFECT_ACTIVE.get() && !racing_game::u_aop_a.get().is_null() {
                racing_game::u_aop_a.at(0).um_a_72(var0);
                racing_game::u_aop_a.at(1).um_a_72(var0);
                racing_game::u_aop_a.at(2).um_a_72(var0);
                racing_game::u_aop_a.at(3).um_a_72(var0);
                racing_game::u_aop_a.at(4).um_a_72(var0);
                if racing_game::u_aop_a.at(4).is_stopped.get() {
                    IS_CRASH_EFFECT_ACTIVE.set(false);
                }
            }
        }
    }

    pub fn um_h_349(&self, var0: i32) {
        'case1_3: {
            'case1_2: {
                'case1_1: {
                    'case1_0: {
                        match var0 {
                            0 => break 'case1_0,
                            3 => break 'case1_1,
                            6 => break 'case1_3,
                            _ => break 'case1_2,
                        }
                    }
                    self.u_i_N.set(3);
                    self.u_i_O.set(self.item_uses_left.get());
                    self.item_uses_left.set(0);
                    self.item_use_delay.set(16384);
                    return;
                }
                self.u_i_N.set(4);
                self.u_i_O.set(self.item_uses_left.get());
                self.item_uses_left.set(0);
                self.item_use_delay.set(16384);
            }
            return;
        }
        self.u_i_N.set(5);
        self.u_i_O.set(self.item_uses_left.get());
        self.item_uses_left.set(0);
        self.item_use_delay.set(16384);
    }

    pub fn can_use_item(&self) -> bool {
        if self.u_i_at.get() != 0 {
            return false;
        } else if self.power_state.get() == 32 {
            return false;
        } else {
            return if self.u_z_d.get() { false } else { !racing_game::IS_RACE_FINISHED.get() };
        }
        unreachable!()
    }

    pub fn um_j_363(&self) {
        self.km_g_599();
        self.power_state.set(0);
        self.um_b_274(false);
    }

    pub fn um_c_278(&self) -> bool {
        let var0: Ref<RaceEntity> = self.clone();
        let mut var1: i32 = 0;
        match var0.u_i_N.get() {
            3 => {
                spawn_projectile(0, var0.clone(), 0, false);
                var1 = 1;
            }
            4 => {
                if racing_game::SELECTED_EVENT_CATEGORY.get() != 6
                    || racing_game::TUTORIAL_STEP.get() != 6 && racing_game::TUTORIAL_STEP.get() != 4
                {
                    spawn_projectile(3, var0.clone(), 0, false);
                    var1 = 1;
                }
            }
            5 => {
                spawn_projectile(6, var0.clone(), 0, false);
                var1 = 1;
            }
            _ => {}
        }
        if var1 != 0 {
            var0.um_b_274(false);
            if var0.entity_kind.get() == 0 {
                racing_game::um_a_109(0, 18, false, 0);
            }
        }
        if var1 != 0 {
            return true;
        }
        if self.item_roulette_timer.get() > 0 {
            self.item_roulette_timer.set(50);
            return false;
        }
        if self.item_uses_left.get() <= 0 {
            return false;
        }
        if self.entity_kind.get() == 0
            && self.u_i_L.get() != 4
            && self.u_i_L.get() != 1
            && self.u_i_L.get() != 2
            && self.u_i_L.get() != 8
        {
            racing_game::um_a_109(0, 18, false, 0);
        }
        'sw2: {
            'case2_8: {
                'case2_7: {
                    'case2_6: {
                        'case2_5: {
                            'case2_4: {
                                'case2_3: {
                                    'case2_2: {
                                        'case2_1: {
                                            'case2_0: {
                                                match self.u_i_L.get() {
                                                    0 | 3 | 6 => break 'case2_0,
                                                    1 => break 'case2_1,
                                                    2 => break 'case2_2,
                                                    4 => break 'case2_3,
                                                    5 => break 'case2_4,
                                                    7 => break 'case2_5,
                                                    8 => break 'case2_6,
                                                    13 => break 'case2_8,
                                                    _ => break 'case2_7,
                                                }
                                            }
                                            self.um_h_349(self.u_i_L.get());
                                            break 'sw2;
                                        }
                                        if self.entity_kind.get() == 0 && !racing_game::IS_RACE_FINISHED.get() {
                                            racing_game::um_a_109(0, 23, false, 0);
                                        }
                                        self.set_power_state(
                                            1,
                                            18432
                                                * item_tables::ITEM_PARAMS
                                                    .at(self.character_type.get())
                                                    .at(self.u_i_L.get())
                                                    .at(1),
                                        );
                                        break 'sw2;
                                    }
                                    if self.entity_kind.get() == 0 && !racing_game::IS_RACE_FINISHED.get() {
                                        racing_game::um_a_62();
                                    }
                                    self.set_power_state(
                                        2048,
                                        9830 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(1),
                                    );
                                    let var2: i32 =
                                        9830 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(1);
                                    let var3: bool = true;
                                    var1 = var2;
                                    self.boost_timer.set(var1);
                                    self.speed.set(self.speed.get() * 115 / 100);
                                    self.target_speed.set(self.target_speed.get() * 115 / 100);
                                    if self.entity_kind.get() == 0 {
                                        racing_game::um_a_85(racing_game::SHAKE_DURATION_HEAVY.get(), 0, 2, 1);
                                        racing_game::um_a_109(0, 14, false, 0);
                                        um_a_109(0, racer_tuning::HIT_RECOVERY_TIME.get() >> 1, false, 999);
                                    }
                                    break 'sw2;
                                }
                                self.u_op_c.get().um_a_85(33, 0, 3000, 2);
                                if self.entity_kind.get() == 0 && !racing_game::IS_RACE_FINISHED.get() {
                                    racing_game::um_a_109(0, 22, false, 0);
                                }
                                self.set_power_state(
                                    1024,
                                    18432 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(1),
                                );
                                break 'sw2;
                            }
                            self.u_op_c.get().um_a_85(31, 1, 3000, 1);
                            break 'sw2;
                        }
                        self.u_op_c.get().um_a_85(32, 1, 6000, 1);
                        self.speed.set(self.speed.get() * 105 / 100);
                        self.target_speed.set(self.target_speed.get() * 105 / 100);
                        break 'sw2;
                    }
                    self.lateral_position.set(0);
                    if self.entity_kind.get() == 0 && !racing_game::IS_RACE_FINISHED.get() {
                        racing_game::um_a_109(0, 4, true, 0);
                    }
                    self.set_power_state(
                        32,
                        19660 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(1),
                    );
                    self.speed.set(self.get_top_speed() * 130 / 100);
                    self.target_speed.set(self.speed.get());
                    let var4: i32 = 9830 * item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(1);
                    let var5: bool = true;
                    var1 = var4;
                    self.boost_timer.set(var1);
                }
                break 'sw2;
            }
            self.is_issuing_area_attack.set(true);
            {
                let mut var6: i32 = 0;
                while var6 < racing_game::RACERS.len() {
                    if !racing_game::RACERS.at(var6).is_issuing_area_attack.get()
                        && racing_game::RACERS.at(var6).power_state.get() != 1
                        && racing_game::RACERS.at(var6).power_state.get() != 1024
                        && racing_game::RACERS.at(var6).power_state.get() != 32
                    {
                        if racing_game::RACERS.at(var6).entity_kind.get() == 0 {
                            racing_game::RACERS.at(var6).set_power_state(128, 0x13330);
                        } else {
                            racing_game::RACERS.at(var6).set_power_state(64, 19660);
                        }
                    }
                    var6 += 1;
                }
            }
            self.is_issuing_area_attack.set(false);
        }
        self.item_uses_left.dec();
        if self.item_uses_left.get() <= 0 {
            self.last_used_item.set(self.u_i_L.get());
            self.last_used_item_timer.set(item_tables::LAST_ITEM_DISPLAY_TIME.get());
            self.u_i_L.set(-1);
        } else {
            self.item_use_delay.set(item_tables::ITEM_PARAMS.at(self.character_type.get()).at(self.u_i_L.get()).at(2));
        }
        return true;
    }

    pub fn set_power_state(&self, var0: i32, var1: i32) {
        'sw1: {
            'case1_2: {
                'case1_1: {
                    'case1_0: {
                        match self.power_state.get() {
                            1 | 4 | 1024 => break 'case1_0,
                            32 => break 'case1_1,
                            256 | 512 => break 'case1_2,
                            _ => break 'sw1,
                        }
                    }
                    if var0 == 256 || var0 == 512 {
                        return;
                    }
                    break 'sw1;
                }
                if var0 == 256 || var0 == 512 {
                    return;
                }
                self.speed.set(self.get_top_speed());
                self.target_speed.set(self.speed.get());
            }
        }
        'sw2: {
            'case2_2: {
                'case2_1: {
                    'case2_0: {
                        match var0 {
                            1 | 4 | 32 => break 'case2_0,
                            256 => break 'case2_1,
                            2048 | 4096 => break 'case2_2,
                            _ => break 'sw2,
                        }
                    }
                    self.k_i_S.set(10);
                    k_i_Z.set(0);
                    break 'sw2;
                }
                if self.entity_kind.get() != 0 && self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(100) {
                    self.speed.set(i32::min(racing_game::kmh_to_fixed_meters_per_second(60), self.speed.get() >> 2));
                }
            }
        }
        self.power_state.set(var0);
        self.power_state_timer.set(var1);
    }

    pub fn um_b_274(&self, var0: bool) {
        if self.u_i_O.get() > 0 && var0 {
            self.u_op_f.get().um_a_85(31, 6, 3000, 1);
        }
        self.u_i_O.dec();
        if self.u_i_O.get() <= 0 {
            self.u_i_N.set(-1);
            self.item_use_delay.set(0);
        } else {
            self.item_use_delay.set(0x10000);
        }
    }

    pub fn deactivate(&self) {
        if self.entity_kind.get() == 2 {
            if self.last_used_item.get() != -1 {
                race_effects::hide_popup(self.last_used_item.get());
            }
            let mut racer: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
            if self.u_i_L.get() == 3
                && !({
                    racer = racing_game::um_a_71(self.projectile_target_id.get());
                    racer.clone()
                })
                .is_null()
            {
                racer.is_locked_on_by_homing.set(false);
            }
            if self.u_i_L.get() == 6 && racing_game::GAME_STATE.get() == 42 {
                racing_game::add_dynamic_road_object(
                    3,
                    self.segment_index.get(),
                    self.lateral_position.get(),
                    self.segment_progress.get(),
                    0,
                );
            }
        }
        self.is_active.set(false);
    }

    pub fn um_d_303(&self, mut var0: i32) {
        let var1: i32 = self.u_i_L.get();
        if self.projectile_direction.get() == 0 {
            self.item_roulette_timer.set(self.item_roulette_timer.get() - var0);
            self.item_roulette_timer.set(i32::max(self.item_roulette_timer.get(), 0));
        }
        if self.item_roulette_timer.get() == 0 {
            self.deactivate();
        } else {
            if var1 == 3
                && get_segment_distance(
                    self.segment_index.get(),
                    self.segment_progress.get(),
                    racing_game::um_b_245(self.k_i_aL.get()).segment_index.get(),
                    racing_game::um_b_245(self.k_i_aL.get()).segment_progress.get(),
                ) >= 1024
                && self.projectile_target_id.get() == -1
            {
                let mut var2: Ref<RaceEntity> = self.clone();
                let mut var3: i32 = racing_game::um_b_245(self.k_i_aL.get()).race_position.get() - 1;
                let mut racer: Ref<RaceEntity> = Ref::<RaceEntity>::NULL;
                loop {
                    if var3 < 0 {
                        racer = Ref::<RaceEntity>::NULL;
                        break;
                    }
                    if racing_game::RACERS.at(var3).segment_index.get() - var2.segment_index.get() >= 0 {
                        let mut var5: i32 = 0;
                        racer = if i32::wrapping_abs({
                            var5 = racing_game::RACERS.at(var3).lateral_position.get() - var2.lateral_position.get();
                            var5
                        }) == 0
                        {
                            racing_game::RACERS.at(var3)
                        } else {
                            racing_game::RACERS.at(var3)
                        };
                        break;
                    }
                    var3 -= 1;
                }
                var2 = racer.clone();
                if !racer.is_null() {
                    self.projectile_target_id.set(var2.racer_id.get());
                    if self.segment_index.get() < racing_game::PLAYER_RACER.get().segment_index.get()
                        && self.projectile_target_id.get() == racing_game::PLAYER_RACER.get().racer_id.get()
                    {
                        self.last_used_item.set(race_effects::find_free_popup_row());
                        let var6: i32 = self.lateral_position.get() - racing_game::PLAYER_RACER.get().lateral_position.get();
                        race_effects::show_popup(self.last_used_item.get(), var6, 1);
                    }
                }
            }
            if var1 == 6 || var1 == 0 || var1 == 3 || var1 == 11 {
                let mut var7: i32 = var0;
                let var8: Ref<RaceEntity> = self.clone();
                var0 = 0;
                if var8.k_i_T.get() != 0 {
                    var8.deactivate();
                } else {
                    'label227: {
                        if var8.u_i_L.get() == 0 || var8.u_i_L.get() == 6 {
                            var8.distance_this_frame
                                .set(game_engine::fixed_to_int(distance_in_track_units(var8.speed.get(), var7) * u_i_bE.get()));
                            var0 = var8.heading_angle.get();
                            var0 = game_engine::fixed_multiply(
                                game_engine::cos(var8.heading_angle.get() - game_engine::ANGLE_90),
                                var8.distance_this_frame.get(),
                            );
                        } else if var8.projectile_target_id.get() == -1 {
                            var8.speed.set(0x53555);
                            var8.distance_this_frame
                                .set(game_engine::fixed_to_int(distance_in_track_units(var8.speed.get(), var7) * u_i_bE.get()));
                            var0 = 0;
                        } else if var8.u_i_L.get() == 3 || var8.u_i_L.get() == 11 {
                            let racer2: Ref<RaceEntity> = racing_game::um_b_245(var8.projectile_target_id.get());
                            if var8.u_i_L.get() == 3 {
                                if racer2.power_state.get() == 4 {
                                    var8.deactivate();
                                    if var8.projectile_direction.get() == 1 {
                                        racing_game::PLAYER_RACER.get().u_i_J.set(0x64000);
                                    }
                                    break 'label227;
                                }
                                var8.speed.set(0x53555);
                                if var8.projectile_direction.get() == 1 {
                                    var8.speed.set(0);
                                }
                            } else {
                                var8.speed.set(racer2.speed.get() + racing_game::kmh_to_fixed_meters_per_second(20));
                            }
                            var8.distance_this_frame
                                .set(game_engine::fixed_to_int(distance_in_track_units(var8.speed.get(), var7) * u_i_bE.get()));
                            let mut var10: i32 = 0;
                            if ({
                                var10 = i32::wrapping_abs(var8.um_a_180(racer2.clone()));
                                var10
                            }) == 0
                            {
                                var10 = 1;
                            }
                            var0 = var8.distance_this_frame.get();
                            var0 = (var8.distance_this_frame.get() << device_config::FIXED_POINT_SHIFT) / var10;
                            var8.k_i_N.set(racer2.lateral_position.get() - var8.lateral_position.get());
                            if var0 == 0 {
                                var0 = 4096;
                            }
                            if var7 == 0 {
                                var0 = 0;
                            } else {
                                var10 = var8.k_i_N.get();
                                var8.k_i_N.set((var8.k_i_N.get() << device_config::FIXED_POINT_SHIFT) / var7);
                                var8.k_i_N.set(game_engine::fixed_to_int(var8.k_i_N.get() * var0));
                                if ({
                                    var0 = game_engine::fixed_to_int(var8.k_i_N.get() * var7);
                                    var0
                                }) > 200
                                {
                                    var0 = 200;
                                }
                                if var0 < -200 {
                                    var0 = -200;
                                }
                            }
                        }
                        let racer3: Ref<RaceEntity> = var8.clone();
                        var8.previous_segment_progress.set(racer3.segment_progress.get());
                        racer3.previous_segment_index.set(racer3.segment_index.get());
                        racer3.previous_lateral_position.set(racer3.lateral_position.get());
                        racer3.previous_lap.set(racer3.lap.get());
                        racer3.previous_speed.set(racer3.speed.get());
                        var8.lateral_position.set(var8.lateral_position.get() + var0);
                        if var8.u_i_L.get() == 0 || var8.u_i_L.get() == 6 {
                            let var12: i32 = racing_game::SEGMENT_ROAD_FLAGS.at(var8.segment_index.get()) as i32 & 1;
                            var0 = racing_game::SEGMENT_ROAD_FLAGS.at(var8.segment_index.get()) as i32 >> 1 & 1;
                            var7 = -racing_game::ROAD_HALF_WIDTH.get() + var12 * racing_game::LANE_WIDTH.get()
                                - racing_game::SHOULDER_WIDTH.get();
                            var0 = racing_game::ROAD_HALF_WIDTH.get() - var0 * racing_game::LANE_WIDTH.get()
                                + racing_game::SHOULDER_WIDTH.get();
                            if var8.lateral_position.get() > var0 || var8.lateral_position.get() < var7 {
                                if var8.u_i_L.get() == 6 {
                                    var8.deactivate();
                                    break 'label227;
                                }
                                var8.um_a_79(-var8.heading_angle.get(), racing_game::MAX_HEADING_ANGLE);
                            }
                        }
                        var8.advance_along_track(var8.distance_this_frame.get());
                        if var8.u_i_L.get() == 3 && var8.projectile_target_id.get() != -1 {
                            let racer4: Ref<RaceEntity> = racing_game::um_b_245(var8.projectile_target_id.get());
                            if var8.segment_index.get() > racer4.segment_index.get()
                                || var8.segment_index.get() == racer4.segment_index.get()
                                    && var8.segment_progress.get() > racer4.segment_progress.get()
                            {
                                var8.segment_index.set(racer4.segment_index.get());
                                var8.segment_progress.set(racer4.segment_progress.get());
                            }
                        }
                        if var8.u_i_L.get() == 0 || var8.u_i_L.get() == 6 {
                            let mut previous_segment_index2: i32 = var8.previous_segment_index.get();
                            if var8.previous_segment_index.get() != var8.segment_index.get() {
                                var0 = 0;
                                if i32::wrapping_abs({
                                    var7 = var8.segment_index.get() - previous_segment_index2;
                                    var7
                                }) > racing_game::SEGMENT_COUNT.get() >> 1
                                {
                                    if var7 > 0 {
                                        var7 -= racing_game::SEGMENT_COUNT.get();
                                    } else {
                                        var7 += racing_game::SEGMENT_COUNT.get();
                                    }
                                }
                                while previous_segment_index2 != var8.segment_index.get() {
                                    if var7 > 0 {
                                        if pre_inc(&mut previous_segment_index2) >= racing_game::SEGMENT_COUNT.get() {
                                            previous_segment_index2 = 0;
                                        }
                                        var0 += racing_game::SEGMENT_CURVE.at(previous_segment_index2);
                                    } else if var7 < 0 {
                                        if pre_dec(&mut previous_segment_index2) < 0 {
                                            previous_segment_index2 = racing_game::SEGMENT_COUNT.get();
                                        }
                                        var0 -= racing_game::SEGMENT_CURVE.at(previous_segment_index2);
                                    }
                                }
                                var8.um_a_79(var8.heading_angle.get() + var0, racing_game::MAX_HEADING_ANGLE);
                            }
                        }
                        if var8.u_i_L.get() == 3 && var8.projectile_direction.get() != 1 && racing_game::u_i_D.get() % 2 == 0 {
                            racing_game::add_dynamic_road_object(
                                4,
                                var8.segment_index.get(),
                                var8.lateral_position.get(),
                                var8.segment_progress.get(),
                                var8.height_above_ground.get(),
                            );
                        }
                        if var8.u_i_L.get() == 6 && racing_game::u_i_D.get() % 2 == 0 {
                            racing_game::add_dynamic_road_object(
                                5,
                                var8.segment_index.get(),
                                var8.lateral_position.get(),
                                var8.segment_progress.get(),
                                var8.height_above_ground.get(),
                            );
                        }
                    }
                }
            }
            if (var1 == 0 || var1 == 3) && self.last_used_item.get() != -1 {
                if self.segment_index.get() < racing_game::PLAYER_RACER.get().segment_index.get() {
                    let var15: i32 = self.lateral_position.get() - racing_game::PLAYER_RACER.get().lateral_position.get();
                    race_effects::set_popup_x(self.last_used_item.get(), var15);
                    return;
                }
                race_effects::hide_popup(self.last_used_item.get());
                self.last_used_item.set(-1);
            }
        }
    }

    pub fn um_e_320(&self, var0: i32) {
        self.ai_pace_mode.set(var0);
    }

    pub fn um_a_180(&self, racer: Ref<RaceEntity>) -> i32 {
        let segment_progress2: i32 = racer.segment_progress.get();
        let segment_index2: i32 = racer.segment_index.get();
        let lap2: i32 = racer.lap.get();
        let segment_progress3: i32 = self.segment_progress.get();
        let segment_index3: i32 = self.segment_index.get();
        let lap3: i32 = self.lap.get();
        let var7: i32 = (self.lap.get() - lap2) * racing_game::SEGMENT_COUNT.get();
        let var8: i32 = segment_index3 - segment_index2;
        let mut var9: i32 = 0;
        return (({
            var9 = var7 + var8;
            var9
        }) << 10)
            + segment_progress3
            - segment_progress2;
    }

    pub fn get_rank_ahead(&self) -> i32 {
        return if self.race_position.get() <= 0 { -1 } else { self.race_position.get() - 1 };
    }

    pub fn get_rank_behind(&self) -> i32 {
        return if self.race_position.get() >= racing_game::RACERS.len() + 1 { -1 } else { self.race_position.get() + 1 };
    }

    pub fn is_on_ground(&self) -> bool {
        return self.height_above_ground.get() == 0;
    }

    pub fn update_gear(&self) {
        PREVIOUS_GEAR.set(self.current_gear.get());
        self.is_drift_sparks_active.set(false);
        if self.speed.get() == 0 {
            self.current_gear.set(1);
        } else {
            if self.current_gear.get() <= 0 {
                self.current_gear.set(1);
            }
            while self.current_gear.get() < self.gear_top_speeds.len() - 1
                && self.speed.get() >= self.gear_top_speeds.at(self.current_gear.get())
            {
                self.current_gear.inc();
            }
            while self.current_gear.get() > 1 && self.speed.get() < self.gear_top_speeds.at(self.current_gear.get() - 1) {
                self.current_gear.dec();
            }
        }
        if PREVIOUS_GEAR.get() != self.current_gear.get() {
            if self.current_gear.get() > PREVIOUS_GEAR.get() {
                k_i_bC.set(0);
                return;
            }
            k_i_bC.set(-1);
        }
    }

    pub fn update_steer_lean(&self) {
        let mut var0: i32 = self.body_angle.get() - racing_game::CAMERA_YAW.get() - racing_game::CAMERA_YAW_EXTRA.get();
        if self.segment_index.get() != racing_game::CAMERA_SEGMENT.get() {
            {
                let mut var1: i32 = racing_game::CAMERA_SEGMENT.get();
                while var1 != self.segment_index.get() {
                    var1 = racing_game::next_segment(var1);
                    var0 -= racing_game::SEGMENT_CURVE.at(var1);
                }
            }
        }
        if self.steer_input.get() == 0 {
            var0 = 0;
        }
        u_i_aT.set(k_i_Y.get());
        k_i_Y.set(0);
        let mut var2: i32 = 0;
        if ({
            var2 = racing_game::SEGMENT_CURVE.at(self.segment_index.get());
            var2
        }) * 360
            >> device_config::ANGLE_SHIFT
            == 0
        {
            if var0 < 0 {
                var0 = -5;
            }
            if var0 > 0 {
                var0 = racing_game::STRAIGHT_STEER_MIN_NUDGE;
            }
        }
        if i32::wrapping_abs(
            ({
                var2 = racing_game::SEGMENT_CURVE.at(self.segment_index.get());
                var2
            }) * 360
                >> device_config::ANGLE_SHIFT,
        ) < racing_game::SHARP_CURVE_ANGLE
        {
            if self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(200) {
                if var0 < 0 {
                    var0 = i32::max(-28, var0);
                }
                if var0 > 0 {
                    var0 = i32::min(racing_game::STRAIGHT_STEER_LIMIT_HIGH_SPEED, var0);
                }
            } else if self.speed.get() > racing_game::kmh_to_fixed_meters_per_second(100) {
                if var0 < 0 {
                    var0 = i32::max(-56, var0);
                }
                if var0 > 0 {
                    var0 = i32::min(racing_game::STRAIGHT_STEER_LIMIT_MID_SPEED, var0);
                }
            } else {
                if var0 < 0 {
                    var0 = i32::max(-108, var0);
                }
                if var0 > 0 {
                    var0 = i32::min(racing_game::STRAIGHT_STEER_LIMIT_LOW_SPEED, var0);
                }
            }
        }
        if self.power_state.get() == 32 {
            k_i_Z.inc();
        } else {
            'label147: {
                if self.k_i_T.get() == 512 {
                    if k_i_Z.pre_inc() <= k_i_aa.get() {
                        break 'label147;
                    }
                } else if self.k_i_T.get() == 16384
                    || self.power_state.get() == 1
                    || self.k_i_T.get() == 1024
                    || self.k_i_T.get() == 2048
                    || self.k_i_T.get() == 4096
                {
                    k_i_Z.inc();
                    let mut ints: Arr<i32> = Arr::<i32>::NULL;
                    if self.same(&racing_game::PLAYER_RACER.get()) {
                        ints = PLAYER_HIT_SPIN_FRAMES.get();
                    } else {
                        ints = AI_HIT_SPIN_FRAMES.get();
                    }
                    if k_i_Z.get() < ints.len() {
                        break 'label147;
                    }
                    self.k_i_S.set(10);
                }
                k_i_Z.set(0);
            }
        }
        if var0 <= -142 {
            k_i_Y.set(-4);
        } else if var0 <= -56 {
            k_i_Y.set(-3);
        } else if var0 <= -28 {
            k_i_Y.set(-2);
        } else if var0 <= -5 {
            k_i_Y.set(-1);
        } else if var0 >= racing_game::STEER_ANGLE_LIMIT {
            k_i_Y.set(4);
        } else if var0 >= racing_game::STRAIGHT_STEER_LIMIT_MID_SPEED {
            k_i_Y.set(3);
        } else if var0 >= racing_game::STRAIGHT_STEER_LIMIT_HIGH_SPEED {
            k_i_Y.set(2);
        } else if var0 >= racing_game::STRAIGHT_STEER_MIN_NUDGE {
            k_i_Y.set(1);
        }
        match self.drift_direction.get() {
            -1 => {
                k_i_Y.set(-4);
            }
            1 => {
                k_i_Y.set(4);
            }
            _ => {
                if i32::wrapping_abs(k_i_Y.get()) < 2 {
                    k_i_Y.set(self.steer_input.get());
                }
            }
        }
        if k_i_Y.get() < u_i_aT.get() {
            k_i_Y.set(u_i_aT.get() - 1);
        } else if k_i_Y.get() > u_i_aT.get() {
            k_i_Y.set(u_i_aT.get() + 1);
        }
        let mut var4: i32 = 3;
        if self.drift_direction.get() != 0 {
            var4 = 4;
        }
        if k_i_Y.get() > var4 {
            k_i_Y.set(var4);
        }
        if k_i_Y.get() < -var4 {
            k_i_Y.set(-var4);
        }
        if self.is_drift_recovering.get() {
            if racing_game::POST_DRIFT_LEAN_FRAME.get() < 4 {
                k_i_Y.set(racing_game::POST_DRIFT_LEAN_DIRECTION.get() * 3);
                return;
            }
            if racing_game::POST_DRIFT_LEAN_FRAME.get() < 8 {
                k_i_Y.set(racing_game::POST_DRIFT_LEAN_DIRECTION.get() << 1);
                return;
            }
            if racing_game::POST_DRIFT_LEAN_FRAME.get() < 12 {
                k_i_Y.set(racing_game::POST_DRIFT_LEAN_DIRECTION.get());
                return;
            }
            if racing_game::POST_DRIFT_LEAN_FRAME.get() > 16 {
                k_i_Y.set(0);
            }
        }
    }

    pub fn get_surface_type(&self, mut var0: i32, var1: bool) -> i32 {
        if var0 >= racing_game::SEGMENT_COUNT.get() {
            var0 -= racing_game::SEGMENT_COUNT.get();
        }
        let mut var2: i32 = racing_game::SEGMENT_ROADSIDE_IMAGE.at((var0 << 1) + 1) as i32;
        if var1 && self.k_i_Q.get() != 0 && self.k_i_Q.get() != 3 {
            var2 = racing_game::get_road_palette_value(self.k_i_R.get(), var0, 12);
        }
        return var2;
    }

    pub fn update_dust_emission(&self, var0: i32) {
        if self.is_on_ground() && !self.k_z_j.get() {
            let mut var1: i32 = racing_game::SEGMENT_ROADSIDE_IMAGE.at((self.segment_index.get() << 1) + 1) as i32;
            if self.k_i_Q.get() != 0 && self.k_i_Q.get() != 3 {
                var1 = racing_game::get_road_palette_value(self.k_i_R.get(), self.segment_index.get(), 12);
            }
            if var1 == 2 {
                self.um_a_107(
                    var0,
                    1,
                    self.speed.get() > 0
                        && (u_i_F.get() > racer_tuning::BRAKE_SKID_TIME.get() - racer_tuning::BRAKE_SKID_FRESH_WINDOW.get()
                            || k_i_Y.get() == 0 && self.target_speed.get() < self.speed.get() >> 1)
                        || racing_game::START_BOOST_CHARGE.get() > 0
                        || self.drift_direction.get() != 0,
                );
            } else {
                self.um_a_107(
                    var0,
                    1,
                    self.speed.get() > 0 || racing_game::START_BOOST_CHARGE.get() > 0 || self.drift_direction.get() != 0,
                );
            }
        } else {
            reset_dust_puffs();
        }
    }

    pub fn um_a_79(&self, var0: i32, var1: i32) -> bool {
        self.heading_angle.set(var0);
        if self.heading_angle.get() > var1 {
            self.heading_angle.set(var1);
            return false;
        } else if self.heading_angle.get() < -var1 {
            self.heading_angle.set(-var1);
            return false;
        } else {
            return true;
        }
        unreachable!()
    }

    pub fn um_b_250(&self, var0: i32, var1: i32) -> bool {
        self.body_angle.set(var0);
        if self.body_angle.get() > var1 {
            self.body_angle.set(var1);
            return false;
        } else if self.body_angle.get() < -var1 {
            self.body_angle.set(-var1);
            return false;
        } else {
            return true;
        }
        unreachable!()
    }

    pub fn get_crash_spin_angle(&self) -> i32 {
        let var0: i32 = racing_game::CRASH_SPIN_ANGLE_AT_HIGH_SPEED;
        let var1: i32 = racing_game::CRASH_SPIN_ANGLE_AT_LOW_SPEED;
        let var2: i32 = racing_game::CRASH_SPIN_HIGH_SPEED.get();
        let var3: i32 = racing_game::CRASH_SPIN_LOW_SPEED.get();
        let mut var4: i32 = 0;
        if self.speed.get() < var3 {
            var4 = var1;
        } else if self.speed.get() > var2 {
            var4 = var0;
        } else {
            var4 = var1 + (self.speed.get() - var3) * (var0 - var1) / (var2 - var3);
        }
        return var4;
    }

    pub fn advance_along_track(&self, var0: i32) {
        let var1: bool = self.power_state.get() == 32;
        self.move_along_track(self.previous_segment_index.get(), var0, false, var1);
    }

    pub fn move_along_track(&self, mut var0: i32, mut var1: i32, param2: bool, param3: bool) {
        let mut var3: i32 = if param3 { 1 } else { 0 };
        let mut var2: i32 = if param2 { 1 } else { 0 };
        if self.entity_kind.get() == 0 && var2 == 0 {
            if self.k_z_j.get() && self.speed.get() > 0 {
                if self.k_z_k.get() {
                    var2 = if racing_game::move_by_heading(
                        self.segment_index.get(),
                        self.lateral_position.get(),
                        self.segment_progress.get(),
                        100,
                        racer_tuning::CRASH_SLIDE_ANGLE,
                        false,
                        var3 != 0,
                    ) {
                        1
                    } else {
                        0
                    };
                } else {
                    var2 = if racing_game::move_by_heading(
                        self.segment_index.get(),
                        self.lateral_position.get(),
                        self.segment_progress.get(),
                        100,
                        -170,
                        false,
                        var3 != 0,
                    ) {
                        1
                    } else {
                        0
                    };
                }
            } else {
                if var1 == 0 {
                    return;
                }
                var2 = if racing_game::move_by_heading(
                    self.segment_index.get(),
                    self.lateral_position.get(),
                    self.segment_progress.get(),
                    var1,
                    self.heading_angle.get(),
                    false,
                    var3 != 0,
                ) {
                    1
                } else {
                    0
                };
            }
            self.segment_index.set(racing_game::RESULT_SEGMENT.get());
            self.lateral_position.set(racing_game::RESULT_LATERAL.get());
            self.segment_progress.set(racing_game::RESULT_PROGRESS.get());
            if self.drift_direction.get() != 0 {
                let mut var4: i32 = i32::wrapping_abs(self.lateral_position.get() - self.previous_lateral_position.get()) / 3
                    * racing_game::ENGINE_CLASS_PERCENT.get()
                    / 100;
                let mut var5: bool = false;
                match self.steer_input.get() {
                    -1 => {
                        if self.drift_direction.get() < 0 {
                            var5 = true;
                            k_i_X.set(k_i_X.get() + (racing_game::FRAME_DELTA_FIXED.get() >> 1));
                            racing_game::DRIFT_CAMERA_YAW.set(
                                racing_game::DRIFT_CAMERA_YAW.get()
                                    + game_engine::fixed_multiply(3, game_engine::MAYBE_ANGLE_UNITS_PER_DEGREE.get()) / 2,
                            );
                        } else {
                            racing_game::DRIFT_CAMERA_YAW.set(
                                racing_game::DRIFT_CAMERA_YAW.get()
                                    - game_engine::fixed_multiply(1, game_engine::MAYBE_ANGLE_UNITS_PER_DEGREE.get()),
                            );
                        }
                    }
                    0 => {
                        var4 = var4 * 3 >> 1;
                        var5 = true;
                        racing_game::DRIFT_CAMERA_YAW.set(racing_game::DRIFT_CAMERA_YAW_DEFAULT);
                    }
                    1 => {
                        if self.drift_direction.get() > 0 {
                            var5 = true;
                            k_i_X.set(k_i_X.get() + (racing_game::FRAME_DELTA_FIXED.get() >> 1));
                            racing_game::DRIFT_CAMERA_YAW.set(
                                racing_game::DRIFT_CAMERA_YAW.get()
                                    + game_engine::fixed_multiply(3, game_engine::MAYBE_ANGLE_UNITS_PER_DEGREE.get()) / 2,
                            );
                        } else {
                            racing_game::DRIFT_CAMERA_YAW.set(
                                racing_game::DRIFT_CAMERA_YAW.get()
                                    - game_engine::fixed_multiply(1, game_engine::MAYBE_ANGLE_UNITS_PER_DEGREE.get()),
                            );
                        }
                    }
                    _ => {}
                }
                if racing_game::DRIFT_CAMERA_YAW.get() > racing_game::DRIFT_CAMERA_YAW_MAX {
                    racing_game::DRIFT_CAMERA_YAW.set(racing_game::DRIFT_CAMERA_YAW_MAX);
                }
                if racing_game::DRIFT_CAMERA_YAW.get() < racing_game::DRIFT_CAMERA_YAW_MIN {
                    racing_game::DRIFT_CAMERA_YAW.set(racing_game::DRIFT_CAMERA_YAW_MIN);
                }
                self.lateral_position.set(self.previous_lateral_position.get());
                if var5 {
                    self.lateral_position.set(self.lateral_position.get() + var4 * self.drift_direction.get());
                } else {
                    self.lateral_position.set(self.lateral_position.get() - var4 * self.drift_direction.get());
                }
            }
            while self.segment_progress.get() >= 1024 {
                self.segment_progress.set(self.segment_progress.get() - 1024);
                self.segment_index.inc();
                if self.segment_index.get() >= racing_game::SEGMENT_COUNT.get() {
                    self.lap.inc();
                    self.segment_index.set(0);
                }
            }
            while self.segment_progress.get() < 0 {
                self.segment_progress.set(self.segment_progress.get() + 1024);
                self.segment_index.dec();
                if self.segment_index.get() < 0 {
                    self.segment_index.set(racing_game::SEGMENT_COUNT.get() - 1);
                    self.lap.dec();
                }
            }
            if var0 != self.segment_index.get() {
                var3 = self.body_angle.get() - self.heading_angle.get();
                let mut var6: i32 = 0;
                let mut var7: i32 = 1;
                if var0 > self.segment_index.get() && var0 - self.segment_index.get() < racing_game::SEGMENT_COUNT.get() / 2
                    || var0 < self.segment_index.get()
                        && -(var0 - self.segment_index.get()) > racing_game::SEGMENT_COUNT.get() / 2
                {
                    var7 = -1;
                }
                {
                    let mut var8: i32 = var0;
                    while var8 != self.segment_index.get() {
                        if ({
                            var8 += var7;
                            var8
                        }) >= racing_game::SEGMENT_COUNT.get()
                        {
                            var8 -= racing_game::SEGMENT_COUNT.get();
                            racing_game::reset_segment_marks();
                            self.lap.inc();
                        } else if var8 < 0 {
                            var8 += racing_game::SEGMENT_COUNT.get();
                            self.lap.dec();
                            if self.lap.get() < 0 {
                                self.lap.set(0);
                            }
                        }
                        var6 += racing_game::SEGMENT_CURVE.at(var8);
                    }
                }
                if self.drift_direction.get() != 0 {
                    self.heading_angle.set(self.heading_angle.get() + var6);
                    self.body_angle.set(self.heading_angle.get() + var3);
                } else {
                    self.um_a_79(self.heading_angle.get() + var6, racing_game::MAX_HEADING_ANGLE);
                    self.um_b_250(self.heading_angle.get() + var3, racing_game::MAX_HEADING_ANGLE);
                }
            }
            if var2 != 0 {
                var3 = self.get_crash_spin_angle();
                if self.lateral_position.get() > 0 {
                    var3 = -var3;
                }
                self.heading_angle.set(var3);
                self.body_angle.set(var3 >> 1);
                return;
            }
        } else {
            if var1 == 0 {
                return;
            }
            var2 = i32::wrapping_abs({
                var0 = racing_game::SEGMENT_CURVE.at(self.segment_index.get());
                var0
            });
            let mut var9: i32 = 0;
            if ({
                var9 = game_engine::fixed_to_int(
                    (({
                        var3 = 1024 - var1;
                        var3
                    }) * var2
                        << device_config::FIXED_POINT_SHIFT)
                        / 1024,
                );
                var9
            }) != var2
            {
                var2 -= var9;
            }
            if var2 != 0 {
                let mut var10: i32 = 0;
                let var11: i32 = ({
                    var10 = game_engine::fixed_to_int(
                        (({
                            var0 = racing_game::ANGLE_UNITS_PER_RADIAN * var1;
                            var0
                        }) << device_config::FIXED_POINT_SHIFT)
                            / var2,
                    );
                    var10
                }) + (if racing_game::SEGMENT_CURVE.at(self.segment_index.get()) > 0 {
                    self.lateral_position.get()
                } else {
                    -self.lateral_position.get()
                });
                var0 = var1;
                if var11 != 0 {
                    var0 = var10 * var1 / var11;
                }
                var1 = var0;
            }
            self.segment_progress.set(self.segment_progress.get() + var1);
            while self.segment_progress.get() >= 1024 {
                self.segment_progress.set(self.segment_progress.get() - 1024);
                self.segment_index.inc();
                if self.segment_index.get() >= racing_game::SEGMENT_COUNT.get() {
                    self.lap.inc();
                    self.segment_index.set(0);
                    if self.entity_kind.get() == 0 {
                        racing_game::reset_segment_marks();
                    }
                }
            }
            while self.segment_progress.get() < 0 {
                self.segment_progress.set(self.segment_progress.get() + 1024);
                self.segment_index.dec();
                if self.segment_index.get() < 0 {
                    self.segment_index.set(racing_game::SEGMENT_COUNT.get() - 1);
                    self.lap.dec();
                }
            }
        }
    }

    pub fn correct_position(&self, mut var0: i32, var1: i32, mut var2: i32, mut var3: i32, var4: i32) {
        let var5: bool = racing_game::maybe_move_laterally_with_walls(var0, var1, var2, var3, var4, false);
        self.segment_index.set(racing_game::RESULT_SEGMENT.get());
        self.lateral_position.set(racing_game::RESULT_LATERAL.get());
        self.segment_progress.set(racing_game::RESULT_PROGRESS.get());
        if var0 != self.segment_index.get() {
            var2 = 0;
            if i32::wrapping_abs({
                var3 = self.segment_index.get() - var0;
                var3
            }) > racing_game::SEGMENT_COUNT.get() >> 1
            {
                if var3 > 0 {
                    var3 -= racing_game::SEGMENT_COUNT.get();
                } else {
                    var3 += racing_game::SEGMENT_COUNT.get();
                }
            }
            while var0 != self.segment_index.get() {
                if var3 > 0 {
                    if pre_inc(&mut var0) >= racing_game::SEGMENT_COUNT.get() {
                        var0 = 0;
                        self.lap.inc();
                    }
                    var2 += racing_game::SEGMENT_CURVE.at(var0);
                } else if var3 < 0 {
                    if pre_dec(&mut var0) < 0 {
                        var0 = racing_game::SEGMENT_COUNT.get();
                        self.lap.dec();
                    }
                    var2 -= racing_game::SEGMENT_CURVE.at(var0);
                }
            }
            if self.drift_direction.get() != 0 {
                self.heading_angle.set(self.heading_angle.get() + var2);
                self.body_angle.set(self.body_angle.get() + var2);
            } else {
                self.um_a_79(self.heading_angle.get() + var2, racing_game::MAX_HEADING_ANGLE);
                self.um_b_250(self.heading_angle.get() + var2, racing_game::MAX_HEADING_ANGLE);
            }
        }
        if var5 {
            var2 = self.get_crash_spin_angle();
            if self.lateral_position.get() > 0 {
                var2 = -var2;
            }
            self.heading_angle.set(var2);
            self.body_angle.set(var2 >> 1);
        }
    }

    pub fn get_track_branch(&self) -> i32 {
        if !racing_game::MAYBE_BRANCH_TABLE_A.get().is_null() && !racing_game::MAYBE_BRANCH_TABLE_B.get().is_null() {
            if self.segment_index.get() >= racing_game::um_f_330(0) && self.segment_index.get() <= racing_game::um_h_348(0) {
                return -1;
            } else {
                return if self.segment_index.get() >= racing_game::um_g_339(0)
                    && self.segment_index.get() <= racing_game::um_i_357(0)
                {
                    1
                } else {
                    0
                };
            }
        } else {
            return 0;
        }
        unreachable!()
    }

    pub fn get_steering_overlay_frame(&self) -> i32 {
        let mut var0: i32 = -1;
        if self.power_state.get() == 32 {
            return -1;
        }
        if k_i_Y.get() == -4 {
            if self.steer_input.get() == -1 {
                var0 = 48;
            } else if self.steer_input.get() == 1 {
                var0 = 46;
            } else {
                var0 = 47;
            }
        } else if k_i_Y.get() == 4 {
            if self.steer_input.get() == 1 {
                var0 = 45;
            } else if self.steer_input.get() == -1 {
                var0 = 43;
            } else {
                var0 = 44;
            }
        }
        if self.throttle_mode.get() == 1 && k_i_Y.get() == 0 && self.k_i_T.get() != 16384 {
            var0 = 23;
        }
        return var0;
    }
}
