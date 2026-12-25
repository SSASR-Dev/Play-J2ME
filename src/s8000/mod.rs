pub mod about_layout;
pub mod alpha_sprite_animator;
pub mod animated_sprite;
pub mod camera_horizon_presets;
pub mod device_config;
pub mod game_engine;
pub mod gloft_sora;
pub mod hd;
pub mod in_game_promotion;
pub mod item_tables;
pub mod kcls_v;
pub mod kifc_j;
pub mod kifc_m;
pub mod kifc_r;
pub mod kifc_u;
pub mod race_effects;
pub mod race_entity;
pub mod race_hud_layout;
pub mod race_results_layout;
pub mod racer_tuning;
pub mod racing_game;
pub mod rain_constants;
pub mod save_record_layout;
pub mod sound_manager;
pub mod sprite_animator;
pub mod ucls_c;
pub mod ucls_t;
pub mod uifc_d;
pub mod uifc_j;
pub mod uifc_z;

pub fn init_statics() {
    about_layout::init_statics();
    animated_sprite::init_statics();
    camera_horizon_presets::init_statics();
    game_engine::init_statics();
    ucls_t::init_statics();
    racing_game::init_statics();
    item_tables::init_statics();
    kifc_j::init_statics();
    kifc_m::init_statics();
    kifc_r::init_statics();
    kifc_u::init_statics();
    race_effects::init_statics();
    race_entity::init_statics();
    race_hud_layout::init_statics();
    race_results_layout::init_statics();
    racer_tuning::init_statics();
    rain_constants::init_statics();
    save_record_layout::init_statics();
    uifc_d::init_statics();
    uifc_j::init_statics();
    uifc_z::init_statics();
}

/// Repeats the initialisers that depend on the screen size.
pub fn resize_statics() {
    about_layout::resize_statics();
    camera_horizon_presets::resize_statics();
    game_engine::resize_statics();
    racing_game::resize_statics();
    kifc_j::resize_statics();
    kifc_m::resize_statics();
    kifc_r::resize_statics();
    kifc_u::resize_statics();
    race_effects::resize_statics();
    race_hud_layout::resize_statics();
    uifc_d::resize_statics();
    uifc_z::resize_statics();
}
