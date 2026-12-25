use super::*;
use crate::rt::{self, *};

pub static HAS_SOUND_QUESTION: J<bool> = J::new(false);
pub static PREVIOUS_GAME_STATE: J<i32> = J::new(0);
pub static GAME_STATE: J<i32> = J::new(0);
pub static u_i_ba: J<i32> = J::new(0);
pub static u_z_m: J<bool> = J::new(false);
pub static u_z_n: J<bool> = J::new(false);
pub static u_i_bb: J<i32> = J::new(0);
pub static u_i_bc: J<i32> = J::new(0);
pub static u_z_o: J<bool> = J::new(false);
pub static u_graphics_b: J<Graphics> = J::new(Graphics::NULL);
pub static u_graphics_c: J<Graphics> = J::new(Graphics::NULL);
pub static u_z_p: J<bool> = J::new(false);
pub static u_i_bd: J<i32> = J::new(-1);
pub static u_ai_t: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static STATE_STACK_DEPTH: J<i32> = J::new(0);
pub static k_i_i: J<i32> = J::new(0);
pub static k_i_j: J<i32> = J::new(0);
pub static k_i_k: J<i32> = J::new(0);
pub static k_i_l: J<i32> = J::new(0);
pub static k_i_m: J<i32> = J::new(0);
pub static k_i_n: J<i32> = J::new(0);
pub static k_i_o: J<i32> = J::new(0);
pub static k_i_p: J<i32> = J::new(0);
pub static k_z_f: J<bool> = J::new(false);
pub static k_i_q: J<i32> = J::new(-1);
pub static k_i_r: J<i32> = J::new(-1);
pub static k_astr_a: J<Arr<JStr>> = J::new(Arr::<JStr>::NULL);
pub static k_as_a: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static k_i_s: J<i32> = J::new(0);
pub static k_i_t: J<i32> = J::new(0);
pub static k_as_b: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static k_i_u: J<i32> = J::new(0);
pub static k_i_v: J<i32> = J::new(0);
pub static k_i_w: J<i32> = J::new(0);
pub static k_ai_d: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_e: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_f: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_i_x: J<i32> = J::new(0);
pub static k_z_g: J<bool> = J::new(false);
pub static k_z_h: J<bool> = J::new(false);
pub static k_i_y: J<i32> = J::new(-1);
pub static k_z_i: J<bool> = J::new(false);
pub static ENGINE_CLASS_PERCENT: J<i32> = J::new(0);
pub static u_j_a: J<i64> = J::new(0);
pub static u_j_b: J<i64> = J::new(0);
pub static u_i_bu: J<i32> = J::new(0);
pub static u_z_u: J<bool> = J::new(false);
pub static u_z_v: J<bool> = J::new(false);
pub static u_i_bv: J<i32> = J::new(0);
pub static u_ai_x: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_bw: J<i32> = J::new(0);
pub static u_i_bx: J<i32> = J::new(0);
pub static u_i_by: J<i32> = J::new(0);
pub static u_z_w: J<bool> = J::new(false);
pub static u_i_bz: J<i32> = J::new(0);
pub static u_str_b: J<JStr> = J::new(JStr::NULL);
pub static u_str_c: J<JStr> = J::new(JStr::NULL);
pub static u_i_bA: J<i32> = J::new(0);
pub static u_i_bB: J<i32> = J::new(0);
pub static u_ai_y: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_z: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_aai_c: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_aai_d: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_z_x: J<bool> = J::new(false);
pub static u_z_y: J<bool> = J::new(false);
pub static u_z_z: J<bool> = J::new(false);
pub static u_str_d: J<JStr> = J::new(JStr::NULL);
pub static u_str_e: J<JStr> = J::new(JStr::NULL);
pub static u_z_A: J<bool> = J::new(false);
pub static u_ai_A: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_B: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_C: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_bC: J<i32> = J::new(0);
pub static u_i_bD: J<i32> = J::new(0);
pub static u_z_B: J<bool> = J::new(false);
pub static u_i_bE: J<i32> = J::new(0);
pub static u_i_bF: J<i32> = J::new(0);
pub static u_i_bG: J<i32> = J::new(0);
pub static u_z_D: J<bool> = J::new(false);
pub static u_z_E: J<bool> = J::new(false);
pub static u_str_f: J<JStr> = J::new(JStr::NULL);
pub static u_ai_D: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_E: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_aai_e: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_str_g: J<JStr> = J::new(JStr::NULL);
pub static u_astr_b: J<Arr<JStr>> = J::new(Arr::<JStr>::NULL);
pub static u_str_h: J<JStr> = J::new(JStr::NULL);
pub static u_i_bH: J<i32> = J::new(0);
pub static u_i_bI: J<i32> = J::new(0);
pub static u_ai_F: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_b_b: J<i8> = J::new(0);
pub static u_ai_G: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_H: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_I: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_J: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_K: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_L: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_M: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_N: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_O: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_P: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_Q: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_R: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_G: J<bool> = J::new(false);
pub static u_i_bJ: J<i32> = J::new(0);
pub static u_z_H: J<bool> = J::new(false);
pub static u_i_bK: J<i32> = J::new(0);
pub static u_aai_f: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_aai_g: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_i_bL: J<i32> = J::new(0);
pub static u_i_bM: J<i32> = J::new(0);
pub static u_i_bN: J<i32> = J::new(0);
pub static u_i_bO: J<i32> = J::new(0);
pub static u_i_bP: J<i32> = J::new(0);
pub static u_ai_S: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_T: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_bQ: J<i32> = J::new(0);
pub static u_i_bR: J<i32> = J::new(0);
pub static u_str_i: J<JStr> = J::new(JStr::NULL);
pub static u_ai_U: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_V: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_W: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_X: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_bS: J<i32> = J::new(0);
pub static u_i_bT: J<i32> = J::new(0);
pub static u_ai_Y: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_Z: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_aa: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_bU: J<i32> = J::new(0);
pub static u_z_I: J<bool> = J::new(false);
pub static u_str_j: J<JStr> = J::new(JStr::NULL);
pub static u_str_k: J<JStr> = J::new(JStr::NULL);
pub static u_i_bV: J<i32> = J::new(0);
pub static u_z_J: J<bool> = J::new(false);
pub static u_i_bW: J<i32> = J::new(0);
pub static u_i_bX: J<i32> = J::new(0);
pub static u_i_bY: J<i32> = J::new(0);
pub static u_i_bZ: J<i32> = J::new(0);
pub static u_ai_ab: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_ca: J<i32> = J::new(0);
pub static u_i_cb: J<i32> = J::new(0);
pub static u_i_cc: J<i32> = J::new(0);
pub static u_i_cd: J<i32> = J::new(0);
pub static u_i_ce: J<i32> = J::new(0);
pub static u_z_K: J<bool> = J::new(false);
pub static u_ai_ac: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_ad: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_L: J<bool> = J::new(false);
pub static DYNAMIC_ROAD_OBJECTS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_M: J<bool> = J::new(false);
pub const u_i_cf: i32 = 682;
pub static u_aai_h: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_aai_i: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_i_cg: J<i32> = J::new(0);
pub static u_ai_d: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_a: J<bool> = J::new(false);
pub static u_aai_j: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_aaai_c: J<Arr<Arr<Arr<i32>>>> = J::new(Arr::<Arr<Arr<i32>>>::NULL);
pub static u_ai_ae: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_O: J<bool> = J::new(false);
pub static u_aas_a: J<Arr<Arr<i16>>> = J::new(Arr::<Arr<i16>>::NULL);
pub static u_as_d: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_as_e: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_aaab_a: J<Arr<Arr<Arr<i8>>>> = J::new(Arr::<Arr<Arr<i8>>>::NULL);
pub static u_as_f: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_aas_b: J<Arr<Arr<i16>>> = J::new(Arr::<Arr<i16>>::NULL);
pub static u_as_g: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_aab_a: J<Arr<Arr<i8>>> = J::new(Arr::<Arr<i8>>::NULL);
pub static u_ab_g: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_ab_h: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_aab_b: J<Arr<Arr<i8>>> = J::new(Arr::<Arr<i8>>::NULL);
pub static u_aab_c: J<Arr<Arr<i8>>> = J::new(Arr::<Arr<i8>>::NULL);
pub static u_aab_d: J<Arr<Arr<i8>>> = J::new(Arr::<Arr<i8>>::NULL);
pub static u_aab_e: J<Arr<Arr<i8>>> = J::new(Arr::<Arr<i8>>::NULL);
pub static u_aaai_d: J<Arr<Arr<Arr<i32>>>> = J::new(Arr::<Arr<Arr<i32>>>::NULL);
pub static u_as_h: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_aas_c: J<Arr<Arr<i16>>> = J::new(Arr::<Arr<i16>>::NULL);
pub static u_aas_d: J<Arr<Arr<i16>>> = J::new(Arr::<Arr<i16>>::NULL);
pub static u_as_i: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_ai_af: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_ch: J<i32> = J::new(0);
pub const SHARP_CURVE_ANGLE: i32 = 227;
pub const DRIFT_CAMERA_YAW_MIN: i32 = 28;
pub const DRIFT_CAMERA_YAW_MAX: i32 = 85;
pub const DRIFT_CAMERA_YAW_DEFAULT: i32 = 56;
pub const MAX_HEADING_ANGLE: i32 = 142;
pub const CRASH_SPIN_ANGLE_AT_HIGH_SPEED: i32 = 17;
pub const CRASH_SPIN_ANGLE_AT_LOW_SPEED: i32 = 11;
pub static CRASH_SPIN_HIGH_SPEED: J<i32> = J::new(0);
pub static CRASH_SPIN_LOW_SPEED: J<i32> = J::new(0);
pub const ANGLE_UNITS_PER_RADIAN: i32 = 325;
pub static STEERING_ASSIST_GAIN: J<i32> = J::new(0);
pub static STEERING_GAIN: J<i32> = J::new(0);
pub static STEER_GAIN_HIGH_SPEED: J<i32> = J::new(0);
pub static STEER_GAIN_MID_SPEED: J<i32> = J::new(0);
pub static MIN_PLAYER_SPEED: J<i32> = J::new(0);
pub static SURFACE_TYPES: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub const STEER_ANGLE_LIMIT: i32 = 142;
pub const STRAIGHT_STEER_LIMIT_LOW_SPEED: i32 = 108;
pub const STRAIGHT_STEER_LIMIT_MID_SPEED: i32 = 56;
pub const STRAIGHT_STEER_LIMIT_HIGH_SPEED: i32 = 28;
pub const STRAIGHT_STEER_MIN_NUDGE: i32 = 5;
pub static AI_SKILL_TABLE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static CAMERA_LAG_MIN: J<i32> = J::new(0);
pub static CAMERA_LAG_RELEASE_RATE: J<i32> = J::new(0);
pub static CAMERA_LAG_GROW_RATE: J<i32> = J::new(0);
pub static CAMERA_LAG_ACCEL_DIVISOR: J<i32> = J::new(0);
pub static CAMERA_LAG_PULL_SCALE: J<i32> = J::new(0);
pub static SHAKE_DURATION_SIDE_HIT: J<i32> = J::new(0);
pub static SHAKE_DURATION_HEAVY: J<i32> = J::new(0);
pub static SHAKE_DURATION_LIGHT: J<i32> = J::new(0);
pub static SCREEN_WIDTH: J<i32> = J::new(0);
pub static SCREEN_HEIGHT: J<i32> = J::new(0);
pub static SCREEN_BOTTOM: J<i32> = J::new(0);
pub static SCREEN_CENTER_X: J<i32> = J::new(0);
pub static u_i_ct: J<i32> = J::new(0);
pub static u_i_cu: J<i32> = J::new(0);
pub static u_i_cv: J<i32> = J::new(0);
pub static u_i_cw: J<i32> = J::new(0);
pub static u_i_cx: J<i32> = J::new(0);
pub static u_i_cy: J<i32> = J::new(0);
pub static u_ai_ag: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_cz: J<i32> = J::new(0);
pub static u_ox_a: J<Ref<sound_manager::SoundManager>> = J::new(Ref::<sound_manager::SoundManager>::NULL);
pub static u_z_P: J<bool> = J::new(false);
pub static u_z_Q: J<bool> = J::new(false);
pub static u_i_cA: J<i32> = J::new(0);
pub static u_i_D: J<i32> = J::new(0);
pub static u_i_cB: J<i32> = J::new(0);
pub static u_i_cC: J<i32> = J::new(0);
pub static u_ai_ah: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_cD: J<i32> = J::new(0);
pub static u_i_cE: J<i32> = J::new(0);
pub static u_i_cF: J<i32> = J::new(0);
pub static u_ai_ai: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_cG: J<i32> = J::new(0);
pub static TIME_ATTACK_ZONE_START: J<i32> = J::new(0);
pub static TIME_ATTACK_ZONE_END: J<i32> = J::new(0);
pub static TIME_ATTACK_MEDAL_TIMES: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static TIME_ATTACK_TIME: J<i32> = J::new(0);
pub static HAS_NO_RECORD_YET: J<bool> = J::new(false);
pub static DRIFT_ZONE_START: J<i32> = J::new(0);
pub static DRIFT_ZONE_END: J<i32> = J::new(0);
pub static DRIFT_MEDAL_SCORES: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static DRIFT_SCORE: J<i32> = J::new(0);
pub static STOP_AND_GO_PHASE_TIME1: J<i32> = J::new(0);
pub static STOP_AND_GO_PHASE_TIME2: J<i32> = J::new(0);
pub static STOP_AND_GO_PENALTY_COOLDOWN: J<i32> = J::new(0);
pub static STOP_AND_GO_PENALTY_TIME: J<i32> = J::new(0);
pub static STOP_AND_GO_LIGHT_FRAME: J<i32> = J::new(0);
pub static STOP_AND_GO_PHASE_TIMER: J<i32> = J::new(0);
pub static IS_STOP_AND_GO_PENALTY_ACTIVE: J<bool> = J::new(false);
pub static STOP_AND_GO_BEST_SCORE: J<i32> = J::new(0);
pub static STOP_AND_GO_VIOLATION_COUNT: J<i32> = J::new(0);
pub static STOP_AND_GO_TIME: J<i32> = J::new(0);
pub static LAST_BUT_NOT_LEAST_SCORE: J<i32> = J::new(0);
pub static LAST_BUT_NOT_LEAST_BEST_SCORE: J<i32> = J::new(0);
pub static LAST_BUT_NOT_LEAST_POINTS_BY_POSITION: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static LAST_BUT_NOT_LEAST_TICK_MS: J<i64> = J::new(0);
pub static TUTORIAL_RING_BASE: J<i32> = J::new(0);
pub static TUTORIAL_STEP: J<i32> = J::new(0);
pub static IS_FIRE_HELD_AT_START: J<i32> = J::new(0);
pub const TUTORIAL_STEP_DONE_TIME: i32 = 0x1f4000;
pub static EVENT_ZONE_START_EVENT9: J<i32> = J::new(0);
pub static EVENT_ZONE_END_EVENT9: J<i32> = J::new(0);
pub static MEDAL_TIMES_EVENT9: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static MAYBE_EVENT_TIMER_EVENT9: J<i32> = J::new(0);
pub static EVENT_TIMER_EVENT10: J<i32> = J::new(0);
pub static EVENT_PHASE_TIMER_EVENT10: J<i32> = J::new(0);
pub static EVENT_COUNTER_EVENT10: J<i32> = J::new(0);
pub static MEDAL_TIMES_EVENT10: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static EVENT_STATE_EVENT10: J<i32> = J::new(0);
pub static EVENT_ZONE_START_EVENT11: J<i32> = J::new(0);
pub static EVENT_ZONE_END_EVENT11: J<i32> = J::new(0);
pub static IS_TUTORIAL_RACE: J<bool> = J::new(false);
pub static UNLOCKED_DRIVER_FLAGS: J<i32> = J::new(0);
pub static UNLOCKED_TRACK_FLAGS: J<i32> = J::new(0);
pub static UNLOCKED_CLASS_FLAGS: J<i32> = J::new(0);
pub static COMPLETED_CUP_FLAGS: J<i32> = J::new(0);
pub static UNLOCKED_CUP_FLAGS: J<i32> = J::new(0);
pub static UNUSED_SAVED_INTS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static NEWLY_UNLOCKED_TRACKS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static UNLOCKED_TRACK_MESSAGE_INDEX: J<i32> = J::new(0);
pub static UNLOCKED_DRIVER_MESSAGE_INDEX: J<i32> = J::new(0);
pub static NEWLY_UNLOCKED_DRIVERS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static CUP_MEDAL_FLAGS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static NEW_CUP_FLAGS: J<i32> = J::new(0);
pub static RACE_TRACK_SLOT: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static RACE_TRACK_INDEX: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static RACE_TRACK_NAMES: J<Arr<JStr>> = J::new(Arr::<JStr>::NULL);
pub static RACE_THUMBNAIL_FRAME: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static RACE_SECONDARY_IMAGE_FRAME: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static RACE_VARIANT_INDEX: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static RACE_MODE_NAMES: J<Arr<JStr>> = J::new(Arr::<JStr>::NULL);
pub static RACE_MODE_HINTS: J<Arr<JStr>> = J::new(Arr::<JStr>::NULL);
pub static RACE_EVENT_TYPE: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static CURRENT_RACE_INDEX: J<i32> = J::new(0);
pub static RACE_COUNT: J<i32> = J::new(0);
pub static SELECTED_EVENT_CATEGORY: J<i32> = J::new(0);
pub static RING_LIMIT: J<i32> = J::new(0);
pub static CHEAT_CODE_KEYS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static DEBUG_TOGGLE: J<bool> = J::new(false);
pub static DEBUG_CODE_KEYS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static DEBUG_CODE_PROGRESS: J<i32> = J::new(0);
pub static ARE_DEBUG_KEYS_ENABLED: J<bool> = J::new(false);
pub static ITEM_CHEAT_PREFIX_KEYS: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static CHEAT_CODE_PROGRESS: J<i32> = J::new(0);
pub static ARE_CHEATS_ENABLED: J<bool> = J::new(false);
pub static IS_INSTANT_FINISH_ARMED: J<bool> = J::new(false);
pub static IS_INSTANT_FINISH_LOCKED: J<bool> = J::new(false);
pub static INTRO_CAMERA_PATHS: J<Arr<Arr<i16>>> = J::new(Arr::<Arr<i16>>::NULL);
pub static INTRO_PATH_INDEX: J<i32> = J::new(0);
pub static INTRO_KEYFRAME: J<i32> = J::new(0);
pub static IS_VIBRATION_ENABLED: J<bool> = J::new(false);
pub static NUMBER_BUFFER: J<StringBuffer> = J::new(StringBuffer::NULL);
pub static START_BOOST_MAX_CHARGE: J<i32> = J::new(0);
pub static COUNTDOWN_TIMER_MS: J<i32> = J::new(0);
pub static START_COUNTDOWN_REMAINING_MS: J<i32> = J::new(0);
pub static COUNTDOWN_SOUND_TIMER_MS: J<i32> = J::new(0);
pub static START_BOOST_CHARGE: J<i32> = J::new(0);
pub static k_z_L: J<bool> = J::new(false);
pub static k_z_M: J<bool> = J::new(false);
pub static k_z_N: J<bool> = J::new(false);
pub static k_ai_ae: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_af: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_i_ci: J<i32> = J::new(0);
pub static k_i_fN: J<i32> = J::new(0);
pub static k_i_cj: J<i32> = J::new(0);
pub static k_i_ck: J<i32> = J::new(0);
pub static k_i_cl: J<i32> = J::new(0);
pub static k_i_cm: J<i32> = J::new(0);
pub static k_i_cn: J<i32> = J::new(0);
pub static k_i_co: J<i32> = J::new(0);
pub static k_i_cp: J<i32> = J::new(0);
pub static k_i_cq: J<i32> = J::new(0);
pub static k_aaas_b: J<Arr<Arr<Arr<i16>>>> = J::new(Arr::<Arr<Arr<i16>>>::NULL);
pub static k_ai_ba: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_i_fO: J<i32> = J::new(0);
pub static k_i_fP: J<i32> = J::new(0);
pub static k_i_fQ: J<i32> = J::new(0);
pub static k_i_fR: J<i32> = J::new(0);
pub static k_i_fS: J<i32> = J::new(0);
pub static k_as_p: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static k_i_cs: J<i32> = J::new(0);
pub static k_i_ct: J<i32> = J::new(0);
pub static k_as_i: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static MOVING_HAZARD_ANIMATOR: J<Ref<sprite_animator::SpriteAnimator>> = J::new(Ref::<sprite_animator::SpriteAnimator>::NULL);
pub static u_aop_a: J<Arr<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>> =
    J::new(Arr::<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>::NULL);
pub static u_i_S: J<i32> = J::new(0);
pub static u_i_T: J<i32> = J::new(0);
pub static u_i_dL: J<i32> = J::new(0);
pub static u_i_dM: J<i32> = J::new(0);
pub static u_i_U: J<i32> = J::new(0);
pub static u_i_V: J<i32> = J::new(0);
pub static u_aai_k: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_aimage_a: J<Arr<Image>> = J::new(Arr::<Image>::NULL);
pub static u_image_a: J<Image> = J::new(Image::NULL);
pub static u_ai_ax: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_dN: J<i32> = J::new(0);
pub static u_i_dO: J<i32> = J::new(0);
pub static u_z_aa: J<bool> = J::new(false);
pub static u_i_W: J<i32> = J::new(0);
pub static u_i_X: J<i32> = J::new(0);
pub static u_i_Y: J<i32> = J::new(0);
pub static u_ab_o: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_as_l: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_ab_p: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_ai_ay: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_az: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_dP: J<i32> = J::new(0);
pub static u_i_dQ: J<i32> = J::new(0);
pub static u_i_dR: J<i32> = J::new(0);
pub static u_i_dS: J<i32> = J::new(0);
pub static u_ai_aA: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_aB: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_ab: J<bool> = J::new(false);
pub static u_ai_aC: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_dT: J<i32> = J::new(0);
pub static u_i_dU: J<i32> = J::new(0);
pub static RESULT_LATERAL: J<i32> = J::new(0);
pub static RESULT_PROGRESS: J<i32> = J::new(0);
pub static RESULT_SEGMENT: J<i32> = J::new(0);
pub static CONVERTED_LATERAL: J<i32> = J::new(0);
pub static CONVERTED_PROGRESS: J<i32> = J::new(0);
pub const u_i_dV: i32 = 0x7f000;
pub static u_i_dW: J<i32> = J::new(0);
pub static u_i_dX: J<i32> = J::new(0);
pub const u_i_dY: i32 = 381;
pub static u_i_dZ: J<i32> = J::new(0);
pub static u_aaai_e: J<Arr<Arr<Arr<i32>>>> = J::new(Arr::<Arr<Arr<i32>>>::NULL);
pub static u_i_ea: J<i32> = J::new(0);
pub static u_i_ae: J<i32> = J::new(0);
pub static u_i_af: J<i32> = J::new(0);
pub static u_i_eb: J<i32> = J::new(0);
pub static u_i_ec: J<i32> = J::new(0);
pub static u_z_ac: J<bool> = J::new(false);
pub static u_i_ed: J<i32> = J::new(0);
pub static u_i_ag: J<i32> = J::new(0);
pub static u_i_ah: J<i32> = J::new(0);
pub const u_i_ee: i32 = -1;
pub const u_i_ef: i32 = -1;
pub static u_i_eg: J<i32> = J::new(-1);
pub static u_i_eh: J<i32> = J::new(-1);
pub static u_i_ei: J<i32> = J::new(-1);
pub static u_i_ej: J<i32> = J::new(-1);
pub static u_i_ek: J<i32> = J::new(-1);
pub static u_i_el: J<i32> = J::new(-1);
pub static u_i_em: J<i32> = J::new(-1);
pub static u_i_en: J<i32> = J::new(-1);
pub static u_z_ad: J<bool> = J::new(false);
pub static u_ai_aD: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_ae: J<bool> = J::new(false);
pub static u_z_af: J<bool> = J::new(false);
pub static u_z_ag: J<bool> = J::new(false);
pub static u_z_ah: J<bool> = J::new(false);
pub static u_aai_l: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_ai_aE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_eo: J<i32> = J::new(8);
pub static u_i_ep: J<i32> = J::new(0);
pub static u_aai_m: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_ai_aF: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_z_ai: J<bool> = J::new(false);
pub static u_aai_n: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_z_aj: J<bool> = J::new(false);
pub static u_aai_o: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_i_eq: J<i32> = J::new(-1);
pub static u_aai_p: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_aai_q: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_aai_r: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_ai_aG: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_aai_s: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static u_i_er: J<i32> = J::new(5);
pub static u_i_es: J<i32> = J::new(5);
pub static u_i_eu: J<i32> = J::new(0);
pub static u_z_ak: J<bool> = J::new(false);
pub static u_z_e: J<bool> = J::new(false);
pub static u_str_l: J<JStr> = J::new(JStr::NULL);
pub static u_aimage_b: J<Arr<Image>> = J::new(Arr::<Image>::NULL);
pub static u_aol_c: J<Arr<Ref<animated_sprite::AnimatedSprite>>> = J::new(Arr::<Ref<animated_sprite::AnimatedSprite>>::NULL);
pub static MENU_SPRITES: J<Arr<Ref<animated_sprite::AnimatedSprite>>> = J::new(Arr::<Ref<animated_sprite::AnimatedSprite>>::NULL);
pub static u_aol_b: J<Arr<Ref<animated_sprite::AnimatedSprite>>> = J::new(Arr::<Ref<animated_sprite::AnimatedSprite>>::NULL);
pub static u_z_am: J<bool> = J::new(false);
pub static MAYBE_CAMERA_PRESET_PARAM: J<i32> = J::new(0);
pub static APPLIED_CAMERA_HEIGHT: J<i32> = J::new(0);
pub static TARGET_CAMERA_YAW: J<i32> = J::new(0);
pub static PREVIOUS_CAMERA_YAW: J<i32> = J::new(0);
pub static CAMERA_YAW: J<i32> = J::new(0);
pub static CAMERA_YAW_EXTRA: J<i32> = J::new(0);
pub static CAMERA_PITCH: J<i32> = J::new(0);
pub static CAMERA_PITCH_OFFSET: J<i32> = J::new(0);
pub static CAMERA_SEGMENT: J<i32> = J::new(0);
pub static CAMERA_PROGRESS: J<i32> = J::new(0);
pub static CAMERA_LATERAL: J<i32> = J::new(0);
pub static MAYBE_SMOOTHED_PLAYER_VALUE: J<i32> = J::new(0);
pub static BACKGROUND_YAW_ACCUM: J<i32> = J::new(0);
pub static BACKGROUND_PITCH_ACCUM: J<i32> = J::new(0);
pub static MAYBE_CAMERA_PRESET: J<i32> = J::new(0);
pub static CAMERA_HEIGHT: J<i32> = J::new(0);
pub static CAMERA_DISTANCE_BEHIND: J<i32> = J::new(0);
pub static MAYBE_BOOST_CAMERA_LAG: J<i32> = J::new(0);
pub static LAP_COUNT: J<i32> = J::new(0);
pub static k_ai_al: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_as_j: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static k_ai_am: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_aimage_c: J<Arr<Image>> = J::new(Arr::<Image>::NULL);
pub static k_i_dG: J<i32> = J::new(0);
pub static k_i_dH: J<i32> = J::new(0);
pub static k_i_dI: J<i32> = J::new(0);
pub static k_aaimage_a: J<Arr<Arr<Image>>> = J::new(Arr::<Arr<Image>>::NULL);
pub static ROAD_HALF_WIDTH: J<i32> = J::new(0);
pub static SHOULDER_WIDTH: J<i32> = J::new(0);
pub static MAYBE_OVERLAY_COLOR: J<i32> = J::new(0);
pub static LANE_DIVISIONS: J<i8> = J::new(0);
pub static k_as_k: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static LANE_WIDTH: J<i32> = J::new(0);
pub static SEGMENT_COUNT: J<i32> = J::new(0);
pub static TOTAL_SEGMENTS: J<i32> = J::new(0);
pub static OBJECT_SLOTS_PER_SEGMENT: J<i32> = J::new(0);
pub static SEGMENT_CURVE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SEGMENT_SLOPE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SEGMENT_ROAD_FLAGS: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static TRACK_LONG_TABLE_A: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static TRACK_LONG_PAIR_TABLE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static MAYBE_BRANCH_TABLE_A: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static MAYBE_BRANCH_TABLE_B: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static TRACK_NAME_TEXT_IDS: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_B: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_C: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_D: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_E: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_F: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_G: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_H: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_I: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static TRACK_INFO_J: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static EVENT_PARAMS: J<Arr<Arr<Arr<i32>>>> = J::new(Arr::<Arr<Arr<i32>>>::NULL);
pub static EVENT_LAP_BONUS: J<Arr<Arr<Arr<i32>>>> = J::new(Arr::<Arr<Arr<i32>>>::NULL);
pub static EVENT_LAP_BONUS_COUNT: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static EVENT_COLLECTIBLES: J<Arr<Arr<Arr<i32>>>> = J::new(Arr::<Arr<Arr<i32>>>::NULL);
pub static EVENT_COLLECTIBLE_COUNT: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static EVENT_EXTRA_INTS: J<Arr<Arr<Arr<i32>>>> = J::new(Arr::<Arr<Arr<i32>>>::NULL);
pub static EVENT_EXTRA_INT_COUNT: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static EVENTS_BY_TYPE: J<Arr<Arr<Arr<i8>>>> = J::new(Arr::<Arr<Arr<i8>>>::NULL);
pub static SLOT_SEGMENT_INDEX: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SLOT_CAMERA_X: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SLOT_CAMERA_DEPTH: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static MAYBE_SLOT_CAMERA_Y: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SLOT_DIR_X: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SLOT_DIR_Z: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SLOT_DIR_Y: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aA: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aB: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aC: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aD: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_as_l: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static k_aaos_a: J<Arr<Arr<Ref<race_entity::RaceEntity>>>> = J::new(Arr::<Arr<Ref<race_entity::RaceEntity>>>::NULL);
pub static k_i_dQ: J<i32> = J::new(0);
pub static k_ai_aE: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aF: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aG: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aH: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aI: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aJ: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_i_dR: J<i32> = J::new(0);
pub static k_ai_aK: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_aaas_a: J<Arr<Arr<Arr<i16>>>> = J::new(Arr::<Arr<Arr<i16>>>::NULL);
pub static k_aas_f: J<Arr<Arr<i16>>> = J::new(Arr::<Arr<i16>>::NULL);
pub static k_i_dS: J<i32> = J::new(0);
pub static k_ai_aL: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_aai_E: J<Arr<Arr<i32>>> = J::new(Arr::<Arr<i32>>::NULL);
pub static k_ab_j: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static k_i_dT: J<i32> = J::new(0);
pub static k_ai_aM: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aN: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ai_aO: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ab_k: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static k_i_dU: J<i32> = J::new(0);
pub static k_i_dV: J<i32> = J::new(0);
pub static k_ab_l: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static k_as_m: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static k_as_n: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static k_ab_m: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static k_ab_n: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static k_ai_aP: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static k_ab_o: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static k_ab_p: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static k_ai_aQ: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static SEGMENT_ROADSIDE_IMAGE: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_i_eN: J<i32> = J::new(0);
pub static u_i_eO: J<i32> = J::new(0);
pub static u_i_eP: J<i32> = J::new(0);
pub static u_i_eQ: J<i32> = J::new(0);
pub static u_i_eR: J<i32> = J::new(0);
pub static u_i_eS: J<i32> = J::new(0);
pub static u_i_eT: J<i32> = J::new(0);
pub static u_i_eU: J<i32> = J::new(0);
pub static u_i_eV: J<i32> = J::new(0);
pub static u_i_eW: J<i32> = J::new(0);
pub static u_i_eX: J<i32> = J::new(0);
pub static u_i_eY: J<i32> = J::new(0);
pub static u_i_eZ: J<i32> = J::new(0);
pub static u_i_fa: J<i32> = J::new(0);
pub static u_i_fb: J<i32> = J::new(0);
pub static u_ai_bc: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_fc: J<i32> = J::new(0);
pub static PLAYER_RACER: J<Ref<race_entity::RaceEntity>> = J::new(Ref::<race_entity::RaceEntity>::NULL);
pub static POST_DRIFT_LEAN_FRAME: J<i32> = J::new(0);
pub static POST_DRIFT_LEAN_DIRECTION: J<i32> = J::new(0);
pub static RACERS: J<Arr<Ref<race_entity::RaceEntity>>> = J::new(Arr::<Ref<race_entity::RaceEntity>>::NULL);
pub static ITEM_PROJECTILES: J<Arr<Ref<race_entity::RaceEntity>>> = J::new(Arr::<Ref<race_entity::RaceEntity>>::NULL);
pub static RACER_GRID_ORDER: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static RACE_START_PHASE: J<i32> = J::new(0);
pub static PLAYER_SPRITE_ID: J<i32> = J::new(0);
pub static PLAYER_SECONDARY_SPRITE_ID: J<i32> = J::new(0);
pub static IS_SHARP_CURVE_AHEAD: J<bool> = J::new(false);
pub static IS_RACE_LOADED: J<bool> = J::new(false);
pub static FRAME_DELTA_FIXED: J<i32> = J::new(0);
pub static RACE_FRAME_COUNT: J<i32> = J::new(0);
pub static u_az_a: J<Arr<bool>> = J::new(Arr::<bool>::NULL);
pub static u_ai_be: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_az_b: J<Arr<bool>> = J::new(Arr::<bool>::NULL);
pub static u_az_c: J<Arr<bool>> = J::new(Arr::<bool>::NULL);
pub static u_ai_r: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ol_a: J<Ref<animated_sprite::AnimatedSprite>> = J::new(Ref::<animated_sprite::AnimatedSprite>::NULL);
pub static u_ai_s: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_aD: J<i32> = J::new(0);
pub static u_i_fg: J<i32> = J::new(0);
pub static u_i_fh: J<i32> = J::new(0);
pub static u_j_d: J<i64> = J::new(0);
pub static u_i_aE: J<i32> = J::new(0);
pub static DRIFT_CAMERA_YAW: J<i32> = J::new(0);
pub static u_i_fi: J<i32> = J::new(0);
pub static u_i_aG: J<i32> = J::new(0);
pub static u_i_fj: J<i32> = J::new(0);
pub static u_i_fk: J<i32> = J::new(0);
pub static u_i_fl: J<i32> = J::new(0);
pub static u_i_fm: J<i32> = J::new(0);
pub static u_i_fn: J<i32> = J::new(0);
pub static u_i_fo: J<i32> = J::new(0);
pub static u_i_fp: J<i32> = J::new(0);
pub static u_i_fq: J<i32> = J::new(0);
pub static u_i_fr: J<i32> = J::new(0);
pub static u_i_fs: J<i32> = J::new(0);
pub static u_i_ft: J<i32> = J::new(0);
pub static u_i_fu: J<i32> = J::new(0);
pub static u_i_fv: J<i32> = J::new(0);
pub static u_i_fw: J<i32> = J::new(0);
pub static IS_RACE_FINISHED: J<bool> = J::new(false);
pub static u_z_ao: J<bool> = J::new(false);
pub static u_ai_bf: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_ai_bg: J<Arr<i32>> = J::new(Arr::<i32>::NULL);
pub static u_i_fx: J<i32> = J::new(0);
pub static u_z_ap: J<bool> = J::new(false);
pub static u_i_fy: J<i32> = J::new(0);
pub static u_i_fz: J<i32> = J::new(0);
pub static u_z_aq: J<bool> = J::new(false);
pub static u_i_fA: J<i32> = J::new(0);
pub static u_i_fB: J<i32> = J::new(0);
pub static u_i_fC: J<i32> = J::new(0);
pub static u_i_fD: J<i32> = J::new(0);
pub static u_i_fE: J<i32> = J::new(0);
pub static WEATHER_INTENSITY: J<i32> = J::new(0);
pub static u_i_fF: J<i32> = J::new(0);
pub static u_as_q: J<Arr<i16>> = J::new(Arr::<i16>::NULL);
pub static u_i_fG: J<i32> = J::new(0);
pub static u_z_as: J<bool> = J::new(true);
pub static u_ab_u: J<Arr<i8>> = J::new(Arr::<i8>::NULL);
pub static u_i_fH: J<i32> = J::new(0);
pub static u_i_fI: J<i32> = J::new(0);
pub static u_ai_bh: J<Arr<i32>> = J::new(Arr::<i32>::NULL);

pub fn init_statics() {
    u_graphics_b.set(ucls_t::u_graphics_a.get());
    u_ai_x.set(Arr::<i32>::new(u_i_bv.assign(device_config::SCREEN_WIDTH.get())));
    u_i_bz.set(milli_to_fixed(500));
    u_i_bB.set(device_config::SCREEN_HEIGHT.get() - 28 * device_config::SCREEN_HEIGHT.get() / 320);
    u_ai_A.set(Arr::of(vec![150, 35, 33, 34, 82, 41]));
    u_ai_B.set(Arr::of(vec![17, 46, 30, 31, 32, 7]));
    u_ai_C.set(Arr::of(vec![158, 160, 159, 162, 163, 164]));
    u_str_f.set(JStr::NULL);
    u_ai_D.set(Arr::of(vec![7, 6]));
    u_ai_E.set(Arr::of(vec![16, 17]));
    u_aai_e.set(Arr::of(vec![Arr::of(vec![60, 61, 62, 63, 65, 66])]));
    u_ai_F.set(Arr::of(vec![93, 94, 102, 98, 97, 96]));
    u_ai_G.set(Arr::of(vec![194, 195, 196, 198]));
    u_ai_H.set(Arr::of(vec![14, 14, 14, 14]));
    u_ai_I.set(Arr::of(vec![170, 171, 172, 173]));
    u_ai_J.set(Arr::of(vec![197, 30, 193, 192, 157]));
    u_ai_K.set(Arr::of(vec![18, 18, 14, 15, 45]));
    u_ai_L.set(Arr::of(vec![166, 165, 167, 168, 169]));
    u_ai_M.set(Arr::of(vec![14, 14, 14]));
    u_ai_N.set(Arr::of(vec![68, 69, 70]));
    u_ai_O.set(Arr::of(vec![200, 201, 202, 203]));
    u_ai_P.set(Arr::<i32>::new(6));
    u_ai_Q.set(Arr::<i32>::new(6));
    u_ai_R.set(Arr::of(vec![8, 6, 4, 3, 2, 1]));
    u_aai_f.set(Arr::of(vec![Arr::of(vec![71, 72, 73, 74])]));
    u_aai_g.set(Arr::of(vec![Arr::of(vec![0, 1, 2]), Arr::of(vec![1, 2, 3]), Arr::of(vec![2, 3, 4]), Arr::of(vec![3, 4, 5])]));
    u_ai_S.set(Arr::of(vec![12, 148, 16]));
    u_ai_T.set(Arr::of(vec![59, 60]));
    u_ai_U.set(Arr::of(vec![1, 5, 2, 3, 6, 8]));
    u_ai_V.set(Arr::of(vec![-1, 9, 34, 35, 8, 7]));
    u_ai_W.set(Arr::of(vec![1, 2, 3, 6, 8]));
    u_ai_X.set(Arr::of(vec![-1, 34, 35, 8, 7]));
    u_ai_Y.set(Arr::of(vec![59, 60]));
    u_ai_Z.set(Arr::of(vec![92, 66, 22]));
    u_ai_aa.set(Arr::of(vec![66, 22]));
    u_i_bW.set(milli_to_fixed(1000));
    u_ai_ab.set(Arr::<i32>::new(6));
    u_ai_ac.set(Arr::<i32>::new(6));
    u_ai_ad.set(Arr::<i32>::new(6));
    u_ai_ae.set(Arr::of(vec![36, 37, 38]));
    CRASH_SPIN_HIGH_SPEED.set(kmh_to_fixed_meters_per_second(300));
    CRASH_SPIN_LOW_SPEED.set(kmh_to_fixed_meters_per_second(80));
    STEERING_ASSIST_GAIN.set((game_engine::FIXED_ONE.get() << 2) / 10);
    STEERING_GAIN.set(game_engine::FIXED_ONE.get() * 15 / 10);
    STEER_GAIN_HIGH_SPEED.set(kmh_to_fixed_meters_per_second(320));
    STEER_GAIN_MID_SPEED.set(kmh_to_fixed_meters_per_second(200));
    MIN_PLAYER_SPEED.set(kmh_to_fixed_meters_per_second(20));
    SURFACE_TYPES.set(Arr::of(vec![
        Arr::of(vec![0xa27e61, 0xba906d, 1, 4, device_config::SCREEN_HEIGHT.get() >> 3, 90, -10, 97, 10]),
        Arr::of(vec![0x383d19, 0x515527, 2, 7, device_config::SCREEN_HEIGHT.get() >> 3, 80, -20, 94, -10]),
        Arr::of(vec![0x505050, 0x404040, 0, -1, device_config::SCREEN_HEIGHT.get() >> 3, 100, 0, 100, 0]),
        Arr::of(vec![0x849ea4, 0xc3cdce, 3, 1, device_config::SCREEN_HEIGHT.get() >> 3, 100, 0, 100, 0]),
        Arr::of(vec![0xa27e61, 0xba906d, 4, -1, device_config::SCREEN_HEIGHT.get() >> 3, 90, -10, 97, 10]),
        Arr::of(vec![0x346f7b, 0x5a767c, 5, 10, device_config::SCREEN_HEIGHT.get() >> 3, 100, 0, 100, 0]),
        Arr::of(vec![0xa27e61, 0xba906d, 4, -1, device_config::SCREEN_HEIGHT.get() >> 3, 90, -10, 97, 10]),
    ]));
    AI_SKILL_TABLE.set(Arr::of(vec![
        100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
    ]));
    CAMERA_LAG_MIN.set(game_engine::fixed_to_int(450 * -(game_engine::FIXED_HALF.get() >> 2)));
    CAMERA_LAG_RELEASE_RATE.set(game_engine::FIXED_ONE.get() * 10 / 55);
    CAMERA_LAG_GROW_RATE.set(game_engine::FIXED_ONE.get() / 10);
    CAMERA_LAG_ACCEL_DIVISOR.set(game_engine::FIXED_ONE.get() >> 1);
    CAMERA_LAG_PULL_SCALE.set(game_engine::FIXED_ONE.get() >> 2);
    SHAKE_DURATION_SIDE_HIT.set(milli_to_fixed(400));
    SHAKE_DURATION_HEAVY.set(milli_to_fixed(800));
    SHAKE_DURATION_LIGHT.set(milli_to_fixed(250));
    SCREEN_WIDTH.set(device_config::SCREEN_WIDTH.get());
    SCREEN_HEIGHT.set(device_config::SCREEN_HEIGHT.get());
    SCREEN_BOTTOM.set(0 + SCREEN_HEIGHT.get());
    SCREEN_CENTER_X.set(0 + SCREEN_WIDTH.get() / 2);
    u_i_ct.set(0 + SCREEN_HEIGHT.get() / 2);
    u_i_cz.set(milli_to_fixed(8000));
    STOP_AND_GO_PHASE_TIME1.set(milli_to_fixed(6000));
    STOP_AND_GO_PHASE_TIME2.set(milli_to_fixed(8000));
    STOP_AND_GO_PENALTY_COOLDOWN.set(milli_to_fixed(3000));
    STOP_AND_GO_PENALTY_TIME.set(milli_to_fixed(10000));
    LAST_BUT_NOT_LEAST_POINTS_BY_POSITION.set(Arr::of(vec![1, 2, 3, 4, 5, 6]));
    UNUSED_SAVED_INTS.set(Arr::<i32>::new(6));
    CUP_MEDAL_FLAGS.set(Arr::<i32>::new(4));
    CHEAT_CODE_KEYS.set(Arr::of(vec![9, 9, 13, 15, 16]));
    DEBUG_CODE_KEYS.set(Arr::of(vec![7, 9, 13, 15, 16]));
    ITEM_CHEAT_PREFIX_KEYS.set(Arr::of(vec![7, 9]));
    START_BOOST_MAX_CHARGE.set(milli_to_fixed(1000));
    k_ai_ae.set(Arr::of(vec![milli_to_fixed(400)]));
    k_ai_af.set(Arr::of(vec![142]));
    k_i_ct.set(milli_to_fixed(3000));
    u_ai_ax.set(Arr::of(vec![6, 6, 8, 3, 8, 2, 8, 1, 6, 6, 3, 9, 6, 4, 7, 3, 6, 4]));
    u_i_X.set(u_i_W.assign(milli_to_fixed(400)) >> 1);
    u_i_dW.set(332 * device_config::SCREEN_WIDTH.get() / 240 << device_config::FIXED_POINT_SHIFT);
    u_i_dX.set(332 * device_config::SCREEN_WIDTH.get() / 240 << device_config::FIXED_POINT_SHIFT);
    u_i_dZ.set(u_i_dX.get() / 2);
    u_i_ag.set(device_config::SCREEN_WIDTH.get());
    u_i_ah.set(device_config::SCREEN_HEIGHT.get());
    u_ai_aD.set(Arr::<i32>::new(4));
    u_ai_aF.set(Arr::<i32>::NULL);
    u_ai_bh.set(Arr::<i32>::NULL);
}

pub fn resize_statics() {
    u_ai_x.set(Arr::<i32>::new(u_i_bv.assign(device_config::SCREEN_WIDTH.get())));
    u_i_bB.set(device_config::SCREEN_HEIGHT.get() - 28 * device_config::SCREEN_HEIGHT.get() / 320);
    SURFACE_TYPES.set(Arr::of(vec![
        Arr::of(vec![0xa27e61, 0xba906d, 1, 4, device_config::SCREEN_HEIGHT.get() >> 3, 90, -10, 97, 10]),
        Arr::of(vec![0x383d19, 0x515527, 2, 7, device_config::SCREEN_HEIGHT.get() >> 3, 80, -20, 94, -10]),
        Arr::of(vec![0x505050, 0x404040, 0, -1, device_config::SCREEN_HEIGHT.get() >> 3, 100, 0, 100, 0]),
        Arr::of(vec![0x849ea4, 0xc3cdce, 3, 1, device_config::SCREEN_HEIGHT.get() >> 3, 100, 0, 100, 0]),
        Arr::of(vec![0xa27e61, 0xba906d, 4, -1, device_config::SCREEN_HEIGHT.get() >> 3, 90, -10, 97, 10]),
        Arr::of(vec![0x346f7b, 0x5a767c, 5, 10, device_config::SCREEN_HEIGHT.get() >> 3, 100, 0, 100, 0]),
        Arr::of(vec![0xa27e61, 0xba906d, 4, -1, device_config::SCREEN_HEIGHT.get() >> 3, 90, -10, 97, 10]),
    ]));
    SCREEN_WIDTH.set(device_config::SCREEN_WIDTH.get());
    SCREEN_HEIGHT.set(device_config::SCREEN_HEIGHT.get());
    SCREEN_BOTTOM.set(0 + SCREEN_HEIGHT.get());
    SCREEN_CENTER_X.set(0 + SCREEN_WIDTH.get() / 2);
    u_i_ct.set(0 + SCREEN_HEIGHT.get() / 2);
    u_i_dW.set(332 * device_config::SCREEN_WIDTH.get() / 240 << device_config::FIXED_POINT_SHIFT);
    u_i_dX.set(332 * device_config::SCREEN_WIDTH.get() / 240 << device_config::FIXED_POINT_SHIFT);
    u_i_dZ.set(u_i_dX.get() / 2);
    u_i_ag.set(device_config::SCREEN_WIDTH.get());
    u_i_ah.set(device_config::SCREEN_HEIGHT.get());
}

#[derive(Default)]
pub struct RacingGame {
    pub k_j_a: J<i64>,
}

impl RacingGame {
    pub fn alloc() -> Ref<RacingGame> {
        Ref::from(RacingGame::default())
    }
}

pub fn read_sound_question_property() {
    HAS_SOUND_QUESTION.set(true);
    if attempt(|| {
        let mut text: JStr = JStr::NULL;
        if !({
            text = gloft_sora::get_app_property(jstr("HAS-SOUND-QUESTION"));
            text.clone()
        })
        .is_null()
        {
            text = text.trim();
        }
        if !text.is_null() && text.length() != 0 && text.compare_to(jstr("0")) == 0 {
            HAS_SOUND_QUESTION.set(false);
        }
    })
    .is_err()
    {}
}

pub fn um_e_320(var0: i32) {
    u_i_ba.set(var0);
    u_z_m.set(true);
}

pub fn um_f_331(var0: i32) {
    'sw1: {
        'case1_33: {
            'case1_32: {
                'case1_31: {
                    'case1_30: {
                        'case1_29: {
                            'case1_28: {
                                'case1_27: {
                                    'case1_26: {
                                        'case1_25: {
                                            'case1_24: {
                                                'case1_23: {
                                                    'case1_22: {
                                                        'case1_21: {
                                                            'case1_20: {
                                                                'case1_19: {
                                                                    'case1_18: {
                                                                        'case1_17: {
                                                                            'case1_16: {
                                                                                'case1_15: {
                                                                                    'case1_14: {
                                                                                        'case1_13: {
                                                                                            'case1_12: {
                                                                                                'case1_11: {
                                                                                                    'case1_10: {
                                                                                                        'case1_9: {
                                                                                                            'case1_8: {
                                                                                                                'case1_7: {
                                                                                                                    'case1_6: {
                                                                                                                        'case1_5: {
                                                                                                                            'case1_4: {
                                                                                                                                'case1_3: {
                                                                                                                                    'case1_2: {
                                                                                                                                        'case1_1: {
                                                                                                                                            'case1_0: {
                                                                                                                                                match GAME_STATE.get() {
-1 => break 'case1_0,
1 => break 'case1_2,
2 => break 'case1_3,
3 => break 'case1_4,
4 => break 'case1_5,
5 => break 'case1_6,
6 => break 'case1_7,
7 => break 'case1_8,
8 => break 'case1_9,
9 => break 'case1_10,
10 => break 'case1_11,
12 => break 'case1_12,
14 => break 'case1_13,
15 => break 'case1_14,
16 => break 'case1_15,
17 => break 'case1_16,
18 => break 'case1_17,
30 => break 'case1_18,
31 => break 'case1_19,
32 => break 'case1_20,
33 => break 'case1_21,
34 => break 'case1_22,
35 => break 'case1_23,
36 => break 'case1_24,
37 => break 'case1_25,
38 => break 'case1_26,
39 => break 'case1_27,
40 => break 'case1_28,
41 => break 'case1_29,
42 => break 'case1_30,
43 => break 'case1_31,
45 => break 'case1_32,
46 => break 'case1_33,
_ => break 'case1_1,
}
                                                                                                                                            }
                                                                                                                                            if var0 == 1 {
game_engine::LOOP_STATE.set(-1);
}
                                                                                                                                        }
                                                                                                                                        break 'sw1;
                                                                                                                                    }
                                                                                                                                    let var1: i32 = var0;
                                                                                                                                    if var0
                                                                                                                                        == 0
                                                                                                                                    {
                                                                                                                                        let mut bytes: Arr<i8> = Arr::<i8>::NULL;
                                                                                                                                        if ({ bytes = game_engine::load_rms(jstr("Sonic_Racing")); bytes.clone() }).is_null() {
um_T_51();
save_game_data();
let var3: bool = false;
} else if bytes.at(0) as i32 != save_record_layout::RECORD_SIZE.get() {
um_T_51();
save_game_data();
let var4: bool = false;
} else {
k_i_x.set(bytes.at(1) as i32);
UNLOCKED_DRIVER_FLAGS.set(read_int_le_2(bytes.clone(), 2));
UNLOCKED_TRACK_FLAGS.set(read_int_le_2(bytes.clone(), 6));
UNLOCKED_CLASS_FLAGS.set(read_int_le_2(bytes.clone(), 10));
k_i_cj.set(bytes.at(14) as i32);
k_i_ck.set(bytes.at(15) as i32);
COMPLETED_CUP_FLAGS.set(read_int_le_2(bytes.clone(), 16));
u_z_as.set(bytes.at(17) as i32 > 0);
UNLOCKED_CUP_FLAGS.set(read_int_le_2(bytes.clone(), 19));
for var5 in 0..6 {
UNUSED_SAVED_INTS.get().put(var5, read_int_le_2(bytes.clone(), 23 + (var5 << 2)));
}
{
let mut var6: i32 = 0;
while var6 < CUP_MEDAL_FLAGS.len() {
CUP_MEDAL_FLAGS.get().put(var6, read_int_le_2(bytes.clone(), 47 + (var6 << 2)));
var6 += 1;
}
}
NEW_CUP_FLAGS.set(read_int_le_2(bytes.clone(), save_record_layout::NEW_CUP_FLAGS_OFFSET.get()));
IS_VIBRATION_ENABLED.set(bytes.at(save_record_layout::VIBRATION_FLAG_OFFSET.get()) as i32 == 1);
let var7: bool = true;
}
                                                                                                                                        NUMBER_BUFFER.set(StringBuffer::new_0());
                                                                                                                                        u_az_a.set(Arr::<bool>::new(hd::menu_sprite_count()));
                                                                                                                                        u_ai_be.set(Arr::<i32>::new(hd::menu_sprite_count()));
                                                                                                                                        u_az_c.set(Arr::<bool>::new(hd::race_sprite_count() * 4));
                                                                                                                                        u_az_b.set(Arr::<bool>::new(hd::sound_count()));
                                                                                                                                        game_engine::um_a_150(jstr("/1"), 0, 1);
                                                                                                                                        let text: JStr = jstr("UTF-8");
                                                                                                                                        game_engine::u_str_a.set(jstr("UTF-8"));
                                                                                                                                        u_aimage_b.set(Arr::<Image>::new(22));
                                                                                                                                        u_aol_c.set(Arr::<Ref<animated_sprite::AnimatedSprite>>::new(6));
                                                                                                                                        MENU_SPRITES.set(Arr::<Ref<animated_sprite::AnimatedSprite>>::new(hd::menu_sprite_count()));
                                                                                                                                        u_aol_b.set(Arr::<Ref<animated_sprite::AnimatedSprite>>::new(hd::race_sprite_count()));
                                                                                                                                        init_sound_system();
                                                                                                                                        let var9: bool = false;
                                                                                                                                        k_z_g.set(false);
                                                                                                                                        let var10: bool = false;
                                                                                                                                        k_z_M.set(false);
                                                                                                                                        k_z_N.set(false);
                                                                                                                                        k_z_M.set(false);
                                                                                                                                        k_z_N.set(false);
                                                                                                                                        u_z_e.set(false);
                                                                                                                                        u_z_am.set(false);
                                                                                                                                        u_i_fn.set(0);
                                                                                                                                        u_i_fo.set(0);
                                                                                                                                        u_i_fp.set(0);
                                                                                                                                        u_i_fq.set(0);
                                                                                                                                        u_i_fr.set(device_config::SCREEN_WIDTH.get());
                                                                                                                                        u_i_fs.set(device_config::SCREEN_HEIGHT.get());
                                                                                                                                        u_i_fu.set(0);
                                                                                                                                        u_i_fv.set(0);
                                                                                                                                        u_i_ft.set(0 + u_i_fs.get());
                                                                                                                                        u_aai_i.set(Arr::fill(10, || Arr::<i32>::new(2)));
                                                                                                                                        u_i_cg.set(0);
                                                                                                                                        ucls_c::um_a_188(false);
                                                                                                                                        ucls_c::um_a_63();
                                                                                                                                        kcls_v::km_a_260(true);
                                                                                                                                        kcls_v::km_b_407();
                                                                                                                                        k_as_b.set(Arr::<i16>::new(48));
                                                                                                                                    }
                                                                                                                                    if var1
                                                                                                                                        == 1
                                                                                                                                    {
                                                                                                                                        u_str_l.set(jstr("/EN"));
                                                                                                                                        um_g_340(2);
                                                                                                                                    }
                                                                                                                                    break 'sw1;
                                                                                                                                }
                                                                                                                                let var11: i32 = var0;
                                                                                                                                if var0 == 0
                                                                                                                                {
                                                                                                                                    game_engine::um_a_144(jstr("/9"));
                                                                                                                                    MENU_SPRITES.get().put(0, load_sprite_impl(0, 1, 255, true, true));
                                                                                                                                    game_engine::close_pack_stream();
                                                                                                                                    read_sound_question_property();
                                                                                                                                    u_z_am.set(true);
                                                                                                                                    u_z_x.set(false);
                                                                                                                                    um_c_285(-1, -1);
                                                                                                                                }
                                                                                                                                if var11
                                                                                                                                    == 1
                                                                                                                                {
                                                                                                                                    if u_i_bc.get() > 12000 && u_z_x.get() {
if !HAS_SOUND_QUESTION.get() {
u_z_y.set(true);
let var12: bool = true;
k_z_g.set(true);
um_a_78(4, 5);
um_g_340(4);
} else {
um_g_340(3);
}
}
                                                                                                                                    if !u_z_am.get() && !u_z_x.get() {
if MENU_SPRITES.at(3).is_null() || MENU_SPRITES.at(4).is_null() || MENU_SPRITES.at(6).is_null() {
game_engine::um_a_144(jstr("/9"));
MENU_SPRITES.get().put(3, load_sprite_impl(3, 1, 255, false, false));
MENU_SPRITES.get().put(4, load_sprite_impl(4, 1, 255, true, true));
MENU_SPRITES.get().put(63, load_sprite_impl(63, 1, 255, true, true));
MENU_SPRITES.get().put(6, load_sprite_impl(6, 1, 255, true, true));
MENU_SPRITES.get().put(7, load_sprite_impl(7, 1, 255, true, true));
game_engine::close_pack_stream();
}
u_ai_r.set(animated_sprite::SHARED_DECODE_BUFFER.get());
game_engine::um_a_147(u_str_l.get(), 0);
k_astr_a.assign(Arr::<JStr>::new(4)).put(0, game_engine::um_b_244(1));
k_astr_a.get().put(1, game_engine::um_b_244(0));
k_astr_a.get().put(2, game_engine::um_b_244(2));
k_astr_a.get().put(3, game_engine::um_b_244(5));
if u_aol_c.at(0).is_null() {
game_engine::um_a_144(jstr("/4"));
u_aol_c.get().put(0, load_sprite_impl(0, 15, 255, true, true));
u_aol_c.get().put(2, load_sprite_impl(2, 15, 255, true, true));
if u_aol_c.at(1).is_null() {
u_aol_c.get().put(1, load_sprite_impl(1, 15, 255, true, true));
}
let mut shorts: Arr<i16> = game_engine::um_a_68(3).cast::<Arr<i16>>();
u_aol_c.at(0).um_a_215(shorts.clone());
shorts = game_engine::um_a_68(5).cast::<Arr<i16>>();
u_aol_c.at(2).um_a_215(shorts.clone());
shorts = game_engine::um_a_68(4).cast::<Arr<i16>>();
u_aol_c.at(1).um_a_215(shorts.clone());
game_engine::close_pack_stream();
}
u_z_x.set(true);
}
                                                                                                                                }
                                                                                                                                if var11 == 2 && (u_z_am.get() || game_engine::HAS_JUST_RESUMED.get() || u_i_bc.get() > 3500) {
if u_i_bc.get() < 7000 {
let var14: i32 = 0xffffff;
game_engine::GRAPHICS.get().set_color(var14);
let screen_height2: i32 = device_config::SCREEN_HEIGHT.get();
let screen_width2: i32 = device_config::SCREEN_WIDTH.get();
game_engine::um_c_295(game_engine::GRAPHICS.get(), 0, 0, screen_width2, screen_height2);
let mut var17: i32 = 0;
if u_i_bc.get() > 3500 {
var17 = 1;
}
let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(0);
let graphics: Graphics = game_engine::GRAPHICS.get();
let var20: i32 = (device_config::SCREEN_WIDTH.get() >> 1) - (MENU_SPRITES.at(0).um_f_330(var17) >> 1);
let var21: i32 = (device_config::SCREEN_HEIGHT.get() >> 1) - (MENU_SPRITES.at(0).um_g_339(var17) >> 1);
let var22: i32 = var20;
let var23: i32 = var17;
let g: Graphics = graphics.clone();
sprite.um_a_163(g.clone(), var23, var22, var21, 0, 0, 0);
} else if u_i_bc.get() < 10000 {
game_engine::GRAPHICS.get().set_color(0);
let screen_height3: i32 = device_config::SCREEN_HEIGHT.get();
let screen_width3: i32 = device_config::SCREEN_WIDTH.get();
game_engine::um_c_295(game_engine::GRAPHICS.get(), 0, 0, screen_width3, screen_height3);
u_aol_c.at(2).um_a_72(1);
let shorts2: Arr<i16> = u_aol_c.at(2).um_a_149(game_engine::um_b_244(9), SCREEN_WIDTH.get() - 20);
let mut sprite2: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
({ sprite2 = u_aol_c.at(2); sprite2.clone() }).u_i_c.set(25);
let sprite3: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
let graphics2: Graphics = game_engine::GRAPHICS.get();
let text2: JStr = game_engine::um_b_244(9);
let var32: i32 = u_i_ct.get();
let screen_center_x2: i32 = SCREEN_CENTER_X.get();
let shorts3: Arr<i16> = shorts2.clone();
let text3: JStr = text2.clone();
let g2: Graphics = graphics2.clone();
sprite3.um_a_167(g2.clone(), text3.clone(), shorts3.clone(), screen_center_x2, var32, 0, -1, 3, -1);
} else {
game_engine::GRAPHICS.get().set_color(0);
let screen_height4: i32 = device_config::SCREEN_HEIGHT.get();
let screen_width4: i32 = device_config::SCREEN_WIDTH.get();
game_engine::um_c_295(game_engine::GRAPHICS.get(), 0, 0, screen_width4, screen_height4);
u_aol_c.at(2).um_a_72(1);
let shorts4: Arr<i16> = u_aol_c.at(2).um_a_149(game_engine::um_b_244(10), SCREEN_WIDTH.get() - 20);
let mut sprite4: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
({ sprite4 = u_aol_c.at(2); sprite4.clone() }).u_i_c.set(25);
let sprite5: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
let graphics3: Graphics = game_engine::GRAPHICS.get();
let text4: JStr = game_engine::um_b_244(10);
let var44: i32 = u_i_ct.get();
let screen_center_x3: i32 = SCREEN_CENTER_X.get();
let shorts5: Arr<i16> = shorts4.clone();
let text5: JStr = text4.clone();
let g3: Graphics = graphics3.clone();
sprite5.um_a_167(g3.clone(), text5.clone(), shorts5.clone(), screen_center_x3, var44, 0, -1, 3, -1);
}
u_z_am.set(false);
}
                                                                                                                                if var11
                                                                                                                                    == 3
                                                                                                                                {
                                                                                                                                    unload_menu_sprite(0);
                                                                                                                                }
                                                                                                                                break 'sw1;
                                                                                                                            }
                                                                                                                            let var49: i32 =
                                                                                                                                var0;
                                                                                                                            if var0 == 0 {
                                                                                                                                u_aol_c.at(2).um_d_298();
                                                                                                                                game_engine::um_a_147(u_str_l.get(), 2);
                                                                                                                                set_popup_title(9);
                                                                                                                                um_a_126(2, u_ai_D.get());
                                                                                                                                um_c_285(
                                                                                                                                    1, -1,
                                                                                                                                );
                                                                                                                                game_engine::um_a_144(jstr("/9"));
                                                                                                                                if MENU_SPRITES.at(5).is_null() {
um_a_120(5, true);
um_b_249(5, 0);
}
                                                                                                                                game_engine::close_pack_stream();
                                                                                                                                u_z_y.set(
                                                                                                                                    false,
                                                                                                                                );
                                                                                                                                u_z_am.set(
                                                                                                                                    true,
                                                                                                                                );
                                                                                                                                u_z_z.set(
                                                                                                                                    false,
                                                                                                                                );
                                                                                                                            }
                                                                                                                            if var49 == 1 {
                                                                                                                                um_as_235();
                                                                                                                                let just_released_key: i32 = game_engine::get_just_released_key();
                                                                                                                                if game_engine::HAS_JUST_RESUMED.get() {
u_z_y.set(false);
}
                                                                                                                                if just_released_key == 1 || just_released_key == 2 {
u_z_y.set(!u_z_y.get());
u_z_am.set(true);
}
                                                                                                                                if just_released_key == 18 || just_released_key == 5 || just_released_key == 11 || um_n_392() {
um_a_188(u_z_y.get());
um_a_109(0, 21, false, 0);
um_a_78(4, 5);
um_g_340(4);
}
                                                                                                                            }
                                                                                                                            let mut var51: bool = false;
                                                                                                                            if var49 == 2
                                                                                                                                && ({
                                                                                                                                    var51 = u_z_am.get() | game_engine::HAS_JUST_RESUMED.get();
                                                                                                                                    var51
                                                                                                                                })
                                                                                                                            {
                                                                                                                                let mut sprite6: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
                                                                                                                                let graphics4: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                sprite6.um_a_163(graphics4.clone(), 0, 0, 0, 0, 0, 0);
                                                                                                                                sprite6 = MENU_SPRITES.at(5);
                                                                                                                                let graphics5: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                sprite6.um_a_163(graphics5.clone(), 1, 0, 0, 0, 0, 0);
                                                                                                                                km_d_557(if u_z_y.get() { 1 } else { 0 }, device_config::SCREEN_WIDTH.get() >> 1, device_config::SCREEN_HEIGHT.get() >> 1);
                                                                                                                                u_z_am.set(
                                                                                                                                    false,
                                                                                                                                );
                                                                                                                            }
                                                                                                                            break 'sw1;
                                                                                                                        }
                                                                                                                        let mut var55: i32 =
                                                                                                                            var0;
                                                                                                                        if var0
                                                                                                                            == 0
                                                                                                                        {
                                                                                                                            show_on_display_0();
                                                                                                                            u_aol_c
                                                                                                                                .at(2)
                                                                                                                                .um_d_298();
                                                                                                                            um_c_285(
                                                                                                                                -1, -1,
                                                                                                                            );
                                                                                                                            let var56: i32 =
                                                                                                                                k_i_o.get();
                                                                                                                            k_z_f
                                                                                                                                .set(false);
                                                                                                                            k_i_n.set(0);
                                                                                                                            k_i_j.set(0);
                                                                                                                            k_i_k.set(0);
                                                                                                                            k_i_i
                                                                                                                                .set(var56);
                                                                                                                            k_i_l.set(get_load_step_count(var56));
                                                                                                                            let var57: i32 =
                                                                                                                                k_i_i.get();
                                                                                                                            k_i_m.set(if k_i_i.get() & 2 != 0 { 229 } else { if var57 & 4 != 0 { 148 } else { if var57 & 8 != 0 { 229 } else { 0 } } });
                                                                                                                            um_v_421();
                                                                                                                            u_z_am
                                                                                                                                .set(true);
                                                                                                                        }
                                                                                                                        if var55
                                                                                                                            == 3
                                                                                                                        {
                                                                                                                            k_i_o.set(0);
                                                                                                                            u_str_d.set(
                                                                                                                                JStr::NULL,
                                                                                                                            );
                                                                                                                            u_str_e.set(
                                                                                                                                JStr::NULL,
                                                                                                                            );
                                                                                                                        }
                                                                                                                        if var55
                                                                                                                            == 1
                                                                                                                        {
                                                                                                                            if k_i_i.get()
                                                                                                                                & 2
                                                                                                                                != 0
                                                                                                                            {
                                                                                                                                hd::loading(
                                                                                                                                    true,
                                                                                                                                );
                                                                                                                                um_d_315(
                                                                                                                                    false,
                                                                                                                                );
                                                                                                                                hd::loading(
                                                                                                                                    false,
                                                                                                                                );
                                                                                                                            } else if k_i_i
                                                                                                                                .get()
                                                                                                                                & 8
                                                                                                                                != 0
                                                                                                                            {
                                                                                                                                hd::loading(
                                                                                                                                    true,
                                                                                                                                );
                                                                                                                                um_d_315(
                                                                                                                                    true,
                                                                                                                                );
                                                                                                                                hd::loading(
                                                                                                                                    false,
                                                                                                                                );
                                                                                                                            } else if k_i_i
                                                                                                                                .get()
                                                                                                                                & 4
                                                                                                                                != 0
                                                                                                                            {
                                                                                                                                um_M_37();
                                                                                                                            }
                                                                                                                            if !k_z_f.get()
                                                                                                                            {
                                                                                                                                k_i_n.inc();
                                                                                                                                if k_i_j.pre_inc() >= k_i_l.get() {
k_i_n.set(k_i_m.get());
if k_i_i.get() & 2 != 0 {
k_i_i.set(k_i_i.get() & -3);
} else if k_i_i.get() & 4 != 0 {
k_i_i.set(k_i_i.get() & -5);
} else if k_i_i.get() & 8 != 0 {
k_i_i.set(k_i_i.get() & -9);
}
if k_i_i.get() == 0 {
k_z_f.set(true);
} else {
k_i_j.set(0);
k_i_l.set(get_load_step_count(k_i_i.get()));
}
}
                                                                                                                            }
                                                                                                                            if k_z_f.get() {
                                                                                                                                if k_i_p.get() == 38 || k_i_p.get() == 5 || k_i_p.get() == 6 || k_i_p.get() == 17 {
push_or_rewind_to_state(k_i_p.get());
u_z_am.set(true);
break 'sw1;
}
                                                                                                                                um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
                                                                                                                                u_z_am.set(
                                                                                                                                    true,
                                                                                                                                );
                                                                                                                                let mut var58: i32 = 0;
                                                                                                                                if ({ var58 = game_engine::get_just_released_key(); var58 }) == 5 || var58 == 11 || km_C_10() {
push_or_rewind_to_state(k_i_p.get());
if k_i_p.get() == 40 || k_i_p.get() == 41 {
hd::loading(true);
MENU_SPRITES.at(5).um_c_277();
unload_menu_sprite(5);
MENU_SPRITES.at(8).um_c_277();
unload_menu_sprite(8);
MENU_SPRITES.at(10).um_c_277();
unload_menu_sprite(10);
if u_i_eN.get() >= 0 {
MENU_SPRITES.at(u_i_eN.get()).um_a_72(0);
MENU_SPRITES.at(u_i_eN.get()).um_a_85(0, 0, -1, -1);
MENU_SPRITES.at(u_i_eN.get()).um_b_241();
u_i_eS.set(MENU_SPRITES.at(u_i_eN.get()).um_f_330(0));
MENU_SPRITES.at(u_i_eN.get()).um_g_339(0);
} else {
u_i_eS.set(device_config::SCREEN_WIDTH.get() << 1);
}
MENU_SPRITES.at(PLAYER_SPRITE_ID.get()).um_a_85(0, 0, -1, -1);
MENU_SPRITES.at(PLAYER_SPRITE_ID.get()).um_b_241();
hd::loading(false);
}
}
                                                                                                                            }
                                                                                                                        }
                                                                                                                        if var55
                                                                                                                            == 2
                                                                                                                        {
                                                                                                                            let mut var59: i32 = if MENU_SPRITES.at(5).is_null() && MENU_SPRITES.at(8).is_null() { 1 } else { 0 };
                                                                                                                            let mut var60: i32 = if u_z_am.get() | game_engine::HAS_JUST_RESUMED.get() && var59 == 0 { 1 } else { 0 };
                                                                                                                            let mut screen_height5: i32 = device_config::SCREEN_HEIGHT.get();
                                                                                                                            var59 = device_config::SCREEN_WIDTH.get();
                                                                                                                            game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, var59, screen_height5);
                                                                                                                            if var60 != 0 {
                                                                                                                                let mut sprite7: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
                                                                                                                                let graphics6: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                sprite7.um_a_163(graphics6.clone(), 0, 0, 0, 0, 0, 0);
                                                                                                                                sprite7 = MENU_SPRITES.at(5);
                                                                                                                                let graphics7: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                sprite7.um_a_163(graphics7.clone(), 1, 0, 0, 0, 0, 0);
                                                                                                                                if k_z_f
                                                                                                                                    .get()
                                                                                                                                {
                                                                                                                                    if um_i_356() && PREVIOUS_GAME_STATE.get() != 3 {
u_aol_c.at(2).um_a_72(0);
sprite7 = u_aol_c.at(2);
let text6: JStr = u_str_e.get();
let graphics8: Graphics = game_engine::GRAPHICS.get();
sprite7.um_a_166(graphics8.clone(), text6.clone(), 10, 430 + hd::MARGIN_Y.get(), 36, true);
}
                                                                                                                                } else {
                                                                                                                                    u_aol_c.at(0).um_a_72(0);
                                                                                                                                    sprite7 = u_aol_c.at(0);
                                                                                                                                    let text7: JStr = u_str_d.get();
                                                                                                                                    let graphics9: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                    sprite7.um_a_166(graphics9.clone(), text7.clone(), 10, 430 + hd::MARGIN_Y.get(), 36, true);
                                                                                                                                }
                                                                                                                                u_z_am.set(
                                                                                                                                    false,
                                                                                                                                );
                                                                                                                            }
                                                                                                                            screen_height5 = if k_i_m.get() == 0 { 100 } else { k_i_m.get() };
                                                                                                                            if (k_i_o.get()
                                                                                                                                & 2
                                                                                                                                != 0
                                                                                                                                || k_i_o
                                                                                                                                    .get()
                                                                                                                                    & 8
                                                                                                                                    != 0)
                                                                                                                                && var60
                                                                                                                                    != 0
                                                                                                                            {
                                                                                                                                let var69: i32 = 0;
                                                                                                                                let mut var70: i32 = RACE_THUMBNAIL_FRAME.at(var69) as i32;
                                                                                                                                let mut sprite8: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(8);
                                                                                                                                let screen_center_x4: i32 = SCREEN_CENTER_X.get();
                                                                                                                                let mut graphics10: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                sprite8.um_a_163(graphics10.clone(), 0, screen_center_x4, 0, 0, 0, 0);
                                                                                                                                if u_z_G
                                                                                                                                    .get()
                                                                                                                                {
                                                                                                                                    if u_i_bJ.get() == 2 {
MENU_SPRITES.at(10).um_a_72(0);
var70 = 0xff0000;
game_engine::GRAPHICS.get().set_color(var70);
sprite8 = MENU_SPRITES.at(10);
var60 = u_aai_g.at(k_as_b.at(16) as i32).at(0);
let graphics11: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics11.clone(), var60, 15, 130, 0, 0, 0);
if u_i_bJ.get() > 0 {
game_engine::um_d_310(15, 130, 141, 70);
}
sprite8 = MENU_SPRITES.at(10);
var60 = u_aai_g.at(k_as_b.at(16) as i32).at(1);
let graphics12: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics12.clone(), var60, 75, 140, 0, 0, 0);
if u_i_bJ.get() > 1 {
game_engine::um_d_310(75, 140, 141, 70);
}
sprite8 = MENU_SPRITES.at(10);
let var76: i32 = u_aai_g.at(k_as_b.at(16) as i32).at(u_i_bJ.get());
let var77: i32 = 15 + u_i_bJ.get() * 60;
var60 = 130 + u_i_bJ.get() * 10;
var59 = var77;
var55 = var76;
graphics10 = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics10.clone(), var55, var59, var60, 0, 0, 0);
} else {
MENU_SPRITES.at(10).um_a_72(if u_i_bJ.get() == 2 { 0 } else { 1 });
sprite8 = MENU_SPRITES.at(10);
var60 = u_aai_g.at(k_as_b.at(16) as i32).at(2);
let graphics13: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics13.clone(), var60, 135, 150, 0, 0, 0);
MENU_SPRITES.at(10).um_a_72(if u_i_bJ.get() > 1 { 0 } else { 1 });
sprite8 = MENU_SPRITES.at(10);
let var79: i32 = u_aai_g.at(k_as_b.at(16) as i32).at(1);
let graphics14: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics14.clone(), var79, 75, 140, 0, 0, 0);
let var81: i32 = 0xff0000;
game_engine::GRAPHICS.get().set_color(var81);
if u_i_bJ.get() > 1 {
game_engine::um_d_310(75, 140, 141, 70);
}
MENU_SPRITES.at(10).um_a_72(0);
sprite8 = MENU_SPRITES.at(10);
let var82: i32 = u_aai_g.at(k_as_b.at(16) as i32).at(0);
let graphics15: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics15.clone(), var82, 15, 130, 0, 0, 0);
if u_i_bJ.get() > 0 {
game_engine::um_d_310(15, 130, 141, 70);
}
MENU_SPRITES.at(10).um_a_72(0);
sprite8 = MENU_SPRITES.at(10);
let var84: i32 = u_aai_g.at(k_as_b.at(16) as i32).at(u_i_bJ.get());
let var85: i32 = 15 + u_i_bJ.get() * 60;
let var86: i32 = 130 + u_i_bJ.get() * 10;
let var87: i32 = var85;
let var88: i32 = var84;
let graphics16: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics16.clone(), var88, var87, var86, 0, 0, 0);
}
                                                                                                                                } else {
                                                                                                                                    MENU_SPRITES.at(10).um_a_72(0);
                                                                                                                                    sprite8 = MENU_SPRITES.at(10);
                                                                                                                                    let var90: i32 = var70;
                                                                                                                                    let graphics17: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                    sprite8.um_a_163(graphics17.clone(), var90, 100, 130, 0, 0, 0);
                                                                                                                                }
                                                                                                                                let var92: i32 = u_aai_j.at(get_driver_field(u_i_bO.get(), 0)).at(3);
                                                                                                                                if !MENU_SPRITES.at(var92).is_null() {
u_aol_c.at(0).um_a_72(0);
sprite8 = u_aol_c.at(0);
let mut graphics18: Graphics = game_engine::GRAPHICS.get();
let mut race_track_name: JStr = get_race_track_name(0);
let var95: i32 = device_config::SCREEN_WIDTH.get() >> 1;
let text8: JStr = race_track_name.clone();
let g4: Graphics = graphics18.clone();
sprite8.um_a_166(g4.clone(), text8.clone(), var95, 10 - hd::MARGIN_Y.get(), 17, true);
let ints: Arr<i32> = Arr::<i32>::new(4);
MENU_SPRITES.at(var92).um_a_211(ints.clone(), 0, 0, 0, 0);
sprite8 = MENU_SPRITES.at(var92);
let graphics19: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics19.clone(), 0, 550, 370, 0, 0, 0);
sprite8 = MENU_SPRITES.at(8);
let var100: i32 = kifc_m::u_i_h.get();
let screen_width5: i32 = device_config::SCREEN_WIDTH.get();
let graphics20: Graphics = game_engine::GRAPHICS.get();
sprite8.um_a_163(graphics20.clone(), 1, screen_width5, var100, 1, 0, 0);
sprite8 = u_aol_c.at(1);
graphics18 = game_engine::GRAPHICS.get();
race_track_name = u_str_g.get();
let var103: i32 = device_config::SCREEN_WIDTH.get() - (MENU_SPRITES.at(8).um_f_330(1) >> 1);
let var104: i32 = kifc_m::u_i_h.get() + 2;
let var105: i32 = var103;
let text9: JStr = race_track_name.clone();
let g5: Graphics = graphics18.clone();
sprite8.um_a_166(g5.clone(), text9.clone(), var105, var104, 17, true);
}
                                                                                                                                u_aol_c.at(2).um_a_72(1);
                                                                                                                                let shorts6: Arr<i16> = u_aol_c.at(2).um_a_149(u_str_h.get(), 400);
                                                                                                                                sprite8 = u_aol_c.at(2);
                                                                                                                                let graphics21: Graphics = game_engine::GRAPHICS.get();
                                                                                                                                let text10: JStr = u_str_h.get();
                                                                                                                                let var111: i32 = 220 + (110 - shorts6.at(0) as i32 * u_aol_c.at(2).um_d_297() >> 1);
                                                                                                                                let shorts7: Arr<i16> = shorts6.clone();
                                                                                                                                let text11: JStr = text10.clone();
                                                                                                                                let g6: Graphics = graphics21.clone();
                                                                                                                                sprite8.um_a_167(g6.clone(), text11.clone(), shorts7.clone(), 450, var111, 0, -1, 24, -1);
                                                                                                                            }
                                                                                                                            let mut var115: i32 = 0;
                                                                                                                            if ({ var115 = uifc_d::u_i_a.get() * k_i_n.get() / screen_height5; var115 }) > uifc_d::u_i_a.get() {
var115 = uifc_d::u_i_a.get();
}
                                                                                                                            game_engine::GRAPHICS.get().set_color(0);
                                                                                                                            var59 = uifc_d::u_i_a.get();
                                                                                                                            game_engine::um_c_295(game_engine::GRAPHICS.get(), 0, 453 + hd::MARGIN_Y.get(), var59, 27);
                                                                                                                            screen_height5 = var115;
                                                                                                                            game_engine::um_b_271(game_engine::GRAPHICS.get(), 3 - hd::MARGIN_X.get(), 455 + hd::MARGIN_Y.get(), screen_height5 * hd::WIDTH.get() / device_config::SCREEN_WIDTH.get(), 26);
                                                                                                                            let var116: i32 = 23;
                                                                                                                            let var117: i32 = var115;
                                                                                                                            let var118: i32 = 455;
                                                                                                                            let var119: bool = false;
                                                                                                                            let graphics22: Graphics = game_engine::GRAPHICS.get();
                                                                                                                            game_engine::GRAPHICS.get().set_color(0x880808);
                                                                                                                            graphics22.fill_rect(-hd::MARGIN_X.get(), 455 + hd::MARGIN_Y.get(), var117 * hd::WIDTH.get() / device_config::SCREEN_WIDTH.get(), 23);
                                                                                                                            var59 = device_config::SCREEN_HEIGHT.get();
                                                                                                                            let screen_width6: i32 = device_config::SCREEN_WIDTH.get();
                                                                                                                            game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, screen_width6, var59);
                                                                                                                        }
                                                                                                                        break 'sw1;
                                                                                                                    }
                                                                                                                    let var122: i32 = var0;
                                                                                                                    if var0 == 0 {
                                                                                                                        um_v_421(
                                                                                                                        );
                                                                                                                        u_z_am
                                                                                                                            .set(
                                                                                                                            true,
                                                                                                                        );
                                                                                                                        um_b_259(
                                                                                                                            0, 5,
                                                                                                                            false,
                                                                                                                        );
                                                                                                                        save_game_data();
                                                                                                                        k_i_ck.set(0x186a0);
                                                                                                                    }
                                                                                                                    if var122 == 1
                                                                                                                    {
                                                                                                                        let just_released_key2: i32 = game_engine::get_just_released_key();
                                                                                                                        um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
                                                                                                                        if u_z_A.get()
                                                                                                                            != um_i_356()
                                                                                                                        {
                                                                                                                            u_z_A.set(
                                                                                                                                !u_z_A
                                                                                                                                    .get(),
                                                                                                                            );
                                                                                                                            u_z_am
                                                                                                                                .set(true);
                                                                                                                        }
                                                                                                                        if just_released_key2 == 5 || just_released_key2 == 11 || km_C_10() {
um_g_340(6);
}
                                                                                                                    }
                                                                                                                    if var122 == 2
                                                                                                                        && u_z_am
                                                                                                                            .get()
                                                                                                                    {
                                                                                                                        let mut sprite9: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(1);
                                                                                                                        let graphics23: Graphics = game_engine::GRAPHICS.get();
                                                                                                                        sprite9.um_a_163(
                                                                                                                            graphics23
                                                                                                                                .clone(),
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                        );
                                                                                                                        sprite9 =
                                                                                                                            MENU_SPRITES
                                                                                                                                .at(2);
                                                                                                                        let graphics24: Graphics = game_engine::GRAPHICS.get();
                                                                                                                        sprite9.um_a_163(
                                                                                                                            graphics24
                                                                                                                                .clone(),
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                            0,
                                                                                                                        );
                                                                                                                        if hd::MENU.get() {
                                                                                                                            rt::host_backdrop_1(game_engine::GRAPHICS.get());
                                                                                                                        }
                                                                                                                        if u_z_A
                                                                                                                            .get()
                                                                                                                        {
                                                                                                                            u_aol_c
                                                                                                                                .at(0)
                                                                                                                                .um_a_72(2);
                                                                                                                            let shorts8: Arr<i16> = u_aol_c.at(0).um_a_149(game_engine::um_b_244(22), device_config::SCREEN_WIDTH.get());
                                                                                                                            sprite9 =
                                                                                                                                u_aol_c
                                                                                                                                    .at(0);
                                                                                                                            let graphics25: Graphics = game_engine::GRAPHICS.get();
                                                                                                                            let text12: JStr = game_engine::um_b_244(22);
                                                                                                                            let var130: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                                                                                                                            let var131: i32 = uifc_z::u_i_b.get();
                                                                                                                            let var132: i32 = var130;
                                                                                                                            let shorts9: Arr<i16> = shorts8.clone();
                                                                                                                            let text13: JStr = text12.clone();
                                                                                                                            let g7: Graphics = graphics25.clone();
                                                                                                                            sprite9
                                                                                                                                .um_a_167(
                                                                                                                                g7.clone(),
                                                                                                                                text13
                                                                                                                                    .clone(
                                                                                                                                    ),
                                                                                                                                shorts9
                                                                                                                                    .clone(
                                                                                                                                    ),
                                                                                                                                var132,
                                                                                                                                var131,
                                                                                                                                0,
                                                                                                                                -1,
                                                                                                                                17,
                                                                                                                                -1,
                                                                                                                            );
                                                                                                                        }
                                                                                                                        u_z_am
                                                                                                                            .set(
                                                                                                                            false,
                                                                                                                        );
                                                                                                                    }
                                                                                                                    break 'sw1;
                                                                                                                }
                                                                                                                let var136: i32 =
                                                                                                                    var0;
                                                                                                                if var0 == 0 {
                                                                                                                    um_l_382(6);
                                                                                                                    um_m_388(
                                                                                                                        k_as_b.at(6) as i32
                                                                                                                    );
                                                                                                                    set_screen_title(27);
                                                                                                                    um_c_285(
                                                                                                                        -1, -1,
                                                                                                                    );
                                                                                                                    u_z_am.set(
                                                                                                                        true,
                                                                                                                    );
                                                                                                                    u_i_bF.set(0);
                                                                                                                    u_z_G.set(
                                                                                                                        false,
                                                                                                                    );
                                                                                                                    game_engine::map_key(
                                                                                                                        false, 50, 8,
                                                                                                                    );
                                                                                                                    game_engine::map_key(
                                                                                                                        false, 52, 10,
                                                                                                                    );
                                                                                                                    game_engine::map_key(
                                                                                                                        false, 54, 12,
                                                                                                                    );
                                                                                                                    game_engine::map_key(
                                                                                                                        false, 56, 14,
                                                                                                                    );
                                                                                                                    game_engine::map_key(
                                                                                                                        false, 53, 11,
                                                                                                                    );
                                                                                                                    if PREVIOUS_GAME_STATE.get() == 4 || PREVIOUS_GAME_STATE.get() == 46 {
um_b_259(0, 5, false);
}
                                                                                                                    um_a_203(
                                                                                                                        u_ai_C
                                                                                                                            .get(
                                                                                                                            ),
                                                                                                                    );
                                                                                                                }
                                                                                                                if var136 == 3 {
                                                                                                                    k_as_b.put(
                                                                                                                        6,
                                                                                                                        k_i_s.get() as i16,
                                                                                                                    );
                                                                                                                    k_i_u.set(6);
                                                                                                                }
                                                                                                                if var136 == 1 {
                                                                                                                    if um_j_364()
                                                                                                                    {
                                                                                                                        u_z_am
                                                                                                                            .set(
                                                                                                                            true,
                                                                                                                        );
                                                                                                                        break 'sw1;
                                                                                                                    }
                                                                                                                    um_ab_218();
                                                                                                                    let mut var137: i32 =
                                                                                                                        -1;
                                                                                                                    if !in_game_promotion::um_a_64() {
var137 = -3;
}
                                                                                                                    if u_i_bF
                                                                                                                        .get()
                                                                                                                        > 0
                                                                                                                    {
                                                                                                                        u_i_bF
                                                                                                                            .dec(
                                                                                                                            );
                                                                                                                    }
                                                                                                                    if u_i_bC.get() == 0
                                                                                                                        && !u_z_B.get()
                                                                                                                        && u_i_bF.get() == 0
                                                                                                                        && um_a_102(
                                                                                                                            1, var137, 3,
                                                                                                                            3, false,
                                                                                                                            false,
                                                                                                                        )
                                                                                                                    {
                                                                                                                        u_z_B.set(true);
                                                                                                                        u_i_bE.set(6);
                                                                                                                        u_i_bF.set(8);
                                                                                                                    }
                                                                                                                    if u_z_B.get()
                                                                                                                    {
                                                                                                                        if u_i_bF
                                                                                                                            .get()
                                                                                                                            == 0
                                                                                                                        {
                                                                                                                            u_i_bD.set(i32::max(-360 - hd::MARGIN_X.get(), u_i_bD.get() - 128));
                                                                                                                        }
                                                                                                                    } else {
                                                                                                                        u_i_bC.set(
                                                                                                                            i32::max(
                                                                                                                                0,
                                                                                                                                u_i_bC
                                                                                                                                    .get()
                                                                                                                                    - 128,
                                                                                                                            ),
                                                                                                                        );
                                                                                                                    }
                                                                                                                    if u_z_B.get() && u_i_bD.get() == -360 - hd::MARGIN_X.get() && u_i_bE.get() == 1 {
if k_i_s.get() < 0 {
u_z_B.set(false);
} else if u_ai_B.at(k_i_s.get()) != -1 {
if u_ai_B.at(k_i_s.get()) == 17 && !um_k_375(3) {
um_g_340(45);
} else {
um_g_340(u_ai_B.at(k_i_s.get()));
}
}
}
                                                                                                                    um_y_430();
                                                                                                                }
                                                                                                                if var136 == 2 {
                                                                                                                    um_b_263(
                                                                                                                        6,
                                                                                                                        u_ai_A
                                                                                                                            .get(
                                                                                                                            ),
                                                                                                                    );
                                                                                                                    um_x_427();
                                                                                                                }
                                                                                                                break 'sw1;
                                                                                                            }
                                                                                                            let var138: i32 =
                                                                                                                var0;
                                                                                                            if var0 == 0 {
                                                                                                                um_n_394(2);
                                                                                                                um_o_400(0);
                                                                                                                if u_z_e.get() {
                                                                                                                    set_screen_title(8);
                                                                                                                    um_a_126(
                                                                                                                        2,
                                                                                                                        u_ai_E
                                                                                                                            .get(
                                                                                                                            ),
                                                                                                                    );
                                                                                                                    set_popup_title(14);
                                                                                                                } else {
                                                                                                                    set_screen_title(24);
                                                                                                                    um_a_126(
                                                                                                                        2,
                                                                                                                        u_ai_D
                                                                                                                            .get(
                                                                                                                            ),
                                                                                                                    );
                                                                                                                    set_popup_title(25);
                                                                                                                }
                                                                                                                um_c_285(-1, -1);
                                                                                                                u_z_z.set(false);
                                                                                                            }
                                                                                                            if var138 == 4 {
                                                                                                                um_o_400(0);
                                                                                                            }
                                                                                                            if var138 == 5 {
                                                                                                                um_o_400(0);
                                                                                                            }
                                                                                                            if var138 == 1 {
                                                                                                                if game_engine::HAS_JUST_RESUMED.get() {
um_o_400(0);
u_z_o.set(false);
}
                                                                                                                if handle_popup_navigation(
                                                                                                                    7, 7,
                                                                                                                ) {
                                                                                                                    if k_i_v.get() == 0 {
                                                                                                                        um_l_379();
                                                                                                                    } else if k_i_v.get()
                                                                                                                        == 1
                                                                                                                    {
                                                                                                                        show_on_display_0();
                                                                                                                        um_g_340(-1);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            let mut var139: bool =
                                                                                                                false;
                                                                                                            if var138 == 2
                                                                                                                && ({
                                                                                                                    var139 = u_z_am.get() | game_engine::HAS_JUST_RESUMED.get();
                                                                                                                    var139
                                                                                                                })
                                                                                                            {
                                                                                                                if u_z_e.get() {
                                                                                                                    match u_i_bT
                                                                                                                        .get()
                                                                                                                    {
                                                                                                                        41 => {
                                                                                                                            um_ae_221();
                                                                                                                        }
                                                                                                                        42
                                                                                                                        | 43 => {
                                                                                                                            um_q_405();
                                                                                                                        }
                                                                                                                        _ => {}
                                                                                                                    }
                                                                                                                } else {
                                                                                                                    um_b_263(
                                                                                                                        6,
                                                                                                                        u_ai_A
                                                                                                                            .get(
                                                                                                                            ),
                                                                                                                    );
                                                                                                                }
                                                                                                                km_d_557(k_i_v.get(), device_config::SCREEN_WIDTH.get() >> 1, device_config::SCREEN_HEIGHT.get() >> 1);
                                                                                                                u_z_am.set(false);
                                                                                                            }
                                                                                                            break 'sw1;
                                                                                                        }
                                                                                                        let var140: i32 = var0;
                                                                                                        if var0 == 0 {
                                                                                                            um_n_394(2);
                                                                                                            um_o_400(0);
                                                                                                            um_g_343(7, 14);
                                                                                                            um_a_126(
                                                                                                                2,
                                                                                                                u_ai_E.get(),
                                                                                                            );
                                                                                                            um_c_285(1, 2);
                                                                                                            u_z_z.set(false);
                                                                                                        }
                                                                                                        if var140 == 4 {
                                                                                                            um_o_400(0);
                                                                                                        }
                                                                                                        if var140 == 5 {
                                                                                                            um_o_400(0);
                                                                                                        }
                                                                                                        if var140 == 1 {
                                                                                                            if game_engine::HAS_JUST_RESUMED
                                                                                                                .get()
                                                                                                            {
                                                                                                                um_o_400(0);
                                                                                                                u_z_o.set(false);
                                                                                                            }
                                                                                                            if handle_popup_navigation(7, 7)
                                                                                                            {
                                                                                                                if k_i_v.get() == 0 {
                                                                                                                    um_l_379();
                                                                                                                } else if k_i_v.get() == 1 {
                                                                                                                    um_a_78(4, 6);
                                                                                                                    push_or_rewind_to_state(
                                                                                                                        4,
                                                                                                                    );
                                                                                                                    u_z_G.set(false);
                                                                                                                    u_z_e.set(false);
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                        let mut var141: bool =
                                                                                                            false;
                                                                                                        if var140 == 2
                                                                                                            && ({
                                                                                                                var141 = u_z_am.get() | game_engine::HAS_JUST_RESUMED.get();
                                                                                                                var141
                                                                                                            })
                                                                                                        {
                                                                                                            match u_i_bT.get() {
                                                                                                                41 => {
                                                                                                                    um_ae_221();
                                                                                                                }
                                                                                                                42 | 43 => {
                                                                                                                    um_q_405();
                                                                                                                }
                                                                                                                _ => {}
                                                                                                            }
                                                                                                            km_d_557(
                                                                                                                k_i_v.get(),
                                                                                                                device_config::SCREEN_WIDTH
                                                                                                                    .get()
                                                                                                                    >> 1,
                                                                                                                device_config::SCREEN_HEIGHT
                                                                                                                    .get()
                                                                                                                    >> 1,
                                                                                                            );
                                                                                                            u_z_am.set(false);
                                                                                                        }
                                                                                                        break 'sw1;
                                                                                                    }
                                                                                                    let var142: i32 = var0;
                                                                                                    if var0 == 0 {
                                                                                                        um_n_394(2);
                                                                                                        um_o_400(0);
                                                                                                        set_popup_title(15);
                                                                                                        um_a_126(2, u_ai_E.get());
                                                                                                        um_c_285(1, 2);
                                                                                                        u_z_z.set(false);
                                                                                                    }
                                                                                                    if var142 == 4 {
                                                                                                        um_o_400(0);
                                                                                                    }
                                                                                                    if var142 == 5 {
                                                                                                        um_o_400(0);
                                                                                                    }
                                                                                                    if var142 == 1 {
                                                                                                        if game_engine::HAS_JUST_RESUMED
                                                                                                            .get()
                                                                                                        {
                                                                                                            um_o_400(0);
                                                                                                            u_z_o.set(false);
                                                                                                        }
                                                                                                        if handle_popup_navigation(
                                                                                                            7, 7,
                                                                                                        ) {
                                                                                                            if k_i_v.get() == 0 {
                                                                                                                um_l_379();
                                                                                                            } else if k_i_v.get()
                                                                                                                == 1
                                                                                                            {
                                                                                                                IS_RACE_LOADED
                                                                                                                    .set(false);
                                                                                                                show_on_display_0(
                                                                                                                );
                                                                                                                push_or_rewind_to_state(40);
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    let mut var143: bool = false;
                                                                                                    if var142 == 2
                                                                                                        && ({
                                                                                                            var143 = u_z_am.get() | game_engine::HAS_JUST_RESUMED.get();
                                                                                                            var143
                                                                                                        })
                                                                                                    {
                                                                                                        match u_i_bT.get() {
                                                                                                            41 => {
                                                                                                                um_ae_221();
                                                                                                            }
                                                                                                            42 | 43 => {
                                                                                                                um_q_405();
                                                                                                            }
                                                                                                            _ => {}
                                                                                                        }
                                                                                                        km_d_557(
                                                                                                            k_i_v.get(),
                                                                                                            device_config::SCREEN_WIDTH
                                                                                                                .get()
                                                                                                                >> 1,
                                                                                                            device_config::SCREEN_HEIGHT
                                                                                                                .get()
                                                                                                                >> 1,
                                                                                                        );
                                                                                                        u_z_am.set(false);
                                                                                                    }
                                                                                                    break 'sw1;
                                                                                                }
                                                                                                let var144: i32 = var0;
                                                                                                if var0 == 0 {
                                                                                                    um_n_394(2);
                                                                                                    um_o_400(0);
                                                                                                    set_screen_title(16);
                                                                                                    set_popup_title(25);
                                                                                                    um_a_126(2, u_ai_D.get());
                                                                                                    um_c_285(1, 2);
                                                                                                    u_z_am.set(true);
                                                                                                    u_z_z.set(false);
                                                                                                }
                                                                                                if var144 == 4 {
                                                                                                    um_o_400(0);
                                                                                                }
                                                                                                if var144 == 5 {
                                                                                                    um_o_400(0);
                                                                                                }
                                                                                                if var144 == 1 {
                                                                                                    if game_engine::HAS_JUST_RESUMED.get() {
                                                                                                        um_o_400(0);
                                                                                                        u_z_o.set(false);
                                                                                                    }
                                                                                                    if handle_popup_navigation(
                                                                                                        7, 7,
                                                                                                    ) {
                                                                                                        if k_i_v.get() == 1 {
                                                                                                            um_T_51();
                                                                                                            init_record_tables();
                                                                                                            um_o_397();
                                                                                                            um_n_391();
                                                                                                            save_game_data();
                                                                                                        }
                                                                                                        um_l_379();
                                                                                                    }
                                                                                                }
                                                                                                let mut var145: bool = false;
                                                                                                if var144 == 2
                                                                                                    && ({
                                                                                                        var145 = u_z_am.get()
                                                                                                            | game_engine::HAS_JUST_RESUMED
                                                                                                                .get();
                                                                                                        var145
                                                                                                    })
                                                                                                {
                                                                                                    let mut sprite10: Ref<
                                                                                                        animated_sprite::AnimatedSprite,
                                                                                                    > = MENU_SPRITES.at(5);
                                                                                                    let graphics26: Graphics =
                                                                                                        game_engine::GRAPHICS
                                                                                                            .get();
                                                                                                    sprite10.um_a_163(
                                                                                                        graphics26.clone(),
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                    );
                                                                                                    sprite10 = MENU_SPRITES.at(5);
                                                                                                    let graphics27: Graphics =
                                                                                                        game_engine::GRAPHICS
                                                                                                            .get();
                                                                                                    sprite10.um_a_163(
                                                                                                        graphics27.clone(),
                                                                                                        1,
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                    );
                                                                                                    draw_title_bar();
                                                                                                    sprite10 = MENU_SPRITES.at(8);
                                                                                                    let var149: i32 =
                                                                                                        SCREEN_BOTTOM.get() - 48;
                                                                                                    let screen_center_x5: i32 =
                                                                                                        SCREEN_CENTER_X.get();
                                                                                                    let graphics28: Graphics =
                                                                                                        game_engine::GRAPHICS
                                                                                                            .get();
                                                                                                    sprite10.um_a_163(
                                                                                                        graphics28.clone(),
                                                                                                        0,
                                                                                                        screen_center_x5,
                                                                                                        var149,
                                                                                                        0,
                                                                                                        0,
                                                                                                        0,
                                                                                                    );
                                                                                                    km_d_557(
                                                                                                        k_i_v.get(),
                                                                                                        device_config::SCREEN_WIDTH.get()
                                                                                                            >> 1,
                                                                                                        device_config::SCREEN_HEIGHT.get()
                                                                                                            >> 1,
                                                                                                    );
                                                                                                    u_z_am.set(false);
                                                                                                }
                                                                                                break 'sw1;
                                                                                            }
                                                                                            km_N_52(var0);
                                                                                            break 'sw1;
                                                                                        }
                                                                                        let var152: i32 = var0;
                                                                                        if var0 == 0 {
                                                                                            um_l_382(um_h_345());
                                                                                            um_m_388(k_as_b.at(14) as i32);
                                                                                            set_screen_title(32);
                                                                                            um_c_285(1, 2);
                                                                                            u_z_am.set(true);
                                                                                            u_i_bN
                                                                                                .set(u_i_bO.assign(k_i_s.get()));
                                                                                            u_i_bP.set(0);
                                                                                            um_a_203(u_ai_F.get());
                                                                                            u_i_bH.set(0);
                                                                                            u_i_bI.set(-1);
                                                                                        }
                                                                                        if var152 == 3 {
                                                                                            k_as_b.put(14, k_i_s.get() as i16);
                                                                                        }
                                                                                        if var152 == 1 {
                                                                                            let var153: i32 = k_i_s.get();
                                                                                            let var154: i32 = MENU_SPRITES
                                                                                                .at(
                                                                                                    get_driver_portrait_sprite_id(
                                                                                                        k_i_s.get(),
                                                                                                    ),
                                                                                                )
                                                                                                .palette_count
                                                                                                .get();
                                                                                            if u_i_bH.get() == 0 {
                                                                                                let var155: bool =
                                                                                                    um_i_359(k_i_s.get());
                                                                                                um_av_238();
                                                                                                let var156: i32 =
                                                                                                    if var155 { 7 } else { 5 };
                                                                                                let var157: i32 =
                                                                                                    if var155 { 7 } else { 5 };
                                                                                                um_c_285(
                                                                                                    if var155 { 1 } else { -1 },
                                                                                                    2,
                                                                                                );
                                                                                                if (!handle_menu_input_with_flag(
                                                                                                    var154, var156, var157, true,
                                                                                                ) || u_i_bH.get() != 0)
                                                                                                    && !u_z_aj.get()
                                                                                                {
                                                                                                    u_i_bN.set(u_i_bO.get());
                                                                                                    u_i_bO.set(k_i_s.get());
                                                                                                    u_i_bP.set(
                                                                                                        k_as_a.at(k_i_s.get())
                                                                                                            as i32,
                                                                                                    );
                                                                                                    if var153 != k_i_s.get() {
                                                                                                        u_i_bH.set(300);
                                                                                                    }
                                                                                                    u_i_bI.set(-1);
                                                                                                } else {
                                                                                                    u_z_aj.set(false);
                                                                                                    u_i_bw.set(u_i_bO.get());
                                                                                                    u_str_h.set(game_engine::um_b_244(
                                                                                                        263 + game_engine::random_range(
                                                                                                            0, 7,
                                                                                                        ),
                                                                                                    ));
                                                                                                    if u_z_G.get() {
                                                                                                        um_g_340(16);
                                                                                                    } else {
                                                                                                        um_g_340(12);
                                                                                                    }
                                                                                                }
                                                                                                let key_just_released: bool = game_engine::is_key_just_released(1) || game_engine::is_key_just_released(8);
                                                                                                let key_just_released2: bool = game_engine::is_key_just_released(2) || game_engine::is_key_just_released(14);
                                                                                                let key_just_released3: bool = game_engine::is_key_just_released(3) || game_engine::is_key_just_released(10);
                                                                                                let key_just_released4: bool = game_engine::is_key_just_released(4) || game_engine::is_key_just_released(12);
                                                                                                let mut var162: bool = false;
                                                                                                let var163: i32 = um_h_345();
                                                                                                if key_just_released
                                                                                                    && u_i_bH.get() == 0
                                                                                                {
                                                                                                    k_i_s.set(
                                                                                                        (var163 / 2
                                                                                                            + k_i_s.get())
                                                                                                            % var163,
                                                                                                    );
                                                                                                }
                                                                                                if key_just_released2
                                                                                                    && u_i_bH.get() == 0
                                                                                                {
                                                                                                    k_i_s.set(
                                                                                                        (var163 * 3 / 2
                                                                                                            + k_i_s.get())
                                                                                                            % var163,
                                                                                                    );
                                                                                                }
                                                                                                if k_i_s.get() & 1 == 0 {
                                                                                                    if key_just_released3
                                                                                                        && u_i_bH.get() == 0
                                                                                                    {
                                                                                                        var162 = true;
                                                                                                        k_i_s.inc();
                                                                                                    }
                                                                                                } else if key_just_released4
                                                                                                    && u_i_bH.get() == 0
                                                                                                {
                                                                                                    var162 = true;
                                                                                                    k_i_s.dec();
                                                                                                }
                                                                                                if (key_just_released
                                                                                                    || key_just_released2
                                                                                                    || var162)
                                                                                                    && u_i_bH.get() == 0
                                                                                                {
                                                                                                    u_z_am.set(true);
                                                                                                    u_i_bN.set(u_i_bO.get());
                                                                                                    u_i_bO.set(k_i_s.get());
                                                                                                    u_i_bP.set(
                                                                                                        k_as_a.at(k_i_s.get())
                                                                                                            as i32,
                                                                                                    );
                                                                                                    if var153 != k_i_s.get() {
                                                                                                        u_i_bH.set(300);
                                                                                                    }
                                                                                                    u_i_bI.set(1);
                                                                                                }
                                                                                                if !var155 {
                                                                                                    um_y_430();
                                                                                                }
                                                                                            } else if u_i_bH.assign(
                                                                                                u_i_bH.get()
                                                                                                    - game_engine::k_i_fe.get(),
                                                                                            ) < 0
                                                                                            {
                                                                                                u_i_bH.set(0);
                                                                                            }
                                                                                        }
                                                                                        if var152 == 2 {
                                                                                            let mut sprite11: Ref<
                                                                                                animated_sprite::AnimatedSprite,
                                                                                            > = MENU_SPRITES.at(5);
                                                                                            let mut graphics29: Graphics =
                                                                                                game_engine::GRAPHICS.get();
                                                                                            sprite11.um_a_163(
                                                                                                graphics29.clone(),
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                            );
                                                                                            sprite11 = MENU_SPRITES.at(5);
                                                                                            let graphics30: Graphics =
                                                                                                game_engine::GRAPHICS.get();
                                                                                            sprite11.um_a_163(
                                                                                                graphics30.clone(),
                                                                                                1,
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                            );
                                                                                            draw_title_bar();
                                                                                            sprite11 = MENU_SPRITES.at(8);
                                                                                            let var167: i32 =
                                                                                                SCREEN_BOTTOM.get() - 48;
                                                                                            let screen_center_x6: i32 =
                                                                                                SCREEN_CENTER_X.get();
                                                                                            graphics29 =
                                                                                                game_engine::GRAPHICS.get();
                                                                                            sprite11.um_a_163(
                                                                                                graphics29.clone(),
                                                                                                0,
                                                                                                screen_center_x6,
                                                                                                var167,
                                                                                                0,
                                                                                                0,
                                                                                                0,
                                                                                            );
                                                                                            um_B_4();
                                                                                            if !um_i_359(k_i_s.get()) {
                                                                                                um_x_427();
                                                                                            }
                                                                                        }
                                                                                        break 'sw1;
                                                                                    }
                                                                                    let var169: i32 = var0;
                                                                                    if var0 == 0 {
                                                                                        um_l_382(4);
                                                                                        um_m_388(k_as_b.at(15) as i32);
                                                                                        u_i_bF.set(0);
                                                                                        set_screen_title(192);
                                                                                        um_c_285(1, 2);
                                                                                        um_a_203(u_ai_I.get());
                                                                                        u_z_am.set(true);
                                                                                    }
                                                                                    if var169 == 3 {
                                                                                        k_as_b.put(15, k_i_s.get() as i16);
                                                                                        k_i_u.set(15);
                                                                                    }
                                                                                    if var169 == 1 {
                                                                                        if u_i_bF.get() > 0 {
                                                                                            u_i_bF.dec();
                                                                                        }
                                                                                        if u_i_bC.get() == 0
                                                                                            && !u_z_B.get()
                                                                                            && u_i_bF.get() == 0
                                                                                            && handle_menu_input(1, 7, 3)
                                                                                        {
                                                                                            u_z_B.set(true);
                                                                                            u_i_bE.set(4);
                                                                                            u_i_bF.set(8);
                                                                                        }
                                                                                        if u_z_B.get() {
                                                                                            if u_i_bF.get() == 0 {
                                                                                                u_i_bD.set(i32::max(
                                                                                                    -360 - hd::MARGIN_X.get(),
                                                                                                    u_i_bD.get() - 128,
                                                                                                ));
                                                                                            }
                                                                                        } else {
                                                                                            u_i_bC.set(i32::max(
                                                                                                0,
                                                                                                u_i_bC.get() - 128,
                                                                                            ));
                                                                                        }
                                                                                        if u_z_B.get()
                                                                                            && u_i_bD.get()
                                                                                                == -360 - hd::MARGIN_X.get()
                                                                                            && u_i_bE.get() == 1
                                                                                        {
                                                                                            if k_i_s.get() < 0 {
                                                                                                u_z_B.set(false);
                                                                                            } else if u_ai_H.at(k_i_s.get()) != -1
                                                                                            {
                                                                                                SELECTED_EVENT_CATEGORY
                                                                                                    .set(0 + k_i_s.get() + 2);
                                                                                                um_g_340(u_ai_H.at(k_i_s.get()));
                                                                                            }
                                                                                        }
                                                                                        um_y_430();
                                                                                    }
                                                                                    if var169 == 2 {
                                                                                        um_b_263(4, u_ai_G.get());
                                                                                        um_x_427();
                                                                                    }
                                                                                    break 'sw1;
                                                                                }
                                                                                km_S_67(var0);
                                                                                break 'sw1;
                                                                            }
                                                                            let var170: i32 = var0;
                                                                            if var0 == 0 {
                                                                                um_l_382(5);
                                                                                um_m_388(k_as_b.at(17) as i32);
                                                                                u_z_G.set(false);
                                                                                set_screen_title(150);
                                                                                um_c_285(1, 2);
                                                                                um_a_203(u_ai_L.get());
                                                                                u_z_am.set(true);
                                                                                u_i_bF.set(0);
                                                                                um_v_421();
                                                                                if !is_sound_playing(0)
                                                                                    && (PREVIOUS_GAME_STATE.get() == 4
                                                                                        || PREVIOUS_GAME_STATE.get() == 38)
                                                                                {
                                                                                    um_b_259(0, 5, false);
                                                                                }
                                                                            }
                                                                            if var170 == 3 {
                                                                                k_as_b.put(17, k_i_s.get() as i16);
                                                                                k_i_u.set(17);
                                                                            }
                                                                            if var170 == 1 {
                                                                                if u_i_bF.get() > 0 {
                                                                                    u_i_bF.dec();
                                                                                }
                                                                                if u_i_bC.get() == 0
                                                                                    && !u_z_B.get()
                                                                                    && u_i_bF.get() == 0
                                                                                {
                                                                                    if handle_menu_input(1, 3, 3) {
                                                                                        u_z_B.set(true);
                                                                                        u_i_bE.set(5);
                                                                                        u_i_bF.set(8);
                                                                                    }
                                                                                    if game_engine::is_key_just_pressed(19)
                                                                                        || um_q_406()
                                                                                    {
                                                                                        um_l_379();
                                                                                        um_l_379();
                                                                                        um_g_340(6);
                                                                                    }
                                                                                }
                                                                                if u_z_B.get() {
                                                                                    if u_i_bF.get() == 0 {
                                                                                        u_i_bD.set(i32::max(
                                                                                            -360 - hd::MARGIN_X.get(),
                                                                                            u_i_bD.get() - 128,
                                                                                        ));
                                                                                    }
                                                                                } else {
                                                                                    u_i_bC.set(i32::max(0, u_i_bC.get() - 128));
                                                                                }
                                                                                if u_z_B.get()
                                                                                    && u_i_bD.get() == -360 - hd::MARGIN_X.get()
                                                                                    && u_i_bE.get() == 1
                                                                                {
                                                                                    if k_i_s.get() < 0 {
                                                                                        u_z_B.set(false);
                                                                                    } else if u_ai_K.at(k_i_s.get()) != -1 {
                                                                                        if k_i_s.get() == 1 {
                                                                                            SELECTED_EVENT_CATEGORY.set(0);
                                                                                        } else if k_i_s.get() == 2 {
                                                                                            SELECTED_EVENT_CATEGORY.set(1);
                                                                                        } else if k_i_s.get() == 0 {
                                                                                            SELECTED_EVENT_CATEGORY.set(0);
                                                                                            u_z_G.set(true);
                                                                                        }
                                                                                        if k_i_s.get() != 4 {
                                                                                            um_g_340(u_ai_K.at(k_i_s.get()));
                                                                                        } else {
                                                                                            um_R_47();
                                                                                            um_a_78(2, 41);
                                                                                            um_g_340(4);
                                                                                        }
                                                                                    }
                                                                                }
                                                                                um_y_430();
                                                                                um_g_341(milli_to_fixed(
                                                                                    game_engine::k_i_fe.get(),
                                                                                ));
                                                                            }
                                                                            if var170 == 2 {
                                                                                um_b_263(5, u_ai_J.get());
                                                                                um_x_427();
                                                                            }
                                                                            break 'sw1;
                                                                        }
                                                                        um_s_414(var0);
                                                                        break 'sw1;
                                                                    }
                                                                    km_T_70(var0);
                                                                    break 'sw1;
                                                                }
                                                                let mut var171: i32 = var0;
                                                                if var0 == 0 {
                                                                    um_l_382(21);
                                                                    um_m_388(0);
                                                                    set_screen_title(34);
                                                                    um_c_285(-1, 2);
                                                                    u_i_bQ.set(310);
                                                                    u_z_am.set(true);
                                                                    u_z_ag.set(false);
                                                                }
                                                                if var171 == 1 {
                                                                    u_i_bG.inc();
                                                                    u_z_ag.set(false);
                                                                    handle_menu_input_with_flag(1, 5, 5, true);
                                                                }
                                                                let mut var172: i32 = 0;
                                                                if var171 == 2
                                                                    && ({
                                                                        var172 = if u_z_am.get()
                                                                            | game_engine::HAS_JUST_RESUMED.get()
                                                                        {
                                                                            1
                                                                        } else {
                                                                            0
                                                                        };
                                                                        var172
                                                                    }) != 0
                                                                {
                                                                    let mut sprite12: Ref<animated_sprite::AnimatedSprite> =
                                                                        MENU_SPRITES.at(5);
                                                                    let mut graphics31: Graphics = game_engine::GRAPHICS.get();
                                                                    sprite12.um_a_163(graphics31.clone(), 0, 0, 0, 0, 0, 0);
                                                                    sprite12 = MENU_SPRITES.at(5);
                                                                    let graphics32: Graphics = game_engine::GRAPHICS.get();
                                                                    sprite12.um_a_163(graphics32.clone(), 1, 0, 0, 0, 0, 0);
                                                                    draw_title_bar();
                                                                    game_engine::set_translucent_fill_color(-1442840576);
                                                                    game_engine::fill_rect_translucent(
                                                                        game_engine::GRAPHICS.get(),
                                                                        0,
                                                                        48,
                                                                        SCREEN_WIDTH.get(),
                                                                        0 + SCREEN_BOTTOM.get() - 96,
                                                                    );
                                                                    sprite12 = MENU_SPRITES.at(8);
                                                                    var172 = SCREEN_BOTTOM.get() - 48;
                                                                    var171 = SCREEN_CENTER_X.get();
                                                                    let graphics33: Graphics = game_engine::GRAPHICS.get();
                                                                    sprite12.um_a_163(
                                                                        graphics33.clone(),
                                                                        0,
                                                                        var171,
                                                                        var172,
                                                                        0,
                                                                        0,
                                                                        0,
                                                                    );
                                                                    let var177: i32 = MENU_SPRITES.at(7).um_f_330(0);
                                                                    let mut var178: i32 = MENU_SPRITES.at(7).um_a_67(0);
                                                                    let var179: i32 = u_i_D.get() / 2 % var178;
                                                                    sprite12 = MENU_SPRITES.at(7);
                                                                    let mut graphics34: Graphics = game_engine::GRAPHICS.get();
                                                                    let mut var181: i32 =
                                                                        if um_k_372() && u_i_eq.get() == 1 { var179 } else { 0 };
                                                                    let mut var182: i32 =
                                                                        device_config::SCREEN_WIDTH.get() - (var177 >> 1);
                                                                    let mut var183: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
                                                                    let var184: i32 = var182;
                                                                    var178 = var181;
                                                                    graphics31 = graphics34.clone();
                                                                    sprite12.um_a_164(
                                                                        graphics31.clone(),
                                                                        1,
                                                                        var178,
                                                                        var184,
                                                                        var183,
                                                                        0,
                                                                        0,
                                                                        0,
                                                                    );
                                                                    sprite12 = MENU_SPRITES.at(7);
                                                                    graphics34 = game_engine::GRAPHICS.get();
                                                                    var181 =
                                                                        if um_k_372() && u_i_eq.get() == 0 { var179 } else { 0 };
                                                                    var182 = var177 >> 1;
                                                                    let var185: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
                                                                    var172 = var182;
                                                                    let var186: i32 = var181;
                                                                    let g8: Graphics = graphics34.clone();
                                                                    sprite12.um_a_164(
                                                                        g8.clone(),
                                                                        0,
                                                                        var186,
                                                                        var172,
                                                                        var185,
                                                                        0,
                                                                        0,
                                                                        0,
                                                                    );
                                                                    let mut var188: i32 = 0;
                                                                    let text14: JStr = game_engine::um_b_244({
                                                                        var188 = 104 + (k_i_s.get() << 1);
                                                                        var188
                                                                    });
                                                                    let shorts10: Arr<i16> =
                                                                        u_aol_c.at(2).um_a_149(text14.clone(), 440);
                                                                    sprite12 = u_aol_c.at(2);
                                                                    var178 = kifc_j::k_i_a.get();
                                                                    let shorts11: Arr<i16> = shorts10.clone();
                                                                    let text15: JStr = text14.clone();
                                                                    let graphics35: Graphics = game_engine::GRAPHICS.get();
                                                                    sprite12.um_a_167(
                                                                        graphics35.clone(),
                                                                        text15.clone(),
                                                                        shorts11.clone(),
                                                                        var178,
                                                                        80,
                                                                        0,
                                                                        -1,
                                                                        17,
                                                                        -1,
                                                                    );
                                                                    let text16: JStr = game_engine::um_b_244({
                                                                        var183 = 103 + (k_i_s.get() << 1);
                                                                        var183
                                                                    });
                                                                    let mut shorts12: Arr<i16> = Arr::<i16>::NULL;
                                                                    if ({
                                                                        shorts12 = u_aol_c.at(2).um_a_149(text16.clone(), 440);
                                                                        shorts12.clone()
                                                                    })
                                                                    .at(0)
                                                                        as i32
                                                                        > 6
                                                                    {
                                                                        var171 = shorts12.at(0) as i32
                                                                            * (u_aol_c.at(2).um_d_297()
                                                                                + u_aol_c.at(2).um_c_276());
                                                                        if u_i_bQ.get() >= 310 - var171 {
                                                                            u_i_bQ.dec();
                                                                        }
                                                                        if u_i_bQ.get() < 310 - var171 {
                                                                            u_i_bQ.set(310);
                                                                        }
                                                                    } else {
                                                                        u_i_bQ.set(120);
                                                                    }
                                                                    um_e_325(0, 117, device_config::SCREEN_WIDTH.get(), 190);
                                                                    sprite12 = u_aol_c.at(2);
                                                                    let var196: i32 = u_i_bQ.get();
                                                                    let var197: i32 = kifc_j::k_i_a.get();
                                                                    let shorts13: Arr<i16> = shorts12.clone();
                                                                    let text17: JStr = text16.clone();
                                                                    let graphics36: Graphics = game_engine::GRAPHICS.get();
                                                                    sprite12.um_a_167(
                                                                        graphics36.clone(),
                                                                        text17.clone(),
                                                                        shorts13.clone(),
                                                                        var197,
                                                                        var196,
                                                                        0,
                                                                        -1,
                                                                        17,
                                                                        -1,
                                                                    );
                                                                    let mut var201: i32 = -1;
                                                                    'sw8: {
                                                                        'case8_8: {
                                                                            'case8_7: {
                                                                                'case8_6: {
                                                                                    'case8_5: {
                                                                                        'case8_4: {
                                                                                            'case8_3: {
                                                                                                'case8_2: {
                                                                                                    'case8_1: {
                                                                                                        'case8_0: {
                                                                                                            match var183 {
                                                                                                                113 => {
                                                                                                                    break 'case8_0
                                                                                                                }
                                                                                                                115 => {
                                                                                                                    break 'case8_2
                                                                                                                }
                                                                                                                117 => {
                                                                                                                    break 'case8_3
                                                                                                                }
                                                                                                                119 => {
                                                                                                                    break 'case8_4
                                                                                                                }
                                                                                                                121 => {
                                                                                                                    break 'case8_5
                                                                                                                }
                                                                                                                123 => {
                                                                                                                    break 'case8_6
                                                                                                                }
                                                                                                                125 => {
                                                                                                                    break 'case8_7
                                                                                                                }
                                                                                                                127 => {
                                                                                                                    break 'case8_8
                                                                                                                }
                                                                                                                _ => {
                                                                                                                    break 'case8_1
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                        var201 = 2;
                                                                                                    }
                                                                                                    break 'sw8;
                                                                                                }
                                                                                                var201 = 3;
                                                                                                break 'sw8;
                                                                                            }
                                                                                            var201 = 6;
                                                                                            break 'sw8;
                                                                                        }
                                                                                        var201 = 7;
                                                                                        break 'sw8;
                                                                                    }
                                                                                    var201 = 1;
                                                                                    break 'sw8;
                                                                                }
                                                                                var201 = 0;
                                                                                break 'sw8;
                                                                            }
                                                                            var201 = 4;
                                                                            break 'sw8;
                                                                        }
                                                                        var201 = 5;
                                                                    }
                                                                    um_e_325(
                                                                        0,
                                                                        0,
                                                                        device_config::SCREEN_WIDTH.get(),
                                                                        device_config::SCREEN_HEIGHT.get(),
                                                                    );
                                                                    if var201 >= 0 {
                                                                        sprite12 = MENU_SPRITES.at(26);
                                                                        let var202: i32 = var201;
                                                                        let graphics37: Graphics = game_engine::GRAPHICS.get();
                                                                        sprite12.um_a_163(
                                                                            graphics37.clone(),
                                                                            var202,
                                                                            370,
                                                                            330,
                                                                            0,
                                                                            0,
                                                                            0,
                                                                        );
                                                                    }
                                                                    u_aol_c.at(2).um_a_72(3);
                                                                    NUMBER_BUFFER.get().delete(0, NUMBER_BUFFER.get().length());
                                                                    NUMBER_BUFFER.get().append(&jstr("< "));
                                                                    NUMBER_BUFFER.get().append(&(k_i_s.get() + 1));
                                                                    NUMBER_BUFFER.get().append(&jstr("/"));
                                                                    NUMBER_BUFFER.get().append(&21);
                                                                    NUMBER_BUFFER.get().append(&jstr(" >"));
                                                                    sprite12 = u_aol_c.at(2);
                                                                    graphics34 = game_engine::GRAPHICS.get();
                                                                    let text18: JStr = NUMBER_BUFFER.get().to_string();
                                                                    let var205: i32 = kifc_j::k_i_b.get();
                                                                    let text19: JStr = text18.clone();
                                                                    let g9: Graphics = graphics34.clone();
                                                                    sprite12.um_a_166(
                                                                        g9.clone(),
                                                                        text19.clone(),
                                                                        var205,
                                                                        400,
                                                                        17,
                                                                        true,
                                                                    );
                                                                }
                                                                break 'sw1;
                                                            }
                                                            state_about(var0);
                                                            break 'sw1;
                                                        }
                                                        um_w_426(var0);
                                                        break 'sw1;
                                                    }
                                                    km_Y_82(var0);
                                                    break 'sw1;
                                                }
                                                um_x_429(var0);
                                                break 'sw1;
                                            }
                                            um_z_435(var0);
                                            break 'sw1;
                                        }
                                        km_ai_371(var0);
                                        break 'sw1;
                                    }
                                    um_A_3(var0);
                                    break 'sw1;
                                }
                                km_ab_357(var0);
                                break 'sw1;
                            }
                            um_C_9(var0);
                            break 'sw1;
                        }
                        let var208: i32 = var0;
                        if var0 == 0 {
                            if !IS_RACE_LOADED.get() {
                                um_r_409();
                            }
                            um_ag_223();
                            IS_FIRE_HELD_AT_START.set(-1);
                            um_c_285(4, -1);
                            um_s_412();
                            u_z_e.set(false);
                            START_BOOST_CHARGE.set(0);
                        }
                        if var208 == 1 {
                            um_at_236();
                            let just_released_key3: i32 = game_engine::get_just_released_key();
                            um_ad_220();
                            if just_released_key3 == 5 || just_released_key3 == 11 || km_C_10() {
                                IS_FIRE_HELD_AT_START.set(0);
                            }
                            if just_released_key3 == 18 || game_engine::HAS_JUST_RESUMED.get() && !u_z_e.get() {
                                u_z_e.set(true);
                                u_i_bS.set(0);
                                um_g_340(33);
                            }
                            km_H_29();
                        }
                        if var208 == 2 {
                            um_ae_221();
                            if SELECTED_EVENT_CATEGORY.get() == 6 {
                                km_aH_327();
                            }
                        }
                        break 'sw1;
                    }
                    um_D_12(var0);
                    break 'sw1;
                }
                um_F_18(var0);
                break 'sw1;
            }
            let var210: i32 = var0;
            if var0 == 0 {
                um_n_394(2);
                um_o_400(0);
                set_popup_title(26);
                um_a_126(2, u_ai_D.get());
                um_c_285(1, 2);
                u_z_z.set(false);
                u_z_am.set(true);
            }
            if var210 == 4 {
                um_o_400(0);
            }
            if var210 == 5 {
                um_o_400(0);
            }
            if var210 == 1 {
                if game_engine::HAS_JUST_RESUMED.get() {
                    um_o_400(0);
                    u_z_o.set(false);
                }
                if handle_popup_navigation(7, 7) {
                    um_l_379();
                    um_O_42(3);
                    save_game_data();
                    if k_i_v.get() == 0 {
                        push_or_rewind_to_state(17);
                    } else {
                        um_R_47();
                        um_a_78(2, 41);
                        um_g_340(4);
                    }
                }
            }
            let mut var211: bool = false;
            if var210 == 2
                && ({
                    var211 = u_z_am.get() | game_engine::HAS_JUST_RESUMED.get();
                    var211
                })
            {
                let mut sprite13: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
                let graphics38: Graphics = game_engine::GRAPHICS.get();
                sprite13.um_a_163(graphics38.clone(), 0, 0, 0, 0, 0, 0);
                sprite13 = MENU_SPRITES.at(5);
                let graphics39: Graphics = game_engine::GRAPHICS.get();
                sprite13.um_a_163(graphics39.clone(), 1, 0, 0, 0, 0, 0);
                sprite13 = MENU_SPRITES.at(8);
                let var215: i32 = SCREEN_BOTTOM.get() - 48;
                let screen_center_x7: i32 = SCREEN_CENTER_X.get();
                let graphics40: Graphics = game_engine::GRAPHICS.get();
                sprite13.um_a_163(graphics40.clone(), 0, screen_center_x7, var215, 0, 0, 0);
                km_d_557(k_i_v.get(), device_config::SCREEN_WIDTH.get() >> 1, device_config::SCREEN_HEIGHT.get() >> 1);
            }
            break 'sw1;
        }
        um_H_24(var0);
    }
    if var0 == 2 && GAME_STATE.get() != 33 && GAME_STATE.get() != 34 {
        u_i_D.inc();
        RACE_FRAME_COUNT.inc();
    }
}

pub fn um_g_340(var0: i32) {
    if STATE_STACK_DEPTH.get() < 32 {
        um_e_320(var0);
        u_ai_t.get().put(STATE_STACK_DEPTH.post_inc(), var0);
    }
}

pub fn um_l_379() {
    if STATE_STACK_DEPTH.get() > 0 {
        um_e_320(u_ai_t.at(STATE_STACK_DEPTH.pre_dec() - 1));
    }
}

pub fn push_or_rewind_to_state(var0: i32) {
    let state_stack_depth2: i32 = STATE_STACK_DEPTH.get();
    let mut var2: bool = false;
    {
        let mut var3: i32 = state_stack_depth2;
        while var3 > 1 {
            if var0 == u_ai_t.at(var3 - 2) {
                var2 = true;
                STATE_STACK_DEPTH.set(var3);
                break;
            }
            var3 -= 1;
        }
    }
    if var2 {
        um_l_379();
    } else {
        um_g_340(var0);
    }
}

pub fn get_stacked_state(var0: i32) -> i32 {
    return if var0 <= 32 && var0 > 0 { u_ai_t.at(var0 - 1) } else { 0 };
}

pub fn um_a_78(var0: i32, var1: i32) {
    k_i_o.set(var0);
    k_i_p.set(var1);
}

pub fn get_load_step_count(var0: i32) -> i32 {
    if var0 & 2 != 0 {
        return 40;
    } else if var0 & 4 != 0 {
        return 18;
    } else {
        return if var0 & 8 != 0 { 40 } else { 0 };
    }
    unreachable!()
}

pub fn load_sprite_impl(
    mut var0: i32,
    mut var1: i32,
    var2: i32,
    mut var3: bool,
    mut var4: bool,
) -> Ref<animated_sprite::AnimatedSprite> {
    var4 = var4;
    var3 = var3;
    let var5: i32 = 255;
    var1 = var1;
    var0 = var0;
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    ({
        sprite = {
            let o_ = animated_sprite::AnimatedSprite::alloc();
            o_.init();
            o_
        };
        sprite.clone()
    })
    .um_a_195(game_engine::um_a_74(var0), 0);
    {
        let mut var7: i32 = 0;
        while var1 >> var7 != 0 {
            if var1 >> var7 & 1 != 0 {
                if var5 != 255 {
                    let ints: Arr<i32> = sprite.palettes.at(var7);
                    for var9 in 0..ints.len() {
                        if ints.at(var9) != 0xf800f8 {
                            ints.put(var9, ints.at(var9) & 0xffffff);
                            ints.put(var9, ints.at(var9) | var5 << 24);
                        }
                    }
                }
                if var3 {
                    sprite.um_a_85(var7, 0, -1, -1);
                }
            }
            var7 += 1;
        }
    }
    if var1 == 0 && var3 {
        sprite.um_a_85(0, 0, -1, -1);
    }
    if var3 && var4 {
        sprite.um_b_241();
    }
    return sprite.clone();
}

pub fn init_sound_system() {
    if attempt(|| {
        game_engine::load_mime_type_table(jstr("/0"));
        sound_manager::um_b_246(24);
        sound_manager::um_e_320(100);
    })
    .is_err()
    {}
}

pub fn mark_sprite_for_race_ex(var0: i32, var1: bool, var2: bool) {
    u_az_c.put(var0 << 2, true);
    u_az_c.put((var0 << 2) + 1, var1);
    u_az_c.put((var0 << 2) + 2, var2);
}

pub fn require_menu_sprite(var0: i32) {
    if var0 >= 0 {
        u_az_a.put(var0, true);
    }
}

pub fn require_menu_sprite_with(var0: i32, mut var1: i32, mut var2: bool, mut var3: bool) {
    if var0 >= 0 {
        if var0 == 61 {
            var2 = true;
            var3 = true;
        }
        var1 = ({
            var1 = 1 | (if var2 { 0x10000 } else { 0 });
            var1
        }) | (if var3 { 0x20000 } else { 0 });
        u_az_a.put(var0, true);
        u_ai_be.put(var0, var1);
    }
}

pub fn load_sprite_simple(var0: i32, var1: bool, var2: i32, var3: i32) -> Ref<animated_sprite::AnimatedSprite> {
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    ({
        sprite = {
            let o_ = animated_sprite::AnimatedSprite::alloc();
            o_.init();
            o_
        };
        sprite.clone()
    })
    .um_a_195(game_engine::um_a_74(var0), 0);
    if var1 {
        {
            let mut var5: i32 = 0;
            while var5 < sprite.palette_count.get() {
                sprite.um_a_85(var5, 0, -1, -1);
                var5 += 1;
            }
        }
        sprite.um_b_241();
    }
    return sprite.clone();
}

pub fn um_a_120(var0: i32, var1: bool) {
    MENU_SPRITES.get().put(var0, load_sprite_simple(var0, var1, 0, -1));
}

pub fn prepare_menu_sprite(var0: i32) {
    MENU_SPRITES.at(var0).um_a_85(0, 0, -1, -1);
    MENU_SPRITES.at(var0).um_b_241();
}

pub fn um_b_249(var0: i32, var1: i32) {
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    ({
        sprite = MENU_SPRITES.at(var0);
        sprite.clone()
    })
    .um_a_81(0, var1, -1);
    MENU_SPRITES.at(var0).um_b_241();
}

pub fn unload_menu_sprite(var0: i32) {
    if var0 >= 0 {
        if !MENU_SPRITES.at(var0).is_null() {
            MENU_SPRITES.at(var0).um_a_63();
        }
        MENU_SPRITES.put(var0, Ref::<animated_sprite::AnimatedSprite>::NULL);
    }
}

pub fn um_c_285(var0: i32, var1: i32) {
    k_i_r.set(var0);
    k_i_q.set(var1);
}

pub fn get_soft_key_label(var0: i32) -> JStr {
    return if var0 < 4 && var0 > -1 { k_astr_a.at(var0) } else { JStr::NULL };
}

pub fn km_j_635() -> bool {
    return SELECTED_EVENT_CATEGORY.get() == 6 && GAME_STATE.get() == 42;
}

pub fn um_l_382(var0: i32) {
    if k_as_a.get().is_null() {
        k_as_a.set(Arr::<i16>::new(32));
    } else {
        for var1 in 0..32 {
            k_as_a.put(var1, 0);
        }
    }
    u_i_bE.set(var0);
    k_i_s.set(0);
    k_i_t.set(var0);
    u_z_B.set(false);
}

pub fn um_m_388(mut var0: i32) {
    if var0 >= k_i_t.get() && k_i_t.get() != 0 {
        var0 %= k_i_t.get();
    }
    k_i_s.set(var0);
}

pub fn handle_menu_input(var0: i32, var1: i32, var2: i32) -> bool {
    return um_a_102(1, -1, var1, var2, false, false);
}

pub fn handle_menu_input_with_flag(var0: i32, var1: i32, var2: i32, var3: bool) -> bool {
    return um_a_102(var0, -1, var1, var2, var3, false);
}

pub fn um_a_105(var0: i32, var1: i32, var2: i32, var3: bool, var4: bool, var5: bool) -> bool {
    return um_a_102(1, -1, 7, var2, false, var4);
}

pub fn um_a_102(mut var0: i32, var1: i32, var2: i32, var3: i32, mut var4: bool, param5: bool) -> bool {
    let mut var5: i32 = if param5 { 1 } else { 0 };
    let mut ints: Arr<Arr<i32>> = Arr::<Arr<i32>>::NULL;
    match GAME_STATE.get() {
        6 => {
            let mut var7: i32 = k_i_t.get();
            if !in_game_promotion::um_a_64() && GAME_STATE.get() == 6 {
                var7 -= 1;
            }
            ints = um_a_83(k_i_t.get(), 10, 70 + (uifc_z::u_i_d.get() - uifc_z::u_i_e.get() * var7) / 2);
        }
        15 => {
            ints = um_a_83(k_i_t.get(), 10, 70 + (uifc_z::u_i_d.get() - uifc_z::u_i_e.get() * k_i_t.get()) / 2);
        }
        17 => {
            ints = um_a_83(k_i_t.get(), 10, 70 + (uifc_z::u_i_d.get() - uifc_z::u_i_e.get() * k_i_t.get()) / 2);
        }
        18 => {
            u_z_ag.set(false);
            u_z_ah.set(false);
        }
        30 => {
            ints = if hd::EXTRAS.get() {
                hd::option_rects(k_i_t.get())
            } else {
                um_a_83(
                    k_i_t.get(),
                    (device_config::SCREEN_WIDTH.get() >> 1) - (MENU_SPRITES.at(63).um_f_330(3) >> 1),
                    (device_config::SCREEN_HEIGHT.get() - MENU_SPRITES.at(63).um_g_339(3) * k_i_t.get() >> 1) - -22,
                )
            };
        }
        31 => {
            um_m_389(k_i_t.get());
            u_aai_o.set(Arr::<Arr<i32>>::NULL);
        }
        32 => {
            ints = Arr::<Arr<i32>>::NULL;
            u_z_ag.set(false);
            u_z_ah.set(false);
        }
        34 => {
            ints = um_a_206(Arr::<i32>::new(k_i_t.get()));
        }
        _ => {
            ints = um_a_83(k_i_t.get(), 10, 70 + (uifc_z::u_i_d.get() - uifc_z::u_i_e.get() * 6) / 2);
        }
    }
    if !ints.is_null() {
        u_z_ag.set(false);
        u_z_ah.set(false);
        if GAME_STATE.get() != 33 && GAME_STATE.get() != 14 && GAME_STATE.get() != 12 && GAME_STATE.get() != 16 {
            for var8 in 0..ints.len() {
                if um_b_275(ints.at(var8)) {
                    u_z_z.set(true);
                    k_i_s.set(var8);
                    u_z_am.set(true);
                    u_z_ag.set(true);
                }
                if um_a_204(ints.at(var8)) {
                    u_z_z.set(true);
                    k_i_s.set(var8);
                    u_z_am.set(true);
                    u_z_ah.set(true);
                }
            }
        }
    }
    var5 = game_engine::get_just_released_key();
    if var4 {
        'sw3: {
            'case3_4: {
                'case3_3: {
                    'case3_2: {
                        'case3_1: {
                            'case3_0: {
                                match var5 {
                                    1 | 8 => break 'case3_0,
                                    2 | 14 => break 'case3_1,
                                    3 | 10 => break 'case3_2,
                                    4 | 12 => break 'case3_3,
                                    5 | 6 | 7 | 9 | 11 | 13 => break 'case3_4,
                                    _ => break 'sw3,
                                }
                            }
                            var5 = 3;
                            break 'sw3;
                        }
                        var5 = 4;
                        break 'sw3;
                    }
                    var5 = 1;
                    break 'sw3;
                }
                var5 = 2;
            }
        }
    }
    var4 = game_engine::is_key_held(18) || game_engine::is_key_held(5) || game_engine::is_key_held(11) || um_n_392();
    let mut var9: bool = u_z_ag.get();
    if var2 & 1 != 0 {
        if var4 || var5 != 1 && var5 != 8 {
            if var4 || var5 != 2 && var5 != 14 {
                if var4 || var5 != 3 && var5 != 10 && !u_z_ah.get() {
                    if !var4 && (var5 == 4 || var5 == 12 || u_z_ah.get()) && var0 > 1 {
                        k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 + 1) % var0) as i16);
                        var9 = true;
                    }
                } else if var0 > 1 {
                    k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 - 1 + var0) % var0) as i16);
                    var9 = true;
                }
            } else if k_i_t.get() > 1 {
                var0 = k_i_s.get();
                loop {
                    k_i_s.set((k_i_s.get() + 1) % k_i_t.get());
                    if !(var1 & 1 << k_i_s.get() == 0 && k_i_s.get() != var0) {
                        break;
                    }
                }
                if var0 != k_i_s.get() {
                    var9 = true;
                }
            }
        } else {
            var0 = k_i_s.get();
            loop {
                k_i_s.set((k_i_s.get() - 1 + k_i_t.get()) % k_i_t.get());
                if !(var1 & 1 << k_i_s.get() == 0 && k_i_s.get() != var0) {
                    break;
                }
            }
            if var0 != k_i_s.get() {
                var9 = true;
            }
        }
        if var9 {
            u_z_am.set(true);
            if GAME_STATE.get() != 6 && GAME_STATE.get() != 33 && GAME_STATE.get() != 17 && GAME_STATE.get() != 15 {
                u_i_bA.set(device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get());
                u_i_bG.set(0);
            }
            u_i_bQ.set(310);
        }
    }
    if var2 & 2 == 0 || var5 != 18 && var5 != 5 && var5 != 11 && !u_z_ah.get() && !um_n_392() {
        if var2 & 4 != 0 && var5 == 19 || um_q_406() {
            um_l_379();
            u_i_bG.set(0);
        }
        return false;
    } else {
        if var3 & 2 != 0
            && GAME_STATE.get() != 30
            && GAME_STATE.get() != 34
            && (!k_z_h.get() || GAME_STATE.get() != 33 || k_i_s.get() != 0)
        {
            um_a_109(0, 21, false, 0);
        }
        u_i_bG.set(0);
        return true;
    }
    unreachable!()
}

pub fn um_n_394(var0: i32) {
    k_i_v.set(0);
    k_i_w.set(var0);
}

pub fn um_a_126(var0: i32, ints: Arr<i32>) {
    u_i_cy.set(var0);
    u_ai_ag.set(ints.clone());
}

pub fn um_o_400(var0: i32) {
    k_i_v.set(0);
    u_z_am.set(true);
}

pub fn handle_popup_navigation(var0: i32, var1: i32) -> bool {
    return um_a_108(var0, var1, false);
}

pub fn um_a_108(var0: i32, var1: i32, param2: bool) -> bool {
    let mut var2: i32 = if param2 { 1 } else { 0 };
    let mut ints: Arr<Arr<i32>> = Arr::<Arr<i32>>::NULL;
    if !({
        ints = um_a_206(u_ai_ag.get());
        ints.clone()
    })
    .is_null()
    {
        u_z_ae.set(false);
        u_z_af.set(false);
        {
            let mut var4: i32 = 0;
            while var4 < u_ai_ag.len() {
                if um_b_275(ints.at(var4)) {
                    u_z_z.set(true);
                    k_i_v.set(var4);
                    u_z_am.set(true);
                    u_z_ae.set(true);
                }
                if um_a_204(ints.at(var4)) {
                    u_z_z.set(true);
                    k_i_v.set(var4);
                    u_z_am.set(true);
                    u_z_af.set(true);
                }
                var4 += 1;
            }
        }
    }
    var2 = game_engine::get_just_released_key();
    let key_held: bool =
        game_engine::is_key_held(18) || game_engine::is_key_held(5) || game_engine::is_key_held(11) || um_n_392();
    let mut var6: bool = u_z_ae.get();
    if var0 & 1 != 0 {
        if key_held || var2 != 1 && var2 != 8 {
            if !key_held && (var2 == 2 || var2 == 14) && k_i_w.get() > 1 {
                k_i_v.set((k_i_v.get() + 1) % k_i_w.get());
                var6 = true;
            }
        } else if k_i_w.get() > 1 {
            k_i_v.set((k_i_v.get() - 1 + k_i_w.get()) % k_i_w.get());
            var6 = true;
        }
        if var6 {
            u_z_am.set(true);
        }
    }
    if var0 & 2 == 0 || var2 != 18 && var2 != 5 && var2 != 11 && !u_z_af.get() && !um_n_392() {
        if var0 & 4 != 0 && var2 == 19 || um_q_406() {
            um_l_379();
        }
        return false;
    } else {
        if var1 & 2 != 0 {
            if GAME_STATE.get() != 30 && GAME_STATE.get() != 34 {
                um_a_109(0, 21, false, 0);
            }
            if attempt(|| {}).is_err() {}
        }
        return true;
    }
    unreachable!()
}

pub fn um_n_391() {
    if !k_ai_e.get().is_null() {
        let mut bytes: Arr<i8> = Arr::<i8>::NULL;
        ({
            bytes = Arr::<i8>::new((k_ai_e.len() << 2) + (k_ai_f.len() << 2) + 1);
            bytes.clone()
        })
        .put(0, (k_ai_e.len() + k_ai_f.len()) as i8);
        {
            let mut var1: i32 = 0;
            while var1 < k_ai_e.len() {
                write_int_le(bytes.clone(), 1 + (var1 << 2), k_ai_e.at(var1));
                var1 += 1;
            }
        }
        {
            let mut var2: i32 = 0;
            while var2 < k_ai_f.len() {
                write_int_le(bytes.clone(), 1 + (var2 << 2) + (k_ai_e.len() << 2), k_ai_f.at(var2));
                var2 += 1;
            }
        }
        game_engine::save_rms(jstr("Sonic_Racing_Mode_Record"), bytes.clone());
    }
}

pub fn um_o_397() {
    if !k_ai_d.get().is_null() {
        let mut bytes: Arr<i8> = Arr::<i8>::NULL;
        ({
            bytes = Arr::<i8>::new((k_ai_d.len() << 2) + 1);
            bytes.clone()
        })
        .put(0, k_ai_d.len() as i8);
        {
            let mut var1: i32 = 0;
            while var1 < k_ai_d.len() {
                write_int_le(bytes.clone(), 1 + (var1 << 2), k_ai_d.at(var1));
                var1 += 1;
            }
        }
        game_engine::save_rms(jstr("Sonic_Racing_Time_Attack"), bytes.clone());
    }
}

pub fn save_game_data() {
    let mut bytes: Arr<i8> = Arr::<i8>::NULL;
    ({
        bytes = Arr::<i8>::new(save_record_layout::RECORD_SIZE.get());
        bytes.clone()
    })
    .put(0, save_record_layout::RECORD_SIZE.get() as i8);
    bytes.put(1, k_i_x.get() as i8);
    write_int_le(bytes.clone(), 2, UNLOCKED_DRIVER_FLAGS.get());
    write_int_le(bytes.clone(), 6, UNLOCKED_TRACK_FLAGS.get());
    write_int_le(bytes.clone(), 10, UNLOCKED_CLASS_FLAGS.get());
    bytes.put(14, k_i_cj.get() as i8);
    bytes.put(15, k_i_ck.get() as i8);
    write_int_le(bytes.clone(), 16, COMPLETED_CUP_FLAGS.get());
    bytes.put(17, (if u_z_as.get() { 1 } else { 0 }) as i8);
    write_int_le(bytes.clone(), 19, UNLOCKED_CUP_FLAGS.get());
    for var1 in 0..6 {
        write_int_le(bytes.clone(), 23 + (var1 << 2), UNUSED_SAVED_INTS.at(var1));
    }
    {
        let mut var2: i32 = 0;
        while var2 < CUP_MEDAL_FLAGS.len() {
            write_int_le(bytes.clone(), 47 + (var2 << 2), CUP_MEDAL_FLAGS.at(var2));
            var2 += 1;
        }
    }
    write_int_le(bytes.clone(), save_record_layout::NEW_CUP_FLAGS_OFFSET.get(), NEW_CUP_FLAGS.get());
    bytes.put(save_record_layout::VIBRATION_FLAG_OFFSET.get(), (if IS_VIBRATION_ENABLED.get() { 1 } else { 0 }) as i8);
    game_engine::save_rms(jstr("Sonic_Racing"), bytes.clone());
}

pub fn write_int_le(bytes: Arr<i8>, var1: i32, mut var2: i32) {
    for var3 in 0..4 {
        bytes.put(var1 + var3, var2 as i8);
        var2 >>= 8;
    }
}

pub fn read_int_le_2(bytes: Arr<i8>, var1: i32) -> i32 {
    let mut var2: i32 = 0;
    for var3 in 0..4 {
        var2 += (bytes.at(var1 + var3) as i32 & 255) << var3 * 8;
    }
    return var2;
}

pub fn um_a_188(var0: bool) {
    k_z_g.set(var0);
}

pub fn is_sound_playing(var0: i32) -> bool {
    if k_z_g.get() {
        match attempt(|| {
            return Some(sound_manager::um_a_73(0));
        }) {
            Ok(Some(v_)) => return v_,
            Ok(None) => {}
            Err(_) => {}
        }
    }
    return false;
}

pub fn km_g_603(var0: i32) -> bool {
    return if var0 == -1 { false } else { var0 <= 7 || hd::is_music(var0) };
}

pub fn km_B_7(var0: i32) -> i32 {
    if k_z_i.get() && var0 == 11 {
        return 12;
    }
    let mut var1: i32 = 0;
    match var0 {
        11 => {
            var1 = 1;
        }
        14 => {
            var1 = 8;
        }
        15 => {
            var1 = 6;
        }
        16 => {
            var1 = 9;
        }
        17 => {
            var1 = 10;
        }
        18 => {
            var1 = 4;
        }
        20 => {
            var1 = 7;
        }
        21 => {
            var1 = 5;
        }
        22 => {
            var1 = 2;
        }
        23 => {
            var1 = 3;
        }
        _ => {
            var1 = 0;
        }
    }
    return var1;
}

pub fn um_b_259(var0: i32, var1: i32, var2: bool) {
    um_a_109(0, var1, var2, 0);
}

pub fn um_a_109(var0: i32, var1: i32, var2: bool, mut var3: i32) {
    if k_z_g.get() {
        if var1 < 0 {
            return;
        }
        match attempt(|| {
            if !u_az_b.at(var1) {
                return Some(());
            }
            if sound_manager::um_a_73(var0) && !km_g_603(var1) {
                if km_g_603(k_i_y.get()) {
                    return Some(());
                }
                if km_B_7(var1) < km_B_7(sound_manager::get_channel_sound_id(var0)) {
                    return Some(());
                }
                if km_B_7(var1) < km_B_7(k_i_y.get()) {
                    return Some(());
                }
            }
            if var1 > 7 && !hd::is_music(var1) {
                var3 = 7;
            }
            sound_manager::um_a_89(var0, var1, 1, 100, var3);
            k_i_y.set(var1);
            None
        }) {
            Ok(Some(v_)) => return,
            Ok(None) => {}
            Err(_) => {}
        }
        if k_z_i.get() && var1 == 11 {
            k_z_i.set(false);
        }
    }
}

pub fn um_p_404(var0: i32) {
    if attempt(|| {
        k_i_y.set(-1);
        sound_manager::um_d_303(0);
    })
    .is_err()
    {}
}

pub fn show_on_display_0() {
    um_a_62();
    if um_a_62() != 21 {
        um_p_404(0);
        return;
    }
}

pub fn um_a_62() -> i32 {
    if k_z_g.get() {
        return k_i_y.get();
    } else {
        return -1;
    }
    unreachable!()
}

pub fn um_q_405() {
    um_b_274(false);
    if !IS_RACE_FINISHED.get() {
        let mut var0: i32 = 0;
        let mut var1: i32 = ({
            var0 = MENU_SPRITES.at(64).um_f_330(1);
            var0
        }) >> 2;
        let mut var2: i32 = device_config::SCREEN_WIDTH.get() - var0 - var1;
        let var3: i32 = MENU_SPRITES.at(64).um_g_339(1);
        let var4: i32 = hd::steer_y() - var3 / 2;
        if km_b_408() {
            let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
            let graphics: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics.clone(), 1, var1, var4, 0, 0, 0);
        } else {
            let sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
            let graphics2: Graphics = game_engine::GRAPHICS.get();
            sprite2.um_a_163(graphics2.clone(), 0, var1, var4, 0, 0, 0);
        }
        if km_e_570() {
            let sprite3: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
            let graphics3: Graphics = game_engine::GRAPHICS.get();
            sprite3.um_a_163(graphics3.clone(), 3, var2, var4, 0, 0, 0);
        } else {
            let sprite4: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
            let graphics4: Graphics = game_engine::GRAPHICS.get();
            sprite4.um_a_163(graphics4.clone(), 2, var2, var4, 0, 0, 0);
        }
        var0 = MENU_SPRITES.at(64).um_g_339(4);
        var1 = device_config::SCREEN_HEIGHT.get() - var0 - 10;
        if SELECTED_EVENT_CATEGORY.get() == 6 {
            var1 = device_config::SCREEN_HEIGHT.get() - var0 - MENU_SPRITES.at(63).um_g_339(3);
        }
        if um_a_64() {
            let sprite5: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
            var2 = var1;
            let graphics5: Graphics = game_engine::GRAPHICS.get();
            sprite5.um_a_163(graphics5.clone(), 5, 15, var2, 0, 0, 0);
        } else {
            let sprite6: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
            var2 = var1;
            let graphics6: Graphics = game_engine::GRAPHICS.get();
            sprite6.um_a_163(graphics6.clone(), 4, 15, var2, 0, 0, 0);
        }
    }
    draw_weather_type1();
    if !IS_RACE_FINISHED.get() {
        um_ai_225();
        if SELECTED_EVENT_CATEGORY.get() == 6 {
            km_aH_327();
        }
    }
    if IS_RACE_FINISHED.get() {
        if u_z_Q.get() && um_i_356() {
            u_aol_c.at(2).um_a_72(0);
            let sprite7: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let graphics7: Graphics = game_engine::GRAPHICS.get();
            let text: JStr = game_engine::um_b_244(50);
            let var20: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var21: i32 = device_config::SCREEN_HEIGHT.get() - 14;
            let var22: i32 = var20;
            let text2: JStr = text.clone();
            let g: Graphics = graphics7.clone();
            sprite7.um_a_166(g.clone(), text2.clone(), var22, var21, 3, true);
        }
        let var25: i32 = 0;
        match RACE_EVENT_TYPE.at(var25) {
            0 | 5 => {
                u_ox_a.get().um_a_63();
                if u_z_Q.get() {
                    let sprite8: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(15);
                    let var27: i32 = race_hud_layout::LOSE_PICTURE_Y.get();
                    let var28: i32 = race_hud_layout::LOSE_PICTURE_X.get();
                    let race_position: i32 = PLAYER_RACER.get().race_position.get();
                    let graphics8: Graphics = game_engine::GRAPHICS.get();
                    sprite8.um_a_163(graphics8.clone(), race_position, var28, var27, 0, 0, 0);
                }
            }
            1 | 2 | 3 | 4 | 6 | 7 | 8 | 9 | 10 | 11 | 12 => {
                if u_z_P.get() {
                    if u_z_ao.get() {
                        u_ox_a.get().um_a_63();
                        if u_z_Q.get() {
                            let sprite9: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(15);
                            let var32: i32 = 14 + PLAYER_RACER.get().race_position.get();
                            let var33: i32 = race_hud_layout::LOSE_PICTURE_Y.get();
                            let var34: i32 = race_hud_layout::LOSE_PICTURE_X.get();
                            let var35: i32 = var32;
                            let graphics9: Graphics = game_engine::GRAPHICS.get();
                            sprite9.um_a_163(graphics9.clone(), var35, var34, var33, 0, 0, 0);
                        }
                    } else {
                        u_ox_a.get().um_a_63();
                        let sprite10: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(15);
                        let var38: i32 = race_hud_layout::LOSE_PICTURE_Y.get();
                        let var39: i32 = race_hud_layout::LOSE_PICTURE_X.get();
                        let graphics10: Graphics = game_engine::GRAPHICS.get();
                        sprite10.um_a_163(graphics10.clone(), 13, var39, var38, 0, 0, 0);
                    }
                }
            }
            _ => {}
        }
    }
    km_H_29();
}

pub fn um_r_409() {
    race_entity::IS_ITEM_BOX_EFFECT_ACTIVE.set(false);
    race_entity::IS_RING_EFFECT_ACTIVE.set(false);
    race_entity::IS_CRASH_EFFECT_ACTIVE.set(false);
    reset_segment_marks();
    DYNAMIC_ROAD_OBJECTS.set(Arr::<i32>::NULL);
    race_effects::init_effect_pool();
    race_entity::deactivate_all_projectiles();
    k_i_cs.set(0);
    let mut var0: i32 = 0;
    let mut ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
    var0 = 0;
    LAP_COUNT.set(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(5));
    var0 = 0;
    if RACE_EVENT_TYPE.at(var0) as i32 == 0 && !u_z_G.get() {
        LAP_COUNT.set(k_as_b.at(13) as i32 + 1);
    }
    u_ai_s.set(Arr::<i32>::new(RACERS.len()));
    u_ai_bg.set(Arr::<i32>::new(LAP_COUNT.get()));
    u_i_fx.set(0);
    u_i_fy.set(0);
    u_z_ap.set(true);
    var0 = 0;
    u_i_fz.set(milli_to_fixed(TRACK_INFO_E.at(RACE_TRACK_INDEX.at(var0) as i32).at(0) * 10));
    IS_RACE_LOADED.set(true);
    u_z_aq.set(false);
    IS_RACE_FINISHED.set(false);
    IS_STOP_AND_GO_PENALTY_ACTIVE.set(false);
    var0 = 0;
    'sw1: {
        'case1_10: {
            'case1_9: {
                'case1_8: {
                    'case1_7: {
                        'case1_6: {
                            'case1_5: {
                                'case1_4: {
                                    'case1_3: {
                                        'case1_2: {
                                            'case1_1: {
                                                'case1_0: {
                                                    match RACE_EVENT_TYPE.at(var0) {
                                                        0 | 2 => break 'case1_0,
                                                        1 | 12 => break 'case1_1,
                                                        3 => break 'case1_2,
                                                        4 => break 'case1_3,
                                                        5 => break 'case1_4,
                                                        7 => break 'case1_6,
                                                        8 => break 'case1_7,
                                                        9 => break 'case1_8,
                                                        10 => break 'case1_9,
                                                        11 => break 'case1_10,
                                                        _ => break 'case1_5,
                                                    }
                                                }
                                                var0 = 0;
                                                ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                                                var0 = 0;
                                                RING_LIMIT.set(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(1));
                                                break 'sw1;
                                            }
                                            TIME_ATTACK_TIME.set(0);
                                            var0 = 0;
                                            ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                                            var0 = 0;
                                            TIME_ATTACK_ZONE_START.set(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(6));
                                            var0 = 0;
                                            ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                                            var0 = 0;
                                            TIME_ATTACK_ZONE_END.set(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(7));
                                            if TIME_ATTACK_ZONE_START.get() == -1 {
                                                TIME_ATTACK_ZONE_START.set(SEGMENT_COUNT.get() - 1);
                                            }
                                            if TIME_ATTACK_ZONE_END.get() == -1 {
                                                TIME_ATTACK_ZONE_END.set(SEGMENT_COUNT.get());
                                            }
                                            TIME_ATTACK_ZONE_END
                                                .set(TIME_ATTACK_ZONE_END.get() + TIME_ATTACK_ZONE_START.get() + 1);
                                            TIME_ATTACK_MEDAL_TIMES.set(Arr::<i32>::new(3));
                                            {
                                                let mut var2: i32 = 0;
                                                while var2 < TIME_ATTACK_MEDAL_TIMES.len() {
                                                    TIME_ATTACK_MEDAL_TIMES.put(var2, k_ai_d.at(k_as_b.at(12) as i32 * 3 + var2));
                                                    var2 += 1;
                                                }
                                            }
                                            if TIME_ATTACK_MEDAL_TIMES.at(0) == 0 {
                                                HAS_NO_RECORD_YET.set(true);
                                            } else {
                                                HAS_NO_RECORD_YET.set(false);
                                                u_i_ca.set(TIME_ATTACK_MEDAL_TIMES.at(0));
                                            }
                                            break 'sw1;
                                        }
                                        DRIFT_SCORE.set(0);
                                        var0 = 0;
                                        ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                                        var0 = 0;
                                        DRIFT_ZONE_START.set(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(6));
                                        var0 = 0;
                                        ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                                        var0 = 0;
                                        DRIFT_ZONE_END.set(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(7));
                                        if DRIFT_ZONE_START.get() == -1 {
                                            DRIFT_ZONE_START.set(SEGMENT_COUNT.get() - 1);
                                        }
                                        if DRIFT_ZONE_END.get() == -1 {
                                            DRIFT_ZONE_END.set(SEGMENT_COUNT.get());
                                        }
                                        DRIFT_ZONE_END.set(DRIFT_ZONE_END.get() + DRIFT_ZONE_START.get() + 1);
                                        DRIFT_MEDAL_SCORES.set(Arr::<i32>::new(3));
                                        {
                                            let mut var3: i32 = 0;
                                            while var3 < DRIFT_MEDAL_SCORES.len() {
                                                var0 = 0;
                                                let ints2: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                                                var0 = 0;
                                                DRIFT_MEDAL_SCORES
                                                    .put(var3, ints2.at(RACE_VARIANT_INDEX.at(var0) as i32).at(var3 + 1));
                                                var3 += 1;
                                            }
                                        }
                                        break 'sw1;
                                    }
                                    um_k_377(0, milli_to_fixed(game_engine::random_range(8, 12) * 1000));
                                    IS_STOP_AND_GO_PENALTY_ACTIVE.set(false);
                                    STOP_AND_GO_VIOLATION_COUNT.set(0);
                                    STOP_AND_GO_TIME.set(0);
                                    if STOP_AND_GO_BEST_SCORE.assign(k_ai_e.at(k_as_b.at(12) as i32)) == 0 {
                                        HAS_NO_RECORD_YET.set(true);
                                    } else {
                                        u_i_ca.set(STOP_AND_GO_BEST_SCORE.get());
                                        HAS_NO_RECORD_YET.set(false);
                                    }
                                    break 'sw1;
                                }
                                LAST_BUT_NOT_LEAST_SCORE.set(0);
                                LAST_BUT_NOT_LEAST_TICK_MS.set(rt::host_now_0());
                                if LAST_BUT_NOT_LEAST_BEST_SCORE.assign(k_ai_f.at(k_as_b.at(12) as i32)) == 0 {
                                    HAS_NO_RECORD_YET.set(true);
                                } else {
                                    HAS_NO_RECORD_YET.set(false);
                                }
                            }
                            break 'sw1;
                        }
                        u_i_cG.set(0);
                        var0 = 0;
                        ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                        var0 = 0;
                        let var5: i32 = u_i_cE.assign(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(6));
                        var0 = 0;
                        let ints3: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                        var0 = 0;
                        u_i_cF.set(var5 + ints3.at(RACE_VARIANT_INDEX.at(var0) as i32).at(7));
                        u_ai_ai.set(Arr::<i32>::new(3));
                        {
                            let mut var7: i32 = 0;
                            while var7 < u_ai_ai.len() {
                                var0 = 0;
                                let ints4: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                                var0 = 0;
                                u_ai_ai
                                    .get()
                                    .put(var7, milli_to_fixed(ints4.at(RACE_VARIANT_INDEX.at(var0) as i32).at(var7 + 1)));
                                var7 += 1;
                            }
                        }
                        break 'sw1;
                    }
                    u_i_cD.set(0);
                    var0 = 0;
                    ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                    var0 = 0;
                    let var9: i32 = u_i_cB.assign(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(6));
                    var0 = 0;
                    let ints5: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                    var0 = 0;
                    u_i_cC.set(var9 + ints5.at(RACE_VARIANT_INDEX.at(var0) as i32).at(7));
                    u_ai_ah.set(Arr::<i32>::new(3));
                    {
                        let mut var11: i32 = 0;
                        while var11 < u_ai_ah.len() {
                            var0 = 0;
                            let ints6: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                            var0 = 0;
                            u_ai_ah.get().put(var11, milli_to_fixed(ints6.at(RACE_VARIANT_INDEX.at(var0) as i32).at(var11 + 1)));
                            var11 += 1;
                        }
                    }
                    break 'sw1;
                }
                MAYBE_EVENT_TIMER_EVENT9.set(0);
                var0 = 0;
                ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                var0 = 0;
                let var13: i32 = EVENT_ZONE_START_EVENT9.assign(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(6));
                var0 = 0;
                let ints7: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                var0 = 0;
                EVENT_ZONE_END_EVENT9.set(var13 + ints7.at(RACE_VARIANT_INDEX.at(var0) as i32).at(7));
                MEDAL_TIMES_EVENT9.set(Arr::<i32>::new(3));
                {
                    let mut var15: i32 = 0;
                    while var15 < MEDAL_TIMES_EVENT9.len() {
                        var0 = 0;
                        let ints8: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                        var0 = 0;
                        MEDAL_TIMES_EVENT9
                            .get()
                            .put(var15, milli_to_fixed(ints8.at(RACE_VARIANT_INDEX.at(var0) as i32).at(var15 + 1)));
                        var15 += 1;
                    }
                }
                break 'sw1;
            }
            EVENT_TIMER_EVENT10.set(0);
            EVENT_PHASE_TIMER_EVENT10.set(0);
            EVENT_COUNTER_EVENT10.set(0);
            MEDAL_TIMES_EVENT10.set(Arr::<i32>::new(3));
            {
                let mut var17: i32 = 0;
                while var17 < MEDAL_TIMES_EVENT10.len() {
                    var0 = 0;
                    let ints9: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
                    var0 = 0;
                    MEDAL_TIMES_EVENT10
                        .get()
                        .put(var17, milli_to_fixed(ints9.at(RACE_VARIANT_INDEX.at(var0) as i32).at(var17 + 1)));
                    var17 += 1;
                }
            }
            EVENT_STATE_EVENT10.set(0);
            break 'sw1;
        }
        var0 = 0;
        ints = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
        var0 = 0;
        let var19: i32 = EVENT_ZONE_START_EVENT11.assign(ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(6));
        var0 = 0;
        let ints10: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
        var0 = 0;
        EVENT_ZONE_END_EVENT11.set(var19 + ints10.at(RACE_VARIANT_INDEX.at(var0) as i32).at(7));
    }
    if RACER_GRID_ORDER.get().is_null() {
        RACER_GRID_ORDER.set(Arr::<i32>::new(RACERS.len()));
        {
            let mut var21: i32 = 0;
            while var21 < RACERS.len() {
                RACER_GRID_ORDER.put(var21, RACERS.at(var21).racer_id.get());
                var21 += 1;
            }
        }
    } else {
        {
            let mut var22: i32 = 0;
            while var22 < RACERS.len() {
                if RACERS.at(var22).racer_id.get() != RACER_GRID_ORDER.at(var22) {
                    {
                        let mut var23: i32 = var22 + 1;
                        while var23 < RACERS.len() {
                            if RACERS.at(var23).racer_id.get() == RACER_GRID_ORDER.at(var22) {
                                let racer: Ref<race_entity::RaceEntity> = RACERS.at(var22);
                                RACERS.put(var22, RACERS.at(var23));
                                RACERS.put(var23, racer.clone());
                                break;
                            }
                            var23 += 1;
                        }
                    }
                }
                var22 += 1;
            }
        }
    }
    race_effects::reset_event_timer();
    race_entity::place_racers_on_start_grid();
    u_i_fg.set(0);
    u_i_fh.set(-1);
    u_j_d.set(-1);
    u_i_aD.set(50 + (k_as_b.at(18) as i32 - 1) * 25);
    let var25: i32 = game_engine::FIXED_ONE.get() * u_i_aD.get() / 100;
    race_entity::u_i_aq.set(um_b_251(race_entity::u_i_ak.get(), race_entity::u_i_al.get(), var25));
    race_entity::u_i_ar.set(um_b_251(race_entity::u_i_am.get(), race_entity::u_i_an.get(), var25));
    race_entity::u_i_as.set(um_b_251(race_entity::u_i_ao.get(), race_entity::u_i_ap.get(), var25));
    km_aE_322(1);
    PLAYER_RACER.get().is_active.set(true);
    PLAYER_RACER.get().current_gear.set(1);
    race_entity::u_i_F.set(0);
    race_entity::k_i_X.set(0);
    um_af_222();
    CAMERA_PITCH.set(0);
    BACKGROUND_YAW_ACCUM.set(0);
    BACKGROUND_PITCH_ACCUM.set(0);
    u_z_M.set(false);
    RACE_START_PHASE.set(0);
    CAMERA_YAW.set(0);
    CAMERA_YAW_EXTRA.set(0);
    CAMERA_LATERAL.set(PLAYER_RACER.get().lateral_position.get());
    CAMERA_PROGRESS.set(0);
    CAMERA_SEGMENT.set(0);
    u_i_eV.set(0);
    u_i_eX.set(0);
    u_i_eY.set(0);
    u_i_eQ.set(0);
    randomize_speed_lines();
    race_entity::um_c_277();
    race_entity::reset_dust_puffs();
    um_ac_219();
    RACE_FRAME_COUNT.set(0);
    race_entity::u_i_G.set(0);
    var0 = 0;
    ints = EVENT_COLLECTIBLES.at(RACE_TRACK_INDEX.at(var0) as i32);
    var0 = 0;
    if !ints.at(RACE_VARIANT_INDEX.at(var0) as i32).is_null() {
        let mut var26: i32 = 0;
        loop {
            var0 = 0;
            let ints11: Arr<i32> = EVENT_COLLECTIBLE_COUNT.at(RACE_TRACK_INDEX.at(var0) as i32);
            var0 = 0;
            if var26 >= ints11.at(RACE_VARIANT_INDEX.at(var0) as i32) {
                break;
            }
            var0 = 0;
            ints = EVENT_COLLECTIBLES.at(RACE_TRACK_INDEX.at(var0) as i32);
            var0 = 0;
            ints.at(RACE_VARIANT_INDEX.at(var0) as i32).put(var26 * 6 + 5, 0);
            var26 += 1;
        }
    }
    IS_SHARP_CURVE_AHEAD.set(false);
    u_z_aa.set(true);
    u_i_Y.set(0);
    u_as_l.set(Arr::<i16>::new(SEGMENT_COUNT.get() << 3));
    u_ab_p.set(Arr::<i8>::new(SEGMENT_COUNT.get() << 2));
    u_ab_o.set(Arr::<i8>::new(SEGMENT_COUNT.get() * 3));
    u_ai_ay.set(Arr::<i32>::new(128));
    u_ai_az.set(Arr::<i32>::new(64));
    um_b_274(false);
    um_P_43();
    let mut var28: i32 = 0;
    let mut var29: i32 = 0;
    var0 = 0;
    match RACE_EVENT_TYPE.at(var0) {
        0 => {
            var28 = 0;
            var29 = 0x11002f;
            var29 = 0x19002f;
        }
        1 => {
            var28 = 4;
            var29 = 0x190826;
        }
        2 => {
            var28 = 1;
            var29 = 0x100226;
        }
        3 => {
            var28 = 5;
            var29 = 0x191086;
        }
        4 => {
            var28 = 9;
            var29 = 0x1a0020;
        }
        5 => {
            var28 = 10;
            var29 = 0x1d002f;
        }
        6 => {
            var28 = 0;
            var29 = 0x11002f;
            var29 = 0x19002f;
        }
        7 => {
            var28 = 3;
            var29 = 0x110446;
        }
        8 => {
            var28 = 2;
            var29 = 0x110146;
        }
        9 => {
            var28 = 6;
            var29 = 0x12046;
        }
        10 => {
            var28 = 7;
            var29 = 16384;
        }
        11 => {
            var28 = 8;
            var29 = 0x118006;
        }
        12 => {
            var28 = 11;
            var29 = 0x1002f;
        }
        _ => {}
    }
    var29 = var29;
    k_i_cl.set(var28);
    k_i_cm.set(var29);
    um_U_54(0);
    let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
    let text: JStr = game_engine::um_b_244(30);
    sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
    sort_race_positions();
    TOTAL_SEGMENTS.set(LAP_COUNT.get() * SEGMENT_COUNT.get());
    k_i_fN.set(0);
    if !k_aaas_b.get().is_null() {
        var0 = 0;
        let mut shorts: Arr<Arr<i16>> = k_aaas_b.at(RACE_TRACK_INDEX.at(var0) as i32);
        var0 = 0;
        if !shorts.at(RACE_VARIANT_INDEX.at(var0) as i32).is_null() {
            var0 = 0;
            shorts = k_aaas_b.at(RACE_TRACK_INDEX.at(var0) as i32);
            var0 = 0;
            'label116: {
                if shorts.at(RACE_VARIANT_INDEX.at(var0) as i32).len() > 0 {
                    if !k_ai_ba.get().is_null() {
                        let length: i32 = k_ai_ba.len();
                        var0 = 0;
                        let shorts2: Arr<Arr<i16>> = k_aaas_b.at(RACE_TRACK_INDEX.at(var0) as i32);
                        var0 = 0;
                        if length == shorts2.at(RACE_VARIANT_INDEX.at(var0) as i32).len() * 3 {
                            var28 = 0;
                            loop {
                                if var28 >= k_ai_ba.len() {
                                    break 'label116;
                                }
                                k_ai_ba.put(var28, 0);
                                var28 += 1;
                            }
                        }
                    }
                    k_ai_ba.set(Arr::<i32>::NULL);
                    var0 = 0;
                    shorts = k_aaas_b.at(RACE_TRACK_INDEX.at(var0) as i32);
                    var0 = 0;
                    k_ai_ba.set(Arr::<i32>::new(shorts.at(RACE_VARIANT_INDEX.at(var0) as i32).len() * 3));
                }
            }
        }
    }
    k_i_fO.set(-1);
    k_i_fQ.set(-1);
    k_i_fP.set(0);
    k_i_fR.set(0);
}

pub fn reset_segment_marks() {
    {
        let mut var0: i32 = 0;
        while var0 < SEGMENT_COUNT.get() {
            if !hd::EXTRAS.get() || RACE_TRACK_INDEX.at(0) as i32 != hd::TOKYO {
                k_ai_aP.put(var0, 0);
            }
            k_ab_m.put(var0, 0);
            k_ab_n.put(var0, 0);
            var0 += 1;
        }
    }
}

pub fn um_s_412() {
    u_j_b.set(u_j_a.assign(rt::host_now_0()));
    u_i_bu.set(0);
}

pub fn km_H_29() {
    if u_z_u.get() && ARE_CHEATS_ENABLED.get() {
        let default_font: Font = rt::font_get_default_font_0();
        game_engine::GRAPHICS.get().set_font(default_font.clone());
        let mut var1: i32 = 0;
        if ({
            var1 = (rt::host_now_0() - u_j_a.get()) as i32;
            var1
        }) <= 0
        {
            var1 = 1;
        }
        let var2: i32 = 0x186a0 / var1;
        u_i_bu.inc();
        let mut var3: i32 = 0;
        if ({
            var3 = (rt::host_now_0() - u_j_b.get()) as i32;
            var3
        }) <= 0
        {
            var3 = 1;
        }
        let var4: i32 = u_i_bu.get() * 0x186a0 / var3;
        if u_z_v.get() {
            game_engine::GRAPHICS.get().set_color(0);
            let screen_width2: i32 = device_config::SCREEN_WIDTH.get();
            let font: i32 = game_engine::GRAPHICS.get().get_font().get_height();
            let mut var7: i32 = screen_width2;
            game_engine::um_c_295(game_engine::GRAPHICS.get(), 0, 0, var7, font);
            var7 = 0xffffff;
            game_engine::GRAPHICS.get().set_color(var7);
            game_engine::um_a_151(
                JStr::concat(&[
                    &jstr("Fps:"),
                    &(var2 / 100),
                    &jstr("."),
                    &(var2 % 100),
                    &jstr(" - Avg fps:"),
                    &(var4 / 100),
                    &jstr("."),
                    &(var4 % 100),
                    &jstr("seg:"),
                    &PLAYER_RACER.get().segment_index.get(),
                ]),
                0,
                0,
                20,
            );
        }
        u_j_a.set(rt::host_now_0());
    }
}

pub fn um_u_418() {
    u_z_u.set(!u_z_u.get());
}

pub fn um_v_421() {
    let var0: i32 = u_i_bz.get();
    let var1: i32 = -1;
    u_i_by.set(var0 << 1);
    u_z_w.set(true);
    u_i_bx.set(var0);
}

pub fn um_i_356() -> bool {
    if u_z_w.get() {
        return u_i_by.get() > u_i_bx.get();
    } else {
        return if u_i_by.get() > 0 { u_i_by.get() / u_i_bx.get() % 2 == 0 } else { false };
    }
    unreachable!()
}

pub fn um_g_341(var0: i32) -> bool {
    if u_i_by.assign(u_i_by.get() - var0) < 0 {
        if !u_z_w.get() {
            u_i_by.set(0);
            return true;
        }
        u_i_by.set(u_i_by.get() + (u_i_bx.get() << 1));
    }
    return false;
}

pub fn set_screen_title(var0: i32) {
    u_str_b.set(game_engine::um_b_244(var0));
    let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(0);
    let text: JStr = u_str_b.get();
    sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
}

pub fn draw_title_bar() {
    if !u_str_c.get().same(&u_str_b.get()) {
        u_str_c.set(u_str_b.get());
    }
    game_engine::GRAPHICS.get().set_clip(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get());
    let var0: i32 = device_config::SCREEN_WIDTH.get() >> 1;
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(8);
    let graphics: Graphics = game_engine::GRAPHICS.get();
    sprite.um_a_163(graphics.clone(), 0, var0, 0, 0, 0, 0);
    u_aol_c.at(0).um_a_72(0);
    sprite = u_aol_c.at(0);
    let text: JStr = u_str_c.get();
    sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
    sprite = u_aol_c.at(0);
    let var4: i32 = var0 + -4;
    let text2: JStr = u_str_c.get();
    let graphics2: Graphics = game_engine::GRAPHICS.get();
    sprite.um_a_166(graphics2.clone(), text2.clone(), var4, 8 - hd::MARGIN_Y.get(), 17, true);
}

pub fn um_a_203(ints: Arr<i32>) {
    u_ai_y.set(ints.clone());
    u_ai_z.set(Arr::<i32>::new(ints.len()));
    {
        let mut var1: i32 = 0;
        while var1 < u_ai_y.len() {
            let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let text: JStr = game_engine::um_b_244(u_ai_y.at(var1));
            sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
            u_ai_z.put(var1, animated_sprite::TEXT_WIDTH.get());
            var1 += 1;
        }
    }
    u_i_bA.set(device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get());
}

pub fn um_x_427() {
    if k_i_s.get() < u_ai_y.len() && k_i_s.get() >= 0 {
        u_aol_c.at(2).um_a_72(1);
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
        let text: JStr = game_engine::um_b_244(u_ai_y.at(k_i_s.get()));
        sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
        sprite = u_aol_c.at(2);
        let graphics: Graphics = game_engine::GRAPHICS.get();
        let text2: JStr = game_engine::um_b_244(u_ai_y.at(k_i_s.get()));
        let var4: i32 = u_i_bB.get() + hd::MARGIN_Y.get();
        let var5: i32 = u_i_bA.get();
        let text3: JStr = text2.clone();
        let g: Graphics = graphics.clone();
        sprite.um_a_166(g.clone(), text3.clone(), var5, var4, 0, true);
    }
}

pub fn um_y_430() {
    if k_i_s.get() < u_ai_y.len() && k_i_s.get() >= 0 {
        if -u_i_bA.assign(u_i_bA.get() - 4) - hd::MARGIN_X.get() > u_ai_z.at(k_i_s.get()) {
            u_i_bA.set(device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get());
        }
    }
}

pub fn set_item_description_table(ints: Arr<Arr<i32>>) {
    u_aai_c.set(ints.clone());
    u_aai_d.set(Arr::<Arr<i32>>::new(ints.len()));
    for var1 in 0..ints.len() {
        u_aai_d.put(var1, Arr::<i32>::new(ints.at(var1).len()));
        {
            let mut var2: i32 = 0;
            while var2 < ints.at(var1).len() {
                let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                let text: JStr = game_engine::um_b_244(ints.at(var1).at(var2));
                sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
                u_aai_d.at(var1).put(var2, animated_sprite::TEXT_WIDTH.get());
                var2 += 1;
            }
        }
    }
    u_i_bA.set(device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get());
}

pub fn draw_table_item_description(var0: i32, var1: i32) {
    game_engine::GRAPHICS.get().set_color(0);
    game_engine::GRAPHICS.get().fill_rect(0, u_i_bB.get() + hd::MARGIN_Y.get() - 3, SCREEN_WIDTH.get(), 3);
    u_aol_c.at(2).um_a_72(1);
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
    let mut text: JStr = game_engine::um_b_244(u_aai_c.at(0).at(var1));
    sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
    sprite = u_aol_c.at(2);
    let graphics: Graphics = game_engine::GRAPHICS.get();
    let text2: JStr = game_engine::um_b_244(u_aai_c.at(0).at(var1));
    let var6: i32 = u_i_bB.get() + hd::MARGIN_Y.get();
    let var7: i32 = u_i_bA.get();
    text = text2.clone();
    let g: Graphics = graphics.clone();
    sprite.um_a_166(g.clone(), text.clone(), var7, var6, 0, true);
}

pub fn um_e_323(var0: i32, var1: i32) {
    if -u_i_bA.assign(u_i_bA.get() - 4) - hd::MARGIN_X.get() > u_aai_d.at(0).at(var1) {
        u_i_bA.set(device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get());
    }
}

pub fn um_z_433() {
    if k_i_o.get() & 8 != 0 {
        game_engine::um_j_363();
        game_engine::um_a_147(u_str_l.get(), 2);
        game_engine::close_pack_stream();
        if u_z_G.get() {
            um_b_262(u_aai_g.at(k_as_b.at(16) as i32).at(u_i_bJ.get()), true);
        } else if u_i_bU.get() > 0 {
            um_b_262(u_i_bU.get(), false);
        }
    }
    game_engine::um_a_144(jstr("/9"));
    MENU_SPRITES.put(8, Ref::<animated_sprite::AnimatedSprite>::NULL);
    um_a_120(8, true);
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
    ({
        sprite = MENU_SPRITES.at(8);
        sprite.clone()
    })
    .um_a_81(0, 0, -1);
    um_b_249(8, 1);
    MENU_SPRITES.put(5, Ref::<animated_sprite::AnimatedSprite>::NULL);
    um_a_120(5, true);
    if k_i_o.get() & 2 != 0 || k_i_o.get() & 8 != 0 {
        unload_menu_sprite(10);
        um_a_120(10, false);
        let ints: Arr<i32> = animated_sprite::um_a_127(4, MENU_SPRITES.at(10).um_a_68(0).cast::<Arr<i32>>());
        MENU_SPRITES.at(10).um_a_126(1, ints.clone());
        MENU_SPRITES.at(10).palette_count.inc();
    }
    game_engine::close_pack_stream();
    u_ai_r.set(animated_sprite::SHARED_DECODE_BUFFER.get());
    if u_aol_c.at(0).is_null() {
        game_engine::um_a_144(jstr("/4"));
        u_aol_c.get().put(0, load_sprite_impl(0, 15, 255, true, true));
        let shorts: Arr<i16> = game_engine::um_a_68(3).cast::<Arr<i16>>();
        u_aol_c.at(0).um_a_215(shorts.clone());
        game_engine::close_pack_stream();
    }
    game_engine::um_j_363();
    game_engine::um_a_147(u_str_l.get(), 1);
    u_str_d.set(game_engine::um_b_244(0));
    u_str_e.set(game_engine::um_b_244(1));
    game_engine::close_pack_stream();
}

pub fn um_b_263(var0: i32, ints: Arr<i32>) {
    let mut var2: i32 = if u_z_am.get() | game_engine::HAS_JUST_RESUMED.get() { 1 } else { 0 };
    um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
    if var2 != 0 {
        if !MENU_SPRITES.at(1).is_null() {
            MENU_SPRITES.at(1).um_c_277();
            unload_menu_sprite(1);
        }
        if !MENU_SPRITES.at(2).is_null() {
            MENU_SPRITES.at(2).um_c_277();
            unload_menu_sprite(2);
        }
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, 0, 0, 0, 0, 0);
        sprite = MENU_SPRITES.at(5);
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 1, 0, 0, 0, 0, 0);
        sprite = MENU_SPRITES.at(8);
        let mut var5: i32 = SCREEN_BOTTOM.get() - 48;
        let mut screen_center_x2: i32 = SCREEN_CENTER_X.get();
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, screen_center_x2, var5, 0, 0, 0);
        draw_title_bar();
        sprite = MENU_SPRITES.at(8);
        let mut graphics2: Graphics = game_engine::GRAPHICS.get();
        let mut var8: i32 = SCREEN_CENTER_X.get() + (MENU_SPRITES.at(8).um_f_330(6) >> 1) - 35;
        var5 = u_i_ct.get() >> 1;
        screen_center_x2 = var8;
        graphics = graphics2.clone();
        sprite.um_a_163(graphics.clone(), 6, screen_center_x2, var5, 0, 0, 0);
        if GAME_STATE.get() == 7 {
            return;
        }
        if ARE_CHEATS_ENABLED.get() {
            sprite = u_aol_c.at(2);
            let text: JStr = jstr("CHEAT ENABLED");
            graphics = game_engine::GRAPHICS.get();
            sprite.um_a_166(graphics.clone(), text.clone(), -hd::MARGIN_X.get(), -hd::MARGIN_Y.get(), 20, true);
        }
        var2 = var0;
        let mut var10: bool = false;
        if !({
            var10 = in_game_promotion::um_a_64();
            var10
        }) && GAME_STATE.get() == 6
        {
            var2 -= 1;
        }
        var2 = 70 + (uifc_z::u_i_d.get() - uifc_z::u_i_e.get() * var2) / 2;
        screen_center_x2 = MENU_SPRITES.at(63).um_g_339(0);
        var5 = MENU_SPRITES.at(63).um_f_330(0);
        if !u_z_B.get() {
            u_i_bE.set(1);
        }
        u_i_bD.dec();
        {
            let mut i: i32 = 0;
            while i < var0 - (if u_z_B.get() { 0 } else { u_i_bE.get() - 1 }) {
                'next2: {
                    u_aol_c.at(1).um_a_72(1);
                    if i == 1 && GAME_STATE.get() == 6 {
                        if !var10 {
                            break 'next2;
                        }
                        u_aol_c.at(1).um_a_72(3);
                    }
                    if i == k_i_s.get() {
                        u_aol_c.at(1).um_a_72(2 - (u_i_bF.get() & 1));
                    }
                    let mut var12: i32 = 10;
                    if !u_z_B.get() {
                        var12 = 10;
                        if var10 && i == 1 && GAME_STATE.get() == 6 && u_i_bE.get() == 1 && u_z_as.get() && um_i_356() {
                            game_engine::GRAPHICS.get().draw_image(u_aimage_b.at(5), 371, var2, 20);
                        }
                    } else if u_i_bF.get() != 0 {
                        u_i_bD.set(10);
                    } else {
                        if u_i_bD.get() > 10 {
                            u_i_bD.set(10);
                        }
                        if i == var0 - u_i_bE.get() {
                            var12 = i32::max(u_i_bD.get(), -360 - hd::MARGIN_X.get());
                        } else if i > var0 - u_i_bE.get() {
                            var12 = 10;
                        } else {
                            var12 = -360 - hd::MARGIN_X.get();
                        }
                        if u_i_bD.get() <= -360 - hd::MARGIN_X.get() && u_i_bE.get() > 1 {
                            u_i_bD.set(10);
                            u_i_bE.set(i32::max(1, u_i_bE.get() - 1));
                        }
                    }
                    sprite = MENU_SPRITES.at(63);
                    var8 = if i == k_i_s.get() { 0 } else { 1 };
                    let var13: i32 = var2 + -22;
                    let mut var14: i32 = var12;
                    let mut var15: i32 = var8;
                    let graphics3: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics3.clone(), var15, var14, var13, 0, 0, 0);
                    game_engine::GRAPHICS.get().set_clip(var12 + 10, 0, var5 - 20, device_config::SCREEN_HEIGHT.get());
                    u_z_E.set(false);
                    if i == k_i_s.get() && !u_z_B.get() {
                        u_z_E.set(true);
                    }
                    let text2: JStr = game_engine::um_b_244(ints.at(i));
                    let mut var18: i32 = var5 - 20;
                    let text3: JStr = text2.clone();
                    let mut var20: i32 = 0;
                    if text3.is_null() {
                        var20 = 0;
                    } else {
                        if u_z_E.get() && (u_str_f.get().is_null() || !text3.equals(u_str_f.get().into())) {
                            u_z_D.set(true);
                            u_str_f.set(text3.clone());
                        }
                        let sprite2: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(1);
                        let text4: JStr = text3.clone();
                        sprite2.um_a_158(text4.clone(), Arr::<u16>::NULL);
                        let width: i32 = animated_sprite::TEXT_WIDTH.get();
                        if width <= var18 {
                            var20 = 0;
                        } else {
                            var18 = width - var18 >> 1;
                            var18 += 10;
                            if !u_z_E.get() {
                                var20 = var18;
                            } else {
                                let mut var23: i32 = MENU_SPRITES.at(63).um_f_330(0);
                                if GAME_STATE.get() == 33 {
                                    var23 = MENU_SPRITES.at(63).um_f_330(2);
                                }
                                if var23 > 20 {
                                    var23 -= 20;
                                }
                                if u_z_D.get() {
                                    u_i_bG.set(width);
                                    u_z_D.set(false);
                                }
                                if u_i_bG.get() < 0 || u_i_bG.get() > width + var23 {
                                    u_i_bG.set(width + var23);
                                }
                                let mut var24: i32 = 0;
                                var20 = {
                                    var24 = var18 + (u_i_bG.post_dec() - width);
                                    var24
                                };
                            }
                        }
                    }
                    var12 += var20;
                    sprite = u_aol_c.at(1);
                    graphics2 = game_engine::GRAPHICS.get();
                    let text5: JStr = game_engine::um_b_244(ints.at(i));
                    let var26: i32 = var12 + (var5 >> 1);
                    var14 = var2 + -22 + (screen_center_x2 >> 1);
                    var15 = var26;
                    let text6: JStr = text5.clone();
                    let g: Graphics = graphics2.clone();
                    sprite.um_a_166(g.clone(), text6.clone(), var15, var14, 3, true);
                    var2 += screen_center_x2;
                    game_engine::GRAPHICS.get().set_clip(
                        0,
                        0,
                        device_config::SCREEN_WIDTH.get(),
                        device_config::SCREEN_HEIGHT.get(),
                    );
                }
                i += 1;
            }
        }
    }
}

pub fn update_track_info_lines() {
    if u_astr_b.get().is_null() {
        u_astr_b.set(Arr::<JStr>::new(2));
    }
    match SELECTED_EVENT_CATEGORY.get() {
        1 => {
            format_time(k_ai_d.at(k_as_a.at(0) as i32 * 3), true, true, false);
            u_astr_b.get().put(0, game_engine::um_b_244(174));
            u_astr_b.get().put(1, NUMBER_BUFFER.get().to_string());
            return;
        }
        4 => {
            format_time(k_ai_e.at(k_as_a.at(0) as i32), true, true, false);
            u_astr_b.get().put(0, game_engine::um_b_244(174));
            u_astr_b.get().put(1, NUMBER_BUFFER.get().to_string());
            return;
        }
        5 => {
            let var1: u16 = game_engine::um_b_244(176).to_char_array().at(0);
            format_thousands(k_ai_f.at(k_as_a.at(0) as i32), var1, false);
            u_astr_b.get().put(0, game_engine::um_b_244(175));
            u_astr_b.get().put(1, NUMBER_BUFFER.get().to_string());
        }
        _ => {
            let var0: i32 = 0;
            u_astr_b.get().put(0, game_engine::um_b_244(151 + RACE_EVENT_TYPE.at(var0) as i32));
            u_astr_b.put(1, jstr(""));
            return;
        }
    }
}

pub fn km_N_52(mut var0: i32) {
    if var0 == 0 {
        u_i_bH.set(0);
        u_i_bI.set(0);
        if SELECTED_EVENT_CATEGORY.get() == 0 {
            um_l_382(2);
            um_m_388(0);
            k_as_a.put(0, k_as_b.at(12));
            k_as_a.put(1, 2);
        } else {
            um_l_382(1);
            um_m_388(0);
            k_as_a.put(0, k_as_b.at(12));
            k_as_b.put(18, 1);
        }
        set_screen_title(31);
        um_c_285(1, 2);
        u_z_am.set(true);
        um_Y_60();
        if k_as_a.at(0) as i32 >= EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).len() {
            k_as_a.put(0, 0);
        }
        RACE_TRACK_SLOT.put(0, EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0));
        RACE_TRACK_INDEX.put(0, EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0));
        RACE_VARIANT_INDEX.put(0, EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(1));
        RACE_THUMBNAIL_FRAME.put(0, 0);
        RACE_SECONDARY_IMAGE_FRAME.put(0, 0);
        update_track_info_lines();
        set_item_description_table(u_aai_e.get());
    }
    if var0 == 3 {
        k_as_b.put(12, k_as_a.at(0));
        if SELECTED_EVENT_CATEGORY.get() == 0 {
            k_as_b.put(13, k_as_a.at(1));
        }
    }
    if var0 == 1 {
        if u_i_bH.get() != 0 {
            return;
        }
        let mut var1: i32 = 1;
        match k_i_s.get() {
            0 => {
                var1 = EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).len();
            }
            1 => {
                var1 = 5;
            }
            _ => {}
        }
        let mut var2: bool = false;
        if !({
            var2 = um_j_367(k_as_a.at(0) as i32);
            var2
        }) {
            um_e_323(0, k_as_a.at(0) as i32);
        }
        let var3: i32 = if var2 { 7 } else { 5 };
        let var4: i32 = if var2 { 7 } else { 5 };
        um_c_285(if var2 { 1 } else { -1 }, 2);
        if (handle_menu_input_with_flag(var1, var3, var4, false) || um_m_389(var1)) && var2 {
            let mut var5: i32 = 0;
            RACE_MODE_NAMES.get().put(0, game_engine::um_b_244(151 + RACE_EVENT_TYPE.at(var5) as i32));
            var5 = 0;
            RACE_MODE_HINTS.get().put(0, game_engine::um_b_244(177 + RACE_EVENT_TYPE.at(var5) as i32));
            IS_TUTORIAL_RACE.set(true);
            if SELECTED_EVENT_CATEGORY.get() == 0 {
                um_a_78(2, 40);
            } else {
                um_a_78(2, 41);
            }
            um_g_340(4);
        } else {
            if RACE_TRACK_SLOT.at(0) as i32
                > EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0) as i32
            {
                u_i_bI.set(-1);
                if RACE_TRACK_SLOT.at(0) as i32 == EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).len() - 1
                    && EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0) as i32 == 0
                {
                    u_i_bI.set(1);
                }
            } else if (RACE_TRACK_SLOT.at(0) as i32)
                < EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0) as i32
            {
                u_i_bI.set(1);
                if RACE_TRACK_SLOT.at(0) as i32 == 0
                    && EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0) as i32
                        == EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).len() - 1
                {
                    u_i_bI.set(-1);
                }
            }
            RACE_TRACK_SLOT.put(0, EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0));
            RACE_TRACK_INDEX.put(0, EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0));
            RACE_VARIANT_INDEX.put(0, EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(1));
            RACE_THUMBNAIL_FRAME
                .get()
                .put(0, um_F_17(EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0) as i32) as i8);
            RACE_SECONDARY_IMAGE_FRAME
                .get()
                .put(0, um_G_20(EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).at(k_as_a.at(0) as i32).at(0) as i32) as i8);
            RACE_EVENT_TYPE.put(0, SELECTED_EVENT_CATEGORY.get() as i8);
            let mut var6: i32 = 0;
            let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var6) as i32);
            var6 = 0;
            var1 = ints.at(RACE_VARIANT_INDEX.at(var6) as i32).at(4);
            var6 = 0;
            RACE_TRACK_NAMES
                .get()
                .put(0, game_engine::um_b_244(TRACK_NAME_TEXT_IDS.at(RACE_TRACK_INDEX.at(var6) as i32).at(var1)));
            update_track_info_lines();
            um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
        }
    }
    if var0 == 2 {
        if u_i_bI.get() != 0 {
            if u_i_bI.get() == -1 {
                if u_i_bH.assign(u_i_bH.get() + 32) >= SCREEN_CENTER_X.get() {
                    u_i_bH.set(0);
                    u_i_bI.set(0);
                }
            } else if u_i_bI.get() == 1 && u_i_bH.assign(u_i_bH.get() - 32) <= -SCREEN_CENTER_X.get() {
                u_i_bH.set(0);
                u_i_bI.set(0);
            }
        }
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, 0, 0, 0, 0, 0);
        sprite = MENU_SPRITES.at(5);
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 1, 0, 0, 0, 0, 0);
        draw_title_bar();
        sprite = MENU_SPRITES.at(8);
        let mut var10: i32 = SCREEN_BOTTOM.get() - 48;
        let mut screen_center_x2: i32 = SCREEN_CENTER_X.get();
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, screen_center_x2, var10, 0, 0, 0);
        let mut var12: i32 = 0;
        um_g_344(RACE_TRACK_INDEX.at(var12) as i32, kifc_m::k_i_b.get() + 1, kifc_m::k_i_c.get() + 8, 0x996c33);
        var12 = 0;
        um_g_344(RACE_TRACK_INDEX.at(var12) as i32, kifc_m::k_i_b.get(), kifc_m::k_i_c.get() + 2, 0);
        var12 = 0;
        um_g_344(
            RACE_TRACK_INDEX.at(var12) as i32,
            kifc_m::k_i_b.get(),
            kifc_m::k_i_c.get(),
            if um_j_367(k_as_a.at(0) as i32) { 0xff0000 } else { 0x959595 },
        );
        screen_center_x2 = MENU_SPRITES.at(7).um_a_67(1);
        var10 = u_i_D.get() / 2 % screen_center_x2;
        let var13: i32 = kifc_m::k_i_e.get();
        let mut var14: i32 = kifc_m::k_i_d.get();
        var0 = kifc_m::k_i_f.get();
        sprite = MENU_SPRITES.at(7);
        let mut graphics2: Graphics = game_engine::GRAPHICS.get();
        let mut var16: i32 = if um_k_372() && u_i_eq.get() == 1 { var10 } else { 0 };
        let mut var17: i32 = var0;
        let mut var18: i32 = var16;
        let g: Graphics = graphics2.clone();
        sprite.um_a_164(g.clone(), 1, var18, var13, var0, 0, 0, 0);
        sprite = MENU_SPRITES.at(7);
        graphics2 = game_engine::GRAPHICS.get();
        screen_center_x2 = if um_k_372() && u_i_eq.get() == 0 { var10 } else { 0 };
        graphics = graphics2.clone();
        sprite.um_a_164(graphics.clone(), 0, screen_center_x2, var14, var17, 0, 0, 0);
        if k_i_t.get() > 1 {
            let var20: i32 = kifc_m::k_i_e.get();
            var14 = kifc_m::k_i_d.get();
            var0 = kifc_m::k_i_f.get() + 245;
            sprite = MENU_SPRITES.at(7);
            graphics2 = game_engine::GRAPHICS.get();
            var16 = if um_k_372() && u_i_eq.get() == 3 { var10 } else { 0 };
            var17 = var0;
            var18 = var20;
            let var21: i32 = var16;
            let g2: Graphics = graphics2.clone();
            sprite.um_a_164(g2.clone(), 1, var21, var18, var17, 0, 0, 0);
            sprite = MENU_SPRITES.at(7);
            graphics2 = game_engine::GRAPHICS.get();
            var16 = if um_k_372() && u_i_eq.get() == 2 { var10 } else { 0 };
            let var23: i32 = var0;
            var10 = var14;
            screen_center_x2 = var16;
            graphics = graphics2.clone();
            sprite.um_a_164(graphics.clone(), 0, screen_center_x2, var10, var23, 0, 0, 0);
        }
        if !um_j_367(k_as_a.at(0) as i32) {
            draw_table_item_description(0, k_as_a.at(0) as i32);
        }
        var0 = EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).len();
        var12 = 0;
        let mut var24: i32 = 0;
        screen_center_x2 = (({
            var24 = RACE_TRACK_INDEX.at(var12) as i32;
            var24
        }) - 1
            + var0)
            % var0;
        var10 = (var24 + 1 + var0) % var0;
        var14 = (screen_center_x2 - 1 + var0) % var0;
        var0 = (var10 + 1 + var0) % var0;
        let var25: i32 = u_aol_c.at(0).um_d_297();
        game_engine::set_translucent_fill_color(-1157627904);
        u_aol_c.at(1).um_a_72(3);
        u_aol_c.at(2).um_a_72(1);
        if SELECTED_EVENT_CATEGORY.get() != 0 {
            if SELECTED_EVENT_CATEGORY.get() != 1 && SELECTED_EVENT_CATEGORY.get() != 4 && SELECTED_EVENT_CATEGORY.get() != 5 {
                sprite = u_aol_c.at(2);
                let text: JStr = u_astr_b.at(0);
                let var27: i32 = SCREEN_CENTER_X.get() + -4;
                let var28: i32 = kifc_m::k_i_f.get() + 75;
                let var29: i32 = var27;
                let text2: JStr = text.clone();
                let graphics3: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_166(graphics3.clone(), text2.clone(), var29, var28, 17, true);
            } else {
                sprite = u_aol_c.at(2);
                let text3: JStr = JStr::concat(&[&u_astr_b.at(0), &jstr(" "), &u_astr_b.at(1)]);
                let var33: i32 = SCREEN_CENTER_X.get() + -4;
                let var34: i32 = kifc_m::k_i_f.get() + 75;
                let var35: i32 = var33;
                let text4: JStr = text3.clone();
                let graphics4: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_166(graphics4.clone(), text4.clone(), var35, var34, 17, true);
            }
        } else {
            u_aol_c.at(1).um_a_72(3);
            sprite = u_aol_c.at(1);
            graphics2 = game_engine::GRAPHICS.get();
            let text5: JStr = JStr::concat(&[&game_engine::um_b_244(50), &(k_as_a.at(1) as i32 + 1)]);
            let var39: i32 = SCREEN_CENTER_X.get() + -4;
            let var40: i32 = kifc_m::k_i_f.get() + 245 - (var25 >> 1);
            let var41: i32 = var39;
            let text6: JStr = text5.clone();
            let g3: Graphics = graphics2.clone();
            sprite.um_a_166(g3.clone(), text6.clone(), var41, var40, 17, true);
        }
        game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), 0, 48, device_config::SCREEN_WIDTH.get(), 32);
        sprite = u_aol_c.at(1);
        var12 = 0;
        let text7: JStr = RACE_TRACK_NAMES.at(var12);
        let var45: i32 = SCREEN_CENTER_X.get() + -4;
        let text8: JStr = text7.clone();
        let graphics5: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_166(graphics5.clone(), text8.clone(), var45, 49, 17, true);
        let var48: bool = um_j_367(var14);
        let var49: bool = um_j_367(screen_center_x2);
        let var50: bool = um_j_367(var24);
        let var51: bool = um_j_367(var10);
        let mut var52: i32 = if um_j_367(var0) { 1 } else { 0 };
        if u_i_bH.get() == 0 {
            if !var49 {
                sprite = MENU_SPRITES.at(10);
                var52 = kifc_m::k_i_p.get() + 144;
                let var53: i32 = screen_center_x2;
                let graphics6: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics6.clone(), var53, var52, 265, 0, 0, 0);
            }
            if !var50 {
                sprite = MENU_SPRITES.at(10);
                var52 = kifc_m::k_i_q.get() + 144;
                let var55: i32 = var24;
                let graphics7: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics7.clone(), var55, var52, 265, 0, 0, 0);
            }
            if !var51 {
                sprite = MENU_SPRITES.at(10);
                var52 = kifc_m::k_i_r.get() + 144;
                let var57: i32 = var10;
                let graphics8: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics8.clone(), var57, var52, 265, 0, 0, 0);
            }
            game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), 0, 263, device_config::SCREEN_WIDTH.get(), 72);
            if var49 {
                sprite = MENU_SPRITES.at(10);
                let var59: i32 = kifc_m::k_i_p.get() + 144;
                var14 = screen_center_x2;
                let graphics9: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics9.clone(), var14, var59, 265, 0, 0, 0);
            }
            if var50 {
                sprite = MENU_SPRITES.at(10);
                let var61: i32 = kifc_m::k_i_q.get() + 144;
                let var62: i32 = var24;
                graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics.clone(), var62, var61, 265, 0, 0, 0);
            }
            if var51 {
                sprite = MENU_SPRITES.at(10);
                let var63: i32 = kifc_m::k_i_r.get() + 144;
                let var64: i32 = var10;
                let graphics10: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics10.clone(), var64, var63, 265, 0, 0, 0);
            }
        } else {
            if u_i_bI.get() == -1 {
                if !var49 {
                    sprite = MENU_SPRITES.at(10);
                    let var66: i32 = -472 + u_i_bH.get();
                    let var67: i32 = screen_center_x2;
                    let graphics11: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics11.clone(), var67, var66, 265, 0, 0, 0);
                }
                if !var50 {
                    sprite = MENU_SPRITES.at(10);
                    let var69: i32 = kifc_m::k_i_p.get() + 144 + u_i_bH.get();
                    let var70: i32 = var24;
                    let graphics12: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics12.clone(), var70, var69, 265, 0, 0, 0);
                }
                if !var51 {
                    sprite = MENU_SPRITES.at(10);
                    let var72: i32 = kifc_m::k_i_q.get() + 144 + u_i_bH.get();
                    let var73: i32 = var10;
                    let graphics13: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics13.clone(), var73, var72, 265, 0, 0, 0);
                }
                if var52 == 0 {
                    sprite = MENU_SPRITES.at(10);
                    let var75: i32 = kifc_m::k_i_r.get() + 144 + u_i_bH.get();
                    let var76: i32 = var0;
                    let graphics14: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics14.clone(), var76, var75, 265, 0, 0, 0);
                }
            } else if u_i_bI.get() == 1 {
                if !var48 {
                    sprite = MENU_SPRITES.at(10);
                    let var78: i32 = kifc_m::k_i_p.get() + 144 + u_i_bH.get();
                    let var79: i32 = var14;
                    let graphics15: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics15.clone(), var79, var78, 265, 0, 0, 0);
                }
                if !var49 {
                    sprite = MENU_SPRITES.at(10);
                    let var81: i32 = kifc_m::k_i_q.get() + 144 + u_i_bH.get();
                    let var82: i32 = screen_center_x2;
                    let graphics16: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics16.clone(), var82, var81, 265, 0, 0, 0);
                }
                if !var50 {
                    sprite = MENU_SPRITES.at(10);
                    let var84: i32 = kifc_m::k_i_r.get() + 144 + u_i_bH.get();
                    let var85: i32 = var24;
                    let graphics17: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics17.clone(), var85, var84, 265, 0, 0, 0);
                }
                if !var51 {
                    sprite = MENU_SPRITES.at(10);
                    let var87: i32 = kifc_m::k_i_s.get() + 144 + u_i_bH.get();
                    let var88: i32 = var10;
                    let graphics18: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics18.clone(), var88, var87, 265, 0, 0, 0);
                }
            }
            game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), 0, 263, device_config::SCREEN_WIDTH.get(), 72);
            if u_i_bI.get() == -1 {
                if var49 {
                    sprite = MENU_SPRITES.at(10);
                    let var90: i32 = -472 + u_i_bH.get();
                    let var91: i32 = screen_center_x2;
                    let graphics19: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics19.clone(), var91, var90, 265, 0, 0, 0);
                }
                if var50 {
                    sprite = MENU_SPRITES.at(10);
                    let var93: i32 = kifc_m::k_i_p.get() + 144 + u_i_bH.get();
                    let var94: i32 = var24;
                    let graphics20: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics20.clone(), var94, var93, 265, 0, 0, 0);
                }
                if var51 {
                    sprite = MENU_SPRITES.at(10);
                    let var96: i32 = kifc_m::k_i_q.get() + 144 + u_i_bH.get();
                    let var97: i32 = var10;
                    let graphics21: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics21.clone(), var97, var96, 265, 0, 0, 0);
                }
                if var52 != 0 {
                    sprite = MENU_SPRITES.at(10);
                    let var99: i32 = kifc_m::k_i_r.get() + 144 + u_i_bH.get();
                    let var100: i32 = var0;
                    let graphics22: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics22.clone(), var100, var99, 265, 0, 0, 0);
                }
            } else if u_i_bI.get() == 1 {
                if var48 {
                    sprite = MENU_SPRITES.at(10);
                    let var102: i32 = kifc_m::k_i_p.get() + 144 + u_i_bH.get();
                    let var103: i32 = var14;
                    let graphics23: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics23.clone(), var103, var102, 265, 0, 0, 0);
                }
                if var49 {
                    sprite = MENU_SPRITES.at(10);
                    let var105: i32 = kifc_m::k_i_q.get() + 144 + u_i_bH.get();
                    let var106: i32 = screen_center_x2;
                    let graphics24: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics24.clone(), var106, var105, 265, 0, 0, 0);
                }
                if var50 {
                    sprite = MENU_SPRITES.at(10);
                    let var108: i32 = kifc_m::k_i_r.get() + 144 + u_i_bH.get();
                    let var109: i32 = var24;
                    let graphics25: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics25.clone(), var109, var108, 265, 0, 0, 0);
                }
                if var51 {
                    sprite = MENU_SPRITES.at(10);
                    let var111: i32 = kifc_m::k_i_s.get() + 144 + u_i_bH.get();
                    let var112: i32 = var10;
                    let graphics26: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics26.clone(), var112, var111, 265, 0, 0, 0);
                }
            }
        }
        if um_i_356() && um_j_367(k_as_a.at(0) as i32) {
            sprite = u_aol_c.at(2);
            graphics2 = game_engine::GRAPHICS.get();
            let text9: JStr = game_engine::um_b_244(22);
            let var115: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var116: i32 = device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - 35;
            let var117: i32 = var115;
            let text10: JStr = text9.clone();
            let g4: Graphics = graphics2.clone();
            sprite.um_a_166(g4.clone(), text10.clone(), var117, var116, 3, true);
        }
    }
}

pub fn um_B_4() {
    let mut var0: i32 = um_h_345();
    game_engine::set_translucent_fill_color(-872415232);
    let mut var1: i32 = if um_i_359(k_i_s.get()) { 1 } else { 0 };
    for var2 in 0..var0 {
        let var3: i32 = 45 + var2 % 3 * 131;
        let var4: i32 = kifc_m::u_i_g.get() + var2 / 3 * 105;
        if var2 == k_i_s.get() {
            game_engine::GRAPHICS.get().set_color(0);
            game_engine::GRAPHICS.get().fill_rect(var3 - 2, var4 - 2, 65, 65);
            game_engine::GRAPHICS.get().set_color(0xff0000);
            game_engine::GRAPHICS.get().fill_rect(var3 + 7, var4 + 7, 65, 65);
        }
        if var2 != u_i_bO.get() || var1 == 0 {
            let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(61);
            let var6: i32 = var4;
            let var7: i32 = var3;
            let var8: i32 = var2;
            let graphics: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics.clone(), var8, var7, var6, 0, 0, 0);
        }
        if !um_i_359(var2) {
            game_engine::set_translucent_fill_color(-1879048192);
            game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), var3 + 2, var4 + 2, 65, 65);
        }
    }
    let mut var10: i32 = 45 + u_i_bO.get() % 3 * 131;
    let mut var11: i32 = kifc_m::u_i_g.get() + u_i_bO.get() / 3 * 105;
    if var1 != 0 {
        match u_b_b.get() {
            1 | 2 => {
                let sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(61);
                let var13: i32 = var11;
                let var14: i32 = var10;
                var11 = u_i_bO.get();
                let graphics2: Graphics = game_engine::GRAPHICS.get();
                sprite2.um_a_163(graphics2.clone(), var11, var14, var13, 0, 0, 0);
            }
            3 | 4 => {
                let sprite3: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(61);
                let var17: i32 = u_i_bO.get() + var0;
                let var18: i32 = var10 - 10;
                let var19: i32 = var11 - 8;
                let var20: i32 = var18;
                var11 = var17;
                let graphics3: Graphics = game_engine::GRAPHICS.get();
                sprite3.um_a_163(graphics3.clone(), var11, var20, var19, 0, 0, 0);
            }
            5 | 6 => {
                let sprite4: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(61);
                let var23: i32 = u_i_bO.get() + var0;
                let var24: i32 = var10 - 6;
                let var25: i32 = var11 - 8;
                let var26: i32 = var24;
                var11 = var23;
                let graphics4: Graphics = game_engine::GRAPHICS.get();
                sprite4.um_a_163(graphics4.clone(), var11, var26, var25, 0, 0, 0);
            }
            _ => {
                let sprite5: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(61);
                let var29: i32 = u_i_bO.get() + var0;
                let var30: i32 = var10 - 8;
                let var31: i32 = var11 - 8;
                let var32: i32 = var30;
                var11 = var29;
                let graphics5: Graphics = game_engine::GRAPHICS.get();
                sprite5.um_a_163(graphics5.clone(), var11, var32, var31, 0, 0, 0);
            }
        }
    }
    let text: JStr = game_engine::um_b_244(get_driver_name_text_id(u_i_bN.get()));
    u_str_g.set(game_engine::um_b_244(get_driver_name_text_id(u_i_bO.get())));
    let mut sprite6: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(0);
    let text2: JStr = text.clone();
    sprite6.um_a_158(text2.clone(), Arr::<u16>::NULL);
    MENU_SPRITES.at(8).um_g_339(1);
    MENU_SPRITES.at(8).um_f_330(1);
    sprite6 = MENU_SPRITES.at(8);
    let mut var37: i32 = kifc_m::u_i_h.get();
    let mut screen_width2: i32 = device_config::SCREEN_WIDTH.get();
    let graphics6: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics6.clone(), 1, screen_width2, var37, 1, 0, 0);
    u_aol_c.at(1).um_a_72(1);
    sprite6 = u_aol_c.at(1);
    let mut graphics7: Graphics = game_engine::GRAPHICS.get();
    let var41: i32 = device_config::SCREEN_WIDTH.get() - (MENU_SPRITES.at(8).um_f_330(1) >> 1);
    var37 = kifc_m::u_i_h.get() + 2;
    screen_width2 = var41;
    let text3: JStr = text.clone();
    let g: Graphics = graphics7.clone();
    sprite6.um_a_166(g.clone(), text3.clone(), screen_width2, var37, 17, true);
    if u_i_bH.get() == 0 {
        u_b_b.set(0);
        screen_width2 = get_driver_portrait_sprite_id(u_i_bO.get());
        MENU_SPRITES.at(screen_width2).um_a_72(if var1 != 0 { 0 } else { 1 });
        sprite6 = MENU_SPRITES.at(screen_width2);
        let graphics8: Graphics = game_engine::GRAPHICS.get();
        sprite6.um_a_163(graphics8.clone(), 0, 500, 300, 0, 0, 0);
    } else {
        u_b_b.inc();
        screen_width2 = u_i_bI.get() * device_config::SCREEN_WIDTH.get() * (300 - u_i_bH.get()) / 300;
        var0 = u_i_bI.get() * (device_config::SCREEN_WIDTH.get() >> 4) * u_i_bH.get() / 300;
        MENU_SPRITES.at(get_driver_portrait_sprite_id(u_i_bN.get())).um_a_72(if um_i_359(u_i_bN.get()) { 0 } else { 1 });
        sprite6 = MENU_SPRITES.at(get_driver_portrait_sprite_id(u_i_bN.get()));
        screen_width2 = 500 - screen_width2;
        let graphics9: Graphics = game_engine::GRAPHICS.get();
        sprite6.um_a_163(graphics9.clone(), 0, screen_width2, 300, 0, 0, 0);
        MENU_SPRITES.at(get_driver_portrait_sprite_id(u_i_bO.get())).um_a_72(if var1 != 0 { 0 } else { 1 });
        sprite6 = MENU_SPRITES.at(get_driver_portrait_sprite_id(u_i_bO.get()));
        var10 = var0 + 500;
        let graphics10: Graphics = game_engine::GRAPHICS.get();
        sprite6.um_a_163(graphics10.clone(), 0, var10, 300, 0, 0, 0);
    }
    let mut var47: i32 = 370;
    var47 = 150;
    u_aol_c.at(2).um_a_72(1);
    sprite6 = u_aol_c.at(2);
    graphics7 = game_engine::GRAPHICS.get();
    let text4: JStr = game_engine::um_b_244(189);
    let g2: Graphics = graphics7.clone();
    sprite6.um_a_166(g2.clone(), text4.clone(), 150, 370, 40, true);
    sprite6 = u_aol_c.at(2);
    graphics7 = game_engine::GRAPHICS.get();
    let text5: JStr = game_engine::um_b_244(187);
    let g3: Graphics = graphics7.clone();
    sprite6.um_a_166(g3.clone(), text5.clone(), 150, 390, 40, true);
    sprite6 = u_aol_c.at(2);
    graphics7 = game_engine::GRAPHICS.get();
    let text6: JStr = game_engine::um_b_244(188);
    let g4: Graphics = graphics7.clone();
    sprite6.um_a_166(g4.clone(), text6.clone(), 150, 410, 40, true);
    var47 = u_i_bO.get() * 3;
    var1 = u_ai_ax.at(var47) * 46 / 9 * (300 - u_i_bH.get()) / 300;
    var10 = u_ai_ax.at(var47 + 1) * 46 / 9 * (300 - u_i_bH.get()) / 300;
    var11 = u_ai_ax.at(var47 + 2) * 46 / 9 * (300 - u_i_bH.get()) / 300;
    sprite6 = MENU_SPRITES.at(8);
    let graphics11: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics11.clone(), 2, 155, 358, 0, 0, 0);
    sprite6 = MENU_SPRITES.at(8);
    let graphics12: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics12.clone(), 2, 155, 378, 0, 0, 0);
    sprite6 = MENU_SPRITES.at(8);
    let graphics13: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics13.clone(), 2, 155, 398, 0, 0, 0);
    game_engine::GRAPHICS.get().set_clip(155, 358, var1, 12);
    sprite6 = MENU_SPRITES.at(8);
    let var57: i32 = 3 + (if u_ai_ax.at(var47) >= 5 { 1 } else { 0 });
    let graphics14: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics14.clone(), var57, 155, 358, 0, 0, 0);
    game_engine::GRAPHICS.get().set_clip(155, 378, var10, 12);
    sprite6 = MENU_SPRITES.at(8);
    let var59: i32 = 3 + (if u_ai_ax.at(var47 + 1) >= 5 { 1 } else { 0 });
    let graphics15: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics15.clone(), var59, 155, 378, 0, 0, 0);
    game_engine::GRAPHICS.get().set_clip(155, 398, var11, 12);
    sprite6 = MENU_SPRITES.at(8);
    let var61: i32 = 3 + (if u_ai_ax.at(var47 + 2) >= 5 { 1 } else { 0 });
    let graphics16: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics16.clone(), var61, 155, 398, 0, 0, 0);
    game_engine::GRAPHICS.get().set_clip(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get());
    sprite6 = MENU_SPRITES.at(8);
    let var63: i32 = var1 + 155;
    let graphics17: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics17.clone(), 5, var63, 358, 0, 0, 0);
    sprite6 = MENU_SPRITES.at(8);
    let var65: i32 = var10 + 155;
    let graphics18: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics18.clone(), 5, var65, 378, 0, 0, 0);
    sprite6 = MENU_SPRITES.at(8);
    let var67: i32 = var11 + 155;
    let graphics19: Graphics = game_engine::GRAPHICS.get();
    sprite6.um_a_163(graphics19.clone(), 5, var67, 398, 0, 0, 0);
}

pub fn um_s_414(var0: i32) {
    if var0 == 0 {
        um_l_382(3);
        um_m_388(k_as_b.at(18) as i32);
        set_screen_title(46);
        um_c_285(1, 2);
        um_a_203(u_ai_N.get());
        u_z_am.set(true);
        k_i_s.set(-1);
    }
    if var0 == 3 {
        k_as_b.put(18, k_i_s.get() as i16);
    }
    if var0 == 1 {
        let mut var1: i32 = 0;
        let var2: i32 = if ({
            var1 = if um_k_375(k_i_s.get()) { 1 } else { 0 };
            var1
        }) != 0
        {
            7
        } else {
            5
        };
        let var3: i32 = if var1 != 0 { 7 } else { 5 };
        um_c_285(if var1 != 0 { 1 } else { -1 }, 2);
        var1 = 3;
        var1 = 3;
        let mut obj: Object = Object::NULL;
        obj = Arr::fill(var1, || Arr::<i32>::new(4)).into();
        var1 -= 1;
        while var1 >= 0 {
            let var5: i32 = 77 + var1 * 4 + var1 * 240;
            let var6: i32 = 70 + var1 * 20;
            let var7: i32 = MENU_SPRITES.at(11).um_f_330(var1);
            let var8: i32 = MENU_SPRITES.at(11).um_g_339(var1);
            obj.clone().cast::<Arr<Object>>().at(var1).cast::<Arr<i32>>().put(0, var5);
            obj.clone().cast::<Arr<Object>>().at(var1).cast::<Arr<i32>>().put(1, var6);
            obj.clone().cast::<Arr<Object>>().at(var1).cast::<Arr<i32>>().put(2, var7);
            obj.clone().cast::<Arr<Object>>().at(var1).cast::<Arr<i32>>().put(3, var8);
            var1 -= 1;
        }
        let mut var9: bool = false;
        'label92: {
            let ints: Arr<Arr<i32>> = obj.clone().cast::<Arr<Arr<i32>>>();
            if !obj.is_null() {
                for var11 in 0..3 {
                    if um_b_275(ints.at(var11)) {
                        u_z_z.set(true);
                        k_i_s.set(var11);
                        u_z_am.set(true);
                    }
                    if um_a_204(ints.at(var11)) {
                        u_z_z.set(true);
                        k_i_s.set(var11);
                        u_z_am.set(true);
                        var9 = true;
                        break 'label92;
                    }
                }
            }
            var9 = false;
        }
        let mut var12: bool = var9;
        if !um_k_375(k_i_s.get()) {
            var12 = false;
        }
        if (handle_menu_input_with_flag(1, var2, var3, true) || var12) && u_ai_M.at(k_i_s.get()) != -1 {
            um_g_340(u_ai_M.at(k_i_s.get()));
        }
        if game_engine::is_key_just_pressed(19) {
            um_l_379();
            um_l_379();
            um_g_340(17);
        }
        um_y_430();
    }
    if var0 == 2 {
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, 0, 0, 0, 0, 0);
        sprite = MENU_SPRITES.at(5);
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 1, 0, 0, 0, 0, 0);
        sprite = MENU_SPRITES.at(8);
        let mut var15: i32 = SCREEN_BOTTOM.get() - 48;
        let mut screen_center_x2: i32 = SCREEN_CENTER_X.get();
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, screen_center_x2, var15, 0, 0, 0);
        draw_title_bar();
        sprite = MENU_SPRITES.at(8);
        var15 = u_i_ct.get();
        screen_center_x2 = SCREEN_CENTER_X.get();
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 6, screen_center_x2, var15, 0, 0, 0);
        {
            let mut var17: i32 = 2;
            while var17 >= 0 {
                if um_k_375(var17) {
                    MENU_SPRITES.at(11).um_a_72(0);
                } else {
                    MENU_SPRITES.at(11).um_a_72(1);
                }
                let var18: i32 = 77 + var17 * 4 + var17 * 240;
                screen_center_x2 = 70 + var17 * 20;
                sprite = MENU_SPRITES.at(11);
                let var19: i32 = screen_center_x2;
                let var20: i32 = var18;
                let mut var21: i32 = var17;
                let graphics2: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics2.clone(), var21, var20, var19, 0, 0, 0);
                if var17 == k_i_s.get() {
                    sprite = MENU_SPRITES.at(11);
                    let var23: i32 = 3 + u_i_D.get() % 6;
                    var21 = screen_center_x2;
                    let var24: i32 = var18;
                    var15 = var23;
                    let graphics3: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics3.clone(), var15, var24, var21, 0, 0, 0);
                }
                var17 -= 1;
            }
        }
        if !um_k_375(k_i_s.get()) {
            um_x_427();
        }
    }
}

pub fn um_b_262(mut var0: i32, param1: bool) {
    let mut var1: i32 = if param1 { 1 } else { 0 };
    SELECTED_EVENT_CATEGORY.set(0);
    um_Y_60();
    race_effects::um_f_328();
    RACE_TRACK_SLOT.put(0, var0 as i8);
    RACE_TRACK_INDEX.put(0, var0 as i8);
    RACE_VARIANT_INDEX.put(0, SELECTED_EVENT_CATEGORY.get() as i8);
    if var1 != 0 {
        RACE_MODE_NAMES.get().put(0, game_engine::um_b_244(199));
    } else {
        var1 = 0;
        RACE_MODE_NAMES.get().put(0, game_engine::um_b_244(151 + RACE_EVENT_TYPE.at(var1) as i32));
    }
    var1 = 0;
    RACE_MODE_HINTS.get().put(0, game_engine::um_b_244(177 + RACE_EVENT_TYPE.at(var1) as i32));
    IS_TUTORIAL_RACE.set(true);
    RACE_THUMBNAIL_FRAME.get().put(0, um_F_17(var0) as i8);
    RACE_SECONDARY_IMAGE_FRAME.get().put(0, um_G_20(var0) as i8);
    var1 = 0;
    let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var1) as i32);
    var1 = 0;
    RACE_EVENT_TYPE.put(0, ints.at(RACE_VARIANT_INDEX.at(var1) as i32).at(0) as i8);
    var1 = 0;
    let ints2: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var1) as i32);
    var1 = 0;
    var0 = ints2.at(RACE_VARIANT_INDEX.at(var1) as i32).at(4);
    var1 = 0;
    RACE_TRACK_NAMES.get().put(0, game_engine::um_b_244(TRACK_NAME_TEXT_IDS.at(RACE_TRACK_INDEX.at(var1) as i32).at(var0)));
    game_engine::um_b_244(174);
    u_str_h.set(game_engine::um_b_244(263 + game_engine::random_range(0, 7)));
}

pub fn km_S_67(mut var0: i32) {
    if var0 == 0 {
        um_l_382(1);
        {
            let mut var1: i32 = 0;
            while var1 < u_ai_Q.len() {
                u_ai_Q.put(var1, 0);
                u_ai_P.put(var1, 0);
                var1 += 1;
            }
        }
        u_z_H.set(false);
        um_m_388(0);
        k_as_a.put(0, k_as_b.at(16));
        set_screen_title(199);
        um_c_285(1, 2);
        set_item_description_table(u_aai_f.get());
        um_v_421();
        u_z_am.set(true);
        u_i_bM.set(k_as_b.at(16) as i32);
        u_i_bL.set(100);
    }
    if var0 == 3 {
        k_as_b.put(16, k_as_a.at(0));
    }
    if var0 == 1 {
        let mut var2: i32 = 1;
        'case3_1: {
            'case3_0: {
                match k_i_s.get() {
                    0 => break 'case3_0,
                    _ => break 'case3_1,
                }
            }
            var2 = u_ai_O.len();
        }
        let var3: bool = um_d_307(k_as_a.at(0) as i32, k_as_b.at(18) as i32);
        um_e_323(0, k_as_a.at(0) as i32);
        um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
        um_c_285(if var3 { 1 } else { -1 }, 2);
        let var4: i32 = if var3 { 7 } else { 5 };
        let var5: i32 = if var3 { 7 } else { 5 };
        if u_i_bL.assign(u_i_bL.get() + 30) >= 100 {
            if u_z_B.get() {
                u_z_G.set(true);
                u_i_bJ.set(0);
                um_b_262(u_aai_g.at(k_as_a.at(0) as i32).at(u_i_bJ.get()), u_z_G.get());
                if SELECTED_EVENT_CATEGORY.get() == 0 {
                    um_a_78(2, 40);
                } else {
                    um_a_78(2, 41);
                }
                um_g_340(4);
            } else {
                u_i_bM.set(k_as_a.at(0) as i32);
            }
        }
        if handle_menu_input_with_flag(var2, var4, var5, false) || um_m_389(var2) && var3 {
            u_z_B.set(true);
        }
    }
    if var0 == 2 {
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, 0, 0, 0, 0, 0);
        sprite = MENU_SPRITES.at(5);
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 1, 0, 0, 0, 0, 0);
        draw_title_bar();
        sprite = MENU_SPRITES.at(8);
        let mut var8: i32 = SCREEN_BOTTOM.get() - 48;
        let mut screen_center_x2: i32 = SCREEN_CENTER_X.get();
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, screen_center_x2, var8, 0, 0, 0);
        screen_center_x2 = u_i_bM.get();
        let mut var10: i32 = (({
            var8 = CUP_MEDAL_FLAGS.at(screen_center_x2) >> k_as_b.at(18) as i32 * 3;
            var8
        }) & 1)
            + ((var8 & 2) >> 1)
            + ((var8 & 4) >> 2);
        var0 = (device_config::SCREEN_WIDTH.get() >> 1) - (var10 * kifc_m::u_i_p.get() + (var10 - 1) * kifc_m::u_i_q.get() >> 1);
        for var11 in 0..var10 {
            if var8 & 4 != 0 {
                sprite = MENU_SPRITES.at(14);
                let var12: i32 = var0 + var11 * kifc_m::u_i_p.get() + var11 * kifc_m::u_i_q.get();
                let graphics2: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics2.clone(), 8, var12, 257, 0, 0, 0);
                var8 &= -5;
            } else if var8 & 2 != 0 {
                sprite = MENU_SPRITES.at(14);
                let var14: i32 = var0 + var11 * kifc_m::u_i_p.get() + var11 * kifc_m::u_i_q.get();
                let graphics3: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics3.clone(), 7, var14, 257, 0, 0, 0);
                var8 &= -3;
            } else if var8 & 1 != 0 {
                sprite = MENU_SPRITES.at(14);
                let var16: i32 = var0 + var11 * kifc_m::u_i_p.get() + var11 * kifc_m::u_i_q.get();
                let graphics4: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics4.clone(), 6, var16, 257, 0, 0, 0);
                var8 &= -2;
            }
        }
        if var10 == 0 {
            MENU_SPRITES.at(10).um_a_72(1);
        }
        sprite = MENU_SPRITES.at(10);
        let mut var18: i32 = screen_center_x2 + hd::track_count();
        let mut var19: i32 = device_config::SCREEN_WIDTH.get() >> 1;
        var8 = var18;
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), var8, var19, 250, 0, 0, 0);
        if var10 == 0 {
            MENU_SPRITES.at(10).um_a_72(0);
        }
        let var20: i32 = MENU_SPRITES.at(7).um_a_67(1);
        var0 = u_i_D.get() / 2 % var20;
        sprite = MENU_SPRITES.at(7);
        let mut graphics5: Graphics = game_engine::GRAPHICS.get();
        var18 = if um_k_372() && u_i_eq.get() == 1 { var0 } else { 0 };
        let mut var22: i32 = kifc_m::k_i_f.get() + 80;
        var19 = kifc_m::k_i_e.get();
        var10 = var18;
        let g: Graphics = graphics5.clone();
        sprite.um_a_164(g.clone(), 1, var10, var19, var22, 0, 0, 0);
        sprite = MENU_SPRITES.at(7);
        graphics5 = game_engine::GRAPHICS.get();
        var18 = if um_k_372() && u_i_eq.get() == 0 { var0 } else { 0 };
        var19 = kifc_m::k_i_f.get() + 80;
        var10 = kifc_m::k_i_d.get();
        var8 = var18;
        graphics = graphics5.clone();
        sprite.um_a_164(graphics.clone(), 0, var8, var10, var19, 0, 0, 0);
        game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), 0, 48, device_config::SCREEN_WIDTH.get(), 32);
        sprite = u_aol_c.at(1);
        graphics5 = game_engine::GRAPHICS.get();
        let text: JStr = game_engine::um_b_244(u_ai_O.at(u_i_bM.get()));
        let var25: i32 = SCREEN_CENTER_X.get() + -4;
        let text2: JStr = text.clone();
        let g2: Graphics = graphics5.clone();
        sprite.um_a_166(g2.clone(), text2.clone(), var25, 49, 17, true);
        var0 = ({
            var0 = device_config::SCREEN_WIDTH.get() >> 1;
            var0
        }) - 71;
        let var28: i32 = kifc_m::u_i_o.get();
        sprite = MENU_SPRITES.at(10);
        var18 = u_aai_g.at(screen_center_x2).at(0);
        let mut var29: i32 = var0 - 142;
        let mut var30: i32 = var28;
        var22 = var29;
        var19 = var18;
        let graphics6: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics6.clone(), var19, var22, var30, 0, 0, 0);
        sprite = MENU_SPRITES.at(10);
        var18 = u_aai_g.at(screen_center_x2).at(1);
        var30 = var28;
        var22 = var0;
        var19 = var18;
        let graphics7: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics7.clone(), var19, var22, var30, 0, 0, 0);
        sprite = MENU_SPRITES.at(10);
        var18 = u_aai_g.at(screen_center_x2).at(2);
        var29 = var0 + 142;
        var10 = var28;
        var8 = var29;
        screen_center_x2 = var18;
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), screen_center_x2, var8, var10, 0, 0, 0);
        let screen_height2: i32 = device_config::SCREEN_HEIGHT.get();
        var0 = device_config::SCREEN_WIDTH.get();
        game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, var0, screen_height2);
        let mut var34: bool = false;
        if !({
            var34 = um_d_307(k_as_a.at(0) as i32, k_as_a.at(18) as i32);
            var34
        }) {
            sprite = MENU_SPRITES.at(60);
            var8 = SCREEN_CENTER_X.get();
            let graphics8: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics8.clone(), 0, var8, 205, 0, 0, 0);
            draw_table_item_description(0, k_as_a.at(0) as i32);
        }
        let var36: i32 = k_as_b.at(18) as i32;
        let var37: i32 = u_i_bM.get();
        if NEW_CUP_FLAGS.get() & 1 << var37 + var36 * u_ai_O.len() != 0 && um_i_356() {
            let image: Image = u_aimage_b.at(5);
            screen_center_x2 = kifc_r::k_i_fk.get();
            let image2: Image = image.clone();
            game_engine::um_a_169(game_engine::GRAPHICS.get(), image2.clone(), screen_center_x2, 200, 20);
        }
        if um_i_356() && var34 {
            sprite = u_aol_c.at(2);
            graphics5 = game_engine::GRAPHICS.get();
            let text3: JStr = game_engine::um_b_244(22);
            var29 = device_config::SCREEN_WIDTH.get() >> 1;
            let var41: i32 = device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - 35;
            let var42: i32 = var29;
            let text4: JStr = text3.clone();
            let g3: Graphics = graphics5.clone();
            sprite.um_a_166(g3.clone(), text4.clone(), var42, var41, 3, true);
        }
        if var34 {
            um_m_389(1);
        }
    }
}

pub fn km_T_70(mut var0: i32) {
    if var0 == 0 {
        let mut var1: i32 = 2;
        if um_k_375(3) {
            var1 = 3;
        }
        um_l_382(if hd::EXTRAS.get() { hd::option_count(var1 == 3) } else { var1 });
        um_m_388(k_as_b.at(30) as i32);
        set_screen_title(33);
        um_c_285(1, 2);
        u_z_am.set(true);
        u_z_z.set(false);
    }
    if var0 == 3 {
        save_game_data();
    }
    if var0 == 1 && um_a_105(1, 7, 7, false, k_i_s.get() == 0, false) && (!hd::EXTRAS.get() || hd::change_option(k_i_s.get())) {
        match if hd::EXTRAS.get() && hd::is_reset(k_i_s.get()) { 2 } else { k_i_s.get() } {
            0 => {
                let mut var2: bool = false;
                if !k_z_g.assign({
                    var2 = !k_z_g.get();
                    var2
                }) {
                    show_on_display_0();
                } else {
                    let var3: bool = false;
                    let var4: i32 = 5;
                    var2 = false;
                    um_a_109(0, var4, var3, 0);
                }
            }
            1 => {
                um_a_109(0, 21, false, 0);
                let mut var5: bool = false;
                if IS_VIBRATION_ENABLED.assign({
                    var5 = !IS_VIBRATION_ENABLED.get();
                    var5
                }) {
                    game_engine::um_c_282(100);
                }
            }
            2 => {
                um_a_109(0, 21, false, 0);
                um_g_340(10);
            }
            _ => {}
        }
    }
    if var0 == 2 && u_z_am.get() {
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, 0, 0, 0, 0, 0);
        sprite = MENU_SPRITES.at(5);
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 1, 0, 0, 0, 0, 0);
        draw_title_bar();
        sprite = MENU_SPRITES.at(8);
        let mut var8: i32 = SCREEN_BOTTOM.get() - 48;
        let mut screen_center_x2: i32 = SCREEN_CENTER_X.get();
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, screen_center_x2, var8, 0, 0, 0);
        if hd::EXTRAS.get() {
            hd::draw_options(k_i_t.get(), if u_z_z.get() { k_i_s.get() } else { -1 }, hd::option_top(k_i_t.get()));
            return;
        }
        let ints: Arr<i32> = Arr::<i32>::new(4);
        MENU_SPRITES.at(3).um_a_112(0, 0, ints.clone(), 0);
        var0 = device_config::SCREEN_WIDTH.get() >> 1;
        let mut var11: i32 = u_ai_S.len() - 1;
        if um_k_375(3) {
            var11 = u_ai_S.len();
        }
        var8 = MENU_SPRITES.at(63).um_g_339(3);
        let var12: i32 = MENU_SPRITES.at(63).um_f_330(3);
        screen_center_x2 = 0 + (device_config::SCREEN_HEIGHT.get() - var8 * var11 >> 1);
        for var13 in 0..var11 {
            u_aol_c.at(1).um_a_72(1);
            if var13 == k_i_s.get() && u_z_z.get() {
                sprite = MENU_SPRITES.at(63);
                let var14: i32 = var0 - (var12 >> 1);
                let var15: i32 = screen_center_x2 + var8 * var13;
                let var16: i32 = var14;
                let graphics2: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics2.clone(), 2, var16, var15, 0, 0, 0);
                u_aol_c.at(1).um_a_72(2);
            } else {
                sprite = MENU_SPRITES.at(63);
                let var18: i32 = var0 - (var12 >> 1);
                let var19: i32 = screen_center_x2 + var8 * var13;
                let var20: i32 = var18;
                let graphics3: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics3.clone(), 3, var20, var19, 0, 0, 0);
            }
            sprite = u_aol_c.at(1);
            let mut graphics4: Graphics = game_engine::GRAPHICS.get();
            let mut text: JStr = game_engine::um_b_244(u_ai_S.at(var13));
            let mut var24: i32 = var0 - (if var13 == 2 { 0 } else { var12 >> 3 });
            let mut var25: i32 = screen_center_x2 + var13 * var8 + (var8 >> 1);
            let mut var26: i32 = var24;
            let mut text2: JStr = text.clone();
            let mut g: Graphics = graphics4.clone();
            sprite.um_a_166(g.clone(), text2.clone(), var26, var25, 3, true);
            match var13 {
                0 => {
                    sprite = u_aol_c.at(1);
                    graphics4 = game_engine::GRAPHICS.get();
                    text = game_engine::um_b_244(if k_z_g.get() { 19 } else { 20 });
                    var24 = var0 + (var12 >> 2) + (var12 >> 4);
                    var25 = screen_center_x2 + var13 * var8 + (var8 >> 1);
                    var26 = var24;
                    text2 = text.clone();
                    g = graphics4.clone();
                    sprite.um_a_166(g.clone(), text2.clone(), var26, var25, 3, true);
                }
                1 => {
                    sprite = u_aol_c.at(1);
                    graphics4 = game_engine::GRAPHICS.get();
                    text = game_engine::um_b_244(if IS_VIBRATION_ENABLED.get() { 19 } else { 20 });
                    var24 = var0 + (var12 >> 2) + (var12 >> 4);
                    var25 = screen_center_x2 + var13 * var8 + (var8 >> 1);
                    var26 = var24;
                    text2 = text.clone();
                    g = graphics4.clone();
                    sprite.um_a_166(g.clone(), text2.clone(), var26, var25, 3, true);
                }
                _ => {}
            }
        }
    }
}

pub fn state_about(var0: i32) {
    if var0 == 0 {
        um_l_382(1);
        um_m_388(0);
        set_screen_title(82);
        um_c_285(-1, 2);
        u_z_am.set(true);
        u_i_bQ.set(80 + about_layout::TEXT_AREA_HEIGHT.get());
        u_i_bR.set(215);
    }
    if var0 == 1 && !handle_menu_input(1, 5, 5) {
        u_i_bQ.set(u_i_bQ.get() - 2);
        if game_engine::is_key_held(2) || game_engine::is_key_held(14) {
            u_i_bQ.set(u_i_bQ.get() - 2);
        }
    }
    let mut var1: i32 = 0;
    if var0 == 2
        && ({
            var1 = if u_z_am.get() | game_engine::HAS_JUST_RESUMED.get() { 1 } else { 0 };
            var1
        }) != 0
    {
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, 0, 0, 0, 0, 0);
        draw_title_bar();
        game_engine::set_translucent_fill_color(-1442840576);
        game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), 0, 48, SCREEN_WIDTH.get(), 0 + SCREEN_BOTTOM.get() - 96);
        sprite = MENU_SPRITES.at(8);
        let var4: i32 = SCREEN_BOTTOM.get() - 48;
        let mut screen_center_x2: i32 = SCREEN_CENTER_X.get();
        graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 0, screen_center_x2, var4, 0, 0, 0);
        var1 = u_i_bQ.get();
        let mut var6: i32 = u_i_bR.get();
        screen_center_x2 = 0;
        um_e_325(0, 80, device_config::SCREEN_WIDTH.get(), about_layout::TEXT_AREA_HEIGHT.get());
        while var1 <= 80 + about_layout::TEXT_AREA_HEIGHT.get() && var6 <= 261 {
            let mut text: JStr = JStr::NULL;
            let mut var8: i32 = 0;
            if var6 == 216 {
                var8 = 0;
                NUMBER_BUFFER.get().delete(0, NUMBER_BUFFER.get().length());
                NUMBER_BUFFER.get().append(&game_engine::um_b_244(var6));
                NUMBER_BUFFER.get().append_char(32);
                NUMBER_BUFFER.get().append(&u_str_i.get());
                text = NUMBER_BUFFER.get().to_string();
                sprite = u_aol_c.at(2);
                let text2: JStr = text.clone();
                sprite.um_a_158(text2.clone(), Arr::<u16>::NULL);
            } else {
                var8 = 3;
                let mut text3: JStr = JStr::NULL;
                let mut var11: i32 = 0;
                if ({
                    var11 = ({
                        text3 = game_engine::um_b_244(var6);
                        text3.clone()
                    })
                    .index_of_1(94);
                    var11
                }) != -1
                {
                    NUMBER_BUFFER.get().delete(0, NUMBER_BUFFER.get().length());
                    let mut var12: i32 = 0;
                    let mut var13: i32 = var11;
                    while var11 != -1 {
                        if var12 != -1 && var13 != -1 {
                            NUMBER_BUFFER.get().append(&text3.substring_2(var12, var13));
                            NUMBER_BUFFER.get().append_char(10);
                        }
                        var12 = var11 + 1;
                        if ({
                            var13 = {
                                var11 = text3.index_of_2(94, var11 + 1);
                                var11
                            };
                            var13
                        }) == -1
                            && var12 < text3.length()
                        {
                            NUMBER_BUFFER.get().append(&text3.substring_1(var12));
                        }
                    }
                    text3 = NUMBER_BUFFER.get().to_string();
                }
                text = text3.clone();
                if text3.is_null() {
                    var6 += 1;
                    continue;
                }
                sprite = u_aol_c.at(2);
                let text4: JStr = text.clone();
                sprite.um_a_158(text4.clone(), Arr::<u16>::NULL);
            }
            u_aol_c.at(2).um_a_72(var8);
            let shorts: Arr<i16> = u_aol_c.at(2).um_a_149(text.clone(), 550);
            sprite = u_aol_c.at(2);
            let var16: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var17: i32 = var1;
            let var18: i32 = var16;
            let shorts2: Arr<i16> = shorts.clone();
            let text5: JStr = text.clone();
            let graphics2: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_167(graphics2.clone(), text5.clone(), shorts2.clone(), var18, var17, 0, -1, 17, -1);
            sprite = u_aol_c.at(2);
            let text6: JStr = text.clone();
            sprite.um_a_158(text6.clone(), Arr::<u16>::NULL);
            if animated_sprite::TEXT_WIDTH.get() > 550 {
                u_aol_c.at(2).um_a_146(text.clone(), 550);
            }
            var8 = shorts.at(0) as i32;
            if var6 == 216 {
                var8 += 2;
            }
            var1 += var8 * (u_aol_c.at(2).um_c_276() + u_aol_c.at(2).um_b_240());
            if var6 == u_i_bR.get() {
                screen_center_x2 = var8 * (u_aol_c.at(2).um_c_276() + u_aol_c.at(2).um_b_240());
            }
            var6 += 1;
        }
        um_e_325(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get());
        if u_i_bQ.get() + screen_center_x2 < 80 {
            u_i_bQ.set(u_i_bQ.get() + screen_center_x2);
            if u_i_bR.pre_inc() > 261 {
                u_i_bQ.set(80 + about_layout::TEXT_AREA_HEIGHT.get());
                u_i_bR.set(215);
            }
        }
    }
}

pub fn um_w_426(var0: i32) {
    if var0 == 0 {
        let mut var1: i32 = 0;
        um_g_343(0, -1);
        if !u_z_G.get() && SELECTED_EVENT_CATEGORY.get() != 6 {
            um_a_126(1, u_ai_U.get());
            um_l_382(6);
        } else {
            um_a_126(1, u_ai_W.get());
            um_l_382(5);
        }
        um_m_388(u_i_bS.get());
        u_i_bT.set(get_stacked_state(STATE_STACK_DEPTH.get() - 1));
        um_c_285(1, 2);
        u_z_am.set(true);
        k_z_h.set(is_sound_playing(0));
        var1 = um_a_62();
        if k_z_h.get() && var1 >= 8 {
            k_z_h.set(false);
        }
        show_on_display_0();
        u_z_z.set(false);
    }
    if var0 == 3 {
        if u_i_ba.get() == 42 && !IS_RACE_FINISHED.get() {
            u_z_e.set(false);
        }
        u_z_am.set(true);
        u_i_bS.set(k_i_s.get());
    }
    if var0 == 1 {
        if is_sound_playing(0) && km_g_603(k_i_y.get()) {
            um_p_404(0);
        }
        if um_j_364() {
            u_z_am.set(true);
            return;
        }
        um_ab_218();
        if !u_aai_m.assign(um_a_206(u_ai_ag.get())).is_null() {
            {
                let mut var2: i32 = 0;
                while var2 < u_aai_m.len() {
                    if um_b_275(u_aai_m.at(var2)) {
                        k_i_s.set(var2);
                        u_z_am.set(true);
                        u_z_z.set(true);
                    }
                    if um_a_204(u_aai_m.at(var2)) {
                        u_z_z.set(true);
                        um_a_109(0, 21, false, 0);
                        if k_i_s.get() == 0 {
                            um_l_379();
                        } else if u_ai_V.at(k_i_s.get()) != -1 {
                            if !u_z_G.get() && SELECTED_EVENT_CATEGORY.get() != 6 {
                                um_g_340(u_ai_V.at(k_i_s.get()));
                            } else {
                                um_g_340(u_ai_X.at(k_i_s.get()));
                            }
                        }
                    }
                    var2 += 1;
                }
            }
        }
        if handle_menu_input(1, 7, 7) {
            if k_i_s.get() == 0 {
                um_l_379();
            } else if u_ai_V.at(k_i_s.get()) != -1 {
                if !u_z_G.get() && SELECTED_EVENT_CATEGORY.get() != 6 {
                    um_g_340(u_ai_V.at(k_i_s.get()));
                } else {
                    um_g_340(u_ai_X.at(k_i_s.get()));
                }
            }
            u_i_bS.set(k_i_s.get());
        }
    }
    if var0 == 2 {
        match u_i_bT.get() {
            41 => {
                um_ae_221();
            }
            42 | 43 => {
                um_q_405();
            }
            _ => {}
        }
        km_d_557(k_i_s.get(), device_config::SCREEN_WIDTH.get() >> 1, device_config::SCREEN_HEIGHT.get() >> 1);
        u_z_am.set(false);
    }
}

pub fn um_x_429(var0: i32) {
    if var0 == 0 {
        let var1: i32 = 62;
        um_g_343(62, -1);
        um_a_126(1, Arr::<i32>::NULL);
        um_l_382(1);
        um_m_388(0);
        um_c_285(-1, 2);
        u_z_am.set(true);
    }
    if var0 == 1 {
        handle_menu_input_with_flag(1, 5, 5, true);
    }
    let mut var2: i32 = 0;
    if var0 == 2
        && ({
            var2 = if u_z_am.get() | game_engine::HAS_JUST_RESUMED.get() { 1 } else { 0 };
            var2
        }) != 0
    {
        match u_i_bT.get() {
            41 => {
                um_ae_221();
            }
            42 | 43 => {
                um_q_405();
            }
            _ => {}
        }
        var2 = device_config::SCREEN_WIDTH.get() >> 1;
        let var3: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
        um_i_361(var2, var3);
        draw_popup_headline(var2, var3);
        let ints: Arr<i32> = Arr::<i32>::new(4);
        MENU_SPRITES.at(4).um_a_112(u_i_cy.get(), 0, ints.clone(), 0);
        u_aol_c.at(2).um_a_72(1);
        let shorts: Arr<i16> = u_aol_c.at(2).um_a_149(game_engine::um_b_244(25 + k_i_s.get()), hd::fit_text(600, 10));
        let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
        let graphics: Graphics = game_engine::GRAPHICS.get();
        let text: JStr = game_engine::um_b_244(25 + k_i_s.get());
        let shorts2: Arr<i16> = shorts.clone();
        let text2: JStr = text.clone();
        let g: Graphics = graphics.clone();
        sprite.um_a_167(
            g.clone(),
            text2.clone(),
            shorts2.clone(),
            SCREEN_WIDTH.get() - hd::fit_text(600, 10) >> 1,
            hd::centre(260),
            0,
            -1,
            6,
            -1,
        );
        u_z_am.set(false);
    }
}

pub fn km_Y_82(var0: i32) {
    if var0 == 0 {
        let var1: i32 = 2;
        um_g_343(2, -1);
        if hd::EXTRAS.get() {
            um_a_126(1, Arr::<i32>::new(hd::option_count(false)));
            um_l_382(u_ai_ag.len());
        } else {
            um_a_126(2, u_ai_Y.get());
            um_l_382(2);
        }
        um_m_388(0);
        um_c_285(1, 2);
        u_z_z.set(false);
        u_z_am.set(true);
    }
    if var0 == 1 {
        let mut var2: bool = false;
        let var3: i32 = if ({
            var2 = k_i_s.get() == 0;
            var2
        }) {
            2
        } else {
            0
        };
        if um_a_105(1, 7, var3, false, var2, false) && (!hd::EXTRAS.get() || hd::change_option(k_i_s.get())) {
            u_z_am.set(true);
            match k_i_s.get() {
                0 => {
                    let mut var4: bool = false;
                    if !k_z_g.assign({
                        var4 = !k_z_g.get();
                        var4
                    }) {
                        show_on_display_0();
                    } else {
                        um_a_109(0, 21, false, 0);
                    }
                }
                1 => {
                    um_a_109(0, 21, false, 0);
                    let mut var5: bool = false;
                    IS_VIBRATION_ENABLED.set({
                        var5 = !IS_VIBRATION_ENABLED.get();
                        var5
                    });
                    save_game_data();
                    if IS_VIBRATION_ENABLED.get() {
                        game_engine::um_c_282(100);
                    }
                }
                _ => {}
            }
        }
    }
    let mut var6: i32 = 0;
    if var0 == 2
        && ({
            var6 = if u_z_am.get() | game_engine::HAS_JUST_RESUMED.get() { 1 } else { 0 };
            var6
        }) != 0
    {
        match u_i_bT.get() {
            41 => {
                um_ae_221();
            }
            42 | 43 => {
                um_q_405();
            }
            _ => {}
        }
        var6 = device_config::SCREEN_WIDTH.get() >> 1;
        let mut var7: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
        um_i_361(var6, var7);
        draw_popup_headline(var6, var7);
        let ints: Arr<i32> = Arr::<i32>::new(4);
        MENU_SPRITES.at(4).um_a_112(u_i_cy.get(), 0, ints.clone(), 0);
        if hd::EXTRAS.get() {
            hd::draw_options(k_i_t.get(), if u_z_z.get() { k_i_s.get() } else { -1 }, var7 + ints.at(1));
            return;
        }
        let var9: i32 = u_ai_S.len() - 1;
        let var10: i32 = MENU_SPRITES.at(63).um_g_339(3);
        let var11: i32 = MENU_SPRITES.at(63).um_f_330(3);
        var7 += ints.at(1);
        for var12 in 0..var9 {
            u_aol_c.at(1).um_a_72(1);
            if var12 == k_i_s.get() && u_z_z.get() {
                let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(63);
                let var14: i32 = var6 - (var11 >> 1);
                let var15: i32 = var7 + var10 * var12;
                let var16: i32 = var14;
                let graphics: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics.clone(), 2, var16, var15, 0, 0, 0);
                u_aol_c.at(1).um_a_72(2);
            } else {
                let sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(63);
                let var19: i32 = var6 - (var11 >> 1);
                let var20: i32 = var7 + var10 * var12;
                let var21: i32 = var19;
                let graphics2: Graphics = game_engine::GRAPHICS.get();
                sprite2.um_a_163(graphics2.clone(), 3, var21, var20, 0, 0, 0);
            }
            let mut sprite3: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(1);
            let mut graphics3: Graphics = game_engine::GRAPHICS.get();
            let mut text: JStr = game_engine::um_b_244(u_ai_T.at(var12));
            let mut var26: i32 = var6 - (if var12 == 2 { 0 } else { var11 >> 3 });
            let mut var27: i32 = var7 + var12 * var10 + (var10 >> 1);
            let mut var28: i32 = var26;
            let mut text2: JStr = text.clone();
            let mut g: Graphics = graphics3.clone();
            sprite3.um_a_166(g.clone(), text2.clone(), var28, var27, 3, true);
            match var12 {
                0 => {
                    sprite3 = u_aol_c.at(1);
                    graphics3 = game_engine::GRAPHICS.get();
                    text = game_engine::um_b_244(if k_z_g.get() { 57 } else { 58 });
                    var26 = var6 + (var11 >> 2) + (var11 >> 4);
                    var27 = var7 + var12 * var10 + (var10 >> 1);
                    var28 = var26;
                    text2 = text.clone();
                    g = graphics3.clone();
                    sprite3.um_a_166(g.clone(), text2.clone(), var28, var27, 3, true);
                }
                1 => {
                    sprite3 = u_aol_c.at(1);
                    graphics3 = game_engine::GRAPHICS.get();
                    text = game_engine::um_b_244(if IS_VIBRATION_ENABLED.get() { 57 } else { 58 });
                    var26 = var6 + (var11 >> 2) + (var11 >> 4);
                    var27 = var7 + var12 * var10 + (var10 >> 1);
                    var28 = var26;
                    text2 = text.clone();
                    g = graphics3.clone();
                    sprite3.um_a_166(g.clone(), text2.clone(), var28, var27, 3, true);
                }
                _ => {}
            }
        }
        u_z_am.set(false);
    }
}

pub fn um_z_435(var0: i32) {
    let mut var1: i32 = 0;
    let var2: i32 = RACE_TRACK_INDEX.at(var1) as i32 + 1;
    let var3: bool =
        SELECTED_EVENT_CATEGORY.get() != 0 || var2 >= EVENTS_BY_TYPE.at(SELECTED_EVENT_CATEGORY.get()).len() || !um_j_367(var2);
    if var0 == 0 {
        var1 = if var3 { 2 } else { 3 };
        let ints: Arr<i32> = if var3 { u_ai_aa.get() } else { u_ai_Z.get() };
        um_n_394(var1);
        um_o_400(0);
        if var3 {
            let var5: i32 = 15;
            um_g_343(15, -1);
        } else {
            let var6: i32 = 91;
            um_g_343(91, -1);
        }
        um_a_126(2, ints.clone());
        u_z_am.set(true);
        u_i_bU.set(-1);
        um_c_285(1, -1);
        u_z_z.set(false);
    }
    if var0 == 4 {
        um_o_400(0);
    }
    if var0 == 5 {
        um_o_400(0);
    }
    if var0 == 1 {
        if game_engine::HAS_JUST_RESUMED.get() {
            um_o_400(0);
            u_z_o.set(false);
        }
        let var7: i32 = 3;
        let var8: i32 = 3;
        if um_a_108(3, var7, false) {
            if k_i_v.get() == (if var3 { 1 } else { 2 }) {
                IS_RACE_LOADED.set(false);
                show_on_display_0();
                um_a_78(4, k_i_u.get());
                push_or_rewind_to_state(4);
            } else if k_i_v.get() == (if var3 { 0 } else { 1 }) {
                IS_RACE_LOADED.set(false);
                show_on_display_0();
                push_or_rewind_to_state(40);
            } else if k_i_v.get() == 0 && !var3 {
                u_i_bU.set(var2);
                if SELECTED_EVENT_CATEGORY.get() == 0 {
                    um_a_78(8, 40);
                } else {
                    um_a_78(8, 41);
                }
                um_g_340(4);
                u_z_am.set(false);
                return;
            }
        }
    }
    let mut var9: bool = false;
    if var0 == 2
        && ({
            var9 = u_z_am.get() | game_engine::HAS_JUST_RESUMED.get();
            var9
        })
    {
        um_b_274(false);
        km_d_557(k_i_v.get(), device_config::SCREEN_WIDTH.get() >> 1, device_config::SCREEN_HEIGHT.get() >> 1);
    }
}

pub fn um_A_3(var0: i32) {
    if var0 == 0 {
        NEWLY_UNLOCKED_TRACKS.set(Arr::<i32>::NULL);
        NEWLY_UNLOCKED_DRIVERS.set(Arr::<i32>::NULL);
        let mut var1: i32 = k_as_b.at(16) as i32;
        let mut var2: i32 = k_as_b.at(18) as i32;
        let mut var3: i32 = var1;
        NEW_CUP_FLAGS.set(NEW_CUP_FLAGS.get() & !(1 << var3 + var2 * u_ai_O.len()));
        UNLOCKED_TRACK_MESSAGE_INDEX.set(0);
        UNLOCKED_DRIVER_MESSAGE_INDEX.set(0);
        u_str_j.set(game_engine::um_b_244(if u_i_bK.get() < 3 { 76 } else { 75 }));
        if u_i_bK.get() < 3 {
            u_str_k.set(game_engine::um_b_244(205 + u_i_bK.get()));
            var1 = k_as_b.at(16) as i32;
            let var4: i32 = k_as_b.at(18) as i32;
            let var5: i32 = u_i_bK.get();
            var2 = var4;
            var3 = var1;
            CUP_MEDAL_FLAGS.put(var3, CUP_MEDAL_FLAGS.at(var3) | 1 << var2 * 3 + var5);
            save_game_data();
            u_i_bV.set(MENU_SPRITES.at(30).um_a_67(4));
        } else {
            u_str_k.set(game_engine::um_b_244(204));
        }
        if u_z_H.get() {
            var1 = k_as_b.at(16) as i32;
            var2 = k_as_b.at(18) as i32;
            var3 = var1;
            if !is_cup_completed(var1, var2) {
                if var2 == 0 {
                    if !is_cup_completed(var3, 1) {
                        'sw1: {
                            'case1_3: {
                                'case1_2: {
                                    'case1_1: {
                                        'case1_0: {
                                            match var3 {
                                                0 => break 'case1_0,
                                                1 => break 'case1_1,
                                                2 => break 'case1_2,
                                                3 => break 'case1_3,
                                                _ => break 'sw1,
                                            }
                                        }
                                        um_N_40(3);
                                        um_N_40(4);
                                        NEWLY_UNLOCKED_TRACKS.set(hd::unlock(Arr::of(vec![3, 4]), 0));
                                        um_m_390(1, 0);
                                        um_l_384(1, 0);
                                        um_m_390(1, 1);
                                        um_l_384(1, 1);
                                        break 'sw1;
                                    }
                                    um_N_40(5);
                                    NEWLY_UNLOCKED_TRACKS.set(hd::unlock(Arr::of(vec![5]), 1));
                                    um_m_390(2, 0);
                                    um_l_384(2, 0);
                                    um_m_390(2, 1);
                                    um_l_384(2, 1);
                                    break 'sw1;
                                }
                                um_m_390(3, 0);
                                um_l_384(3, 0);
                                um_m_390(3, 1);
                                um_l_384(3, 1);
                                NEWLY_UNLOCKED_TRACKS.set(hd::unlock(NEWLY_UNLOCKED_TRACKS.get(), 2));
                            }
                        }
                    }
                    if um_h_350(0) {
                        um_M_38(3);
                        NEWLY_UNLOCKED_DRIVERS.set(Arr::of(vec![3]));
                    }
                } else if var2 == 1 {
                    if !is_cup_completed(var3, 0) {
                        'sw2: {
                            'case2_3: {
                                'case2_2: {
                                    'case2_1: {
                                        'case2_0: {
                                            match var3 {
                                                0 => break 'case2_0,
                                                1 => break 'case2_1,
                                                2 => break 'case2_2,
                                                3 => break 'case2_3,
                                                _ => break 'sw2,
                                            }
                                        }
                                        um_N_40(3);
                                        um_N_40(4);
                                        NEWLY_UNLOCKED_TRACKS.set(hd::unlock(Arr::of(vec![3, 4]), 0));
                                        um_m_390(1, 0);
                                        um_l_384(1, 0);
                                        um_m_390(1, 1);
                                        um_l_384(1, 1);
                                        break 'sw2;
                                    }
                                    um_N_40(5);
                                    NEWLY_UNLOCKED_TRACKS.set(hd::unlock(Arr::of(vec![5]), 1));
                                    um_m_390(2, 0);
                                    um_l_384(2, 0);
                                    um_m_390(2, 1);
                                    um_l_384(2, 1);
                                    break 'sw2;
                                }
                                um_m_390(3, 0);
                                um_l_384(3, 0);
                                um_m_390(3, 1);
                                um_l_384(3, 1);
                                NEWLY_UNLOCKED_TRACKS.set(hd::unlock(NEWLY_UNLOCKED_TRACKS.get(), 2));
                            }
                        }
                    }
                    if um_h_350(1) {
                        let mut var6: i32 = 2;
                        {
                            let mut var7: i32 = 0;
                            while var7 < u_ai_O.len() {
                                um_m_390(var7, 2);
                                var7 += 1;
                            }
                        }
                        var6 = 2;
                        {
                            let mut var8: i32 = 0;
                            while var8 < u_ai_O.len() {
                                um_l_384(var8, 2);
                                var8 += 1;
                            }
                        }
                        um_O_42(2);
                        um_M_38(4);
                        NEWLY_UNLOCKED_DRIVERS.set(Arr::of(vec![4]));
                    }
                } else if var2 == 2 && um_h_350(2) {
                    um_M_38(5);
                    NEWLY_UNLOCKED_DRIVERS.set(Arr::of(vec![5]));
                    u_z_J.set(true);
                }
                let var9: i32 = var2;
                let var10: i32 = var3;
                COMPLETED_CUP_FLAGS.set(COMPLETED_CUP_FLAGS.get() | 1 << var9 * u_ai_O.len() + var10);
                save_game_data();
            }
        }
        u_z_I.set(true);
        let var11: i32 = if u_i_bK.get() < 3 { 6 } else { 7 };
        let var12: bool = false;
        var2 = var11;
        let var13: bool = false;
        um_a_109(0, var2, var12, 0);
        set_screen_title(199);
        um_v_421();
        u_z_am.set(true);
    }
    if var0 == 1 {
        let just_released_key: i32 = game_engine::get_just_released_key();
        u_z_am.set(true);
        um_g_341(FRAME_DELTA_FIXED.get());
        let mut var15: bool = false;
        if just_released_key == 5 || just_released_key == 11 || km_C_10() {
            'label129: {
                if u_z_I.get() {
                    u_z_I.set(false);
                    if !NEWLY_UNLOCKED_DRIVERS.get().is_null() || !NEWLY_UNLOCKED_TRACKS.get().is_null() {
                        break 'label129;
                    }
                } else if if !NEWLY_UNLOCKED_TRACKS.get().is_null()
                    && UNLOCKED_TRACK_MESSAGE_INDEX.get() < NEWLY_UNLOCKED_TRACKS.len()
                {
                    UNLOCKED_TRACK_MESSAGE_INDEX.pre_inc() < NEWLY_UNLOCKED_TRACKS.len()
                        || !NEWLY_UNLOCKED_DRIVERS.get().is_null()
                } else {
                    !NEWLY_UNLOCKED_DRIVERS.get().is_null()
                        && UNLOCKED_DRIVER_MESSAGE_INDEX.get() < NEWLY_UNLOCKED_DRIVERS.len()
                        && UNLOCKED_DRIVER_MESSAGE_INDEX.pre_inc() < NEWLY_UNLOCKED_DRIVERS.len()
                } {
                    break 'label129;
                }
                var15 = true;
            }
            if var15 {
                if u_z_J.get() {
                    u_z_J.set(false);
                    u_z_G.set(false);
                    push_or_rewind_to_state(37);
                } else {
                    u_z_G.set(false);
                    push_or_rewind_to_state(k_i_u.get());
                }
            }
        }
    }
    if var0 == 2 {
        if u_z_am.get() | game_engine::HAS_JUST_RESUMED.get() {
            let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(5);
            let mut graphics: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics.clone(), 0, 0, 0, 0, 0, 0);
            sprite = MENU_SPRITES.at(5);
            graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics.clone(), 1, 0, 0, 0, 0, 0);
            draw_title_bar();
            let var18: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
            if u_z_I.get() {
                if u_i_bK.get() < 3 {
                    MENU_SPRITES.at(30).um_a_72(u_i_bK.get());
                    sprite = MENU_SPRITES.at(30);
                    let var19: i32 = u_i_D.get() % u_i_bV.get();
                    let var20: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
                    let screen_center_x2: i32 = SCREEN_CENTER_X.get();
                    let var22: i32 = var19;
                    let graphics2: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_164(graphics2.clone(), 4, var22, screen_center_x2, var20, 0, 0, 0);
                }
                u_aol_c.at(2).um_a_72(1);
                let shorts: Arr<i16> = u_aol_c.at(2).um_a_149(u_str_k.get(), 550);
                sprite = u_aol_c.at(2);
                let var25: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                let var26: i32 = var18 + kifc_r::u_i_aU.get();
                let var27: i32 = var25;
                let shorts2: Arr<i16> = shorts.clone();
                let text: JStr = u_str_k.get();
                graphics = game_engine::GRAPHICS.get();
                sprite.um_a_167(graphics.clone(), text.clone(), shorts2.clone(), var27, var26, 0, -1, 17, -1);
            } else if !NEWLY_UNLOCKED_TRACKS.get().is_null() && UNLOCKED_TRACK_MESSAGE_INDEX.get() < NEWLY_UNLOCKED_TRACKS.len() {
                sprite = MENU_SPRITES.at(10);
                let var30: i32 = NEWLY_UNLOCKED_TRACKS.at(UNLOCKED_TRACK_MESSAGE_INDEX.get());
                let mut var31: i32 = kifc_r::u_i_p.get();
                let var32: i32 = kifc_r::u_i_n.get();
                let var33: i32 = var30;
                graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics.clone(), var33, var32, var31, 0, 0, 0);
                u_str_k.set(JStr::concat(&[
                    &game_engine::um_b_244(43),
                    &jstr(" "),
                    &game_engine::um_b_244(
                        TRACK_NAME_TEXT_IDS.at(NEWLY_UNLOCKED_TRACKS.at(UNLOCKED_TRACK_MESSAGE_INDEX.get())).at(0),
                    ),
                    &game_engine::um_b_244(44),
                ]));
                u_aol_c.at(2).um_a_72(1);
                let shorts3: Arr<i16> = u_aol_c.at(2).um_a_149(u_str_k.get(), 550);
                sprite = u_aol_c.at(2);
                let var35: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                let var36: i32 = var18 + kifc_r::u_i_aV.get();
                var31 = var35;
                let shorts4: Arr<i16> = shorts3.clone();
                let text2: JStr = u_str_k.get();
                graphics = game_engine::GRAPHICS.get();
                sprite.um_a_167(graphics.clone(), text2.clone(), shorts4.clone(), var31, var36, 0, -1, 17, -1);
            } else if !NEWLY_UNLOCKED_DRIVERS.get().is_null()
                && UNLOCKED_DRIVER_MESSAGE_INDEX.get() < NEWLY_UNLOCKED_DRIVERS.len()
            {
                sprite = MENU_SPRITES.at(61);
                let var39: i32 = NEWLY_UNLOCKED_DRIVERS.at(UNLOCKED_DRIVER_MESSAGE_INDEX.get()) + 6;
                let mut var40: i32 = kifc_r::u_i_p.get();
                let var41: i32 = kifc_r::u_i_o.get();
                let var42: i32 = var39;
                graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics.clone(), var42, var41, var40, 0, 0, 0);
                u_str_k.set(JStr::concat(&[
                    &game_engine::um_b_244(42),
                    &jstr(" "),
                    &game_engine::um_b_244(get_driver_name_text_id(
                        NEWLY_UNLOCKED_DRIVERS.at(UNLOCKED_DRIVER_MESSAGE_INDEX.get()),
                    )),
                ]));
                u_aol_c.at(2).um_a_72(1);
                let shorts5: Arr<i16> = u_aol_c.at(2).um_a_149(u_str_k.get(), 550);
                sprite = u_aol_c.at(2);
                let var44: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                let var45: i32 = var18 + kifc_r::u_i_aV.get();
                var40 = var44;
                let shorts6: Arr<i16> = shorts5.clone();
                let text3: JStr = u_str_k.get();
                graphics = game_engine::GRAPHICS.get();
                sprite.um_a_167(graphics.clone(), text3.clone(), shorts6.clone(), var40, var45, 0, -1, 17, -1);
            }
            u_aol_c.at(0).um_a_72(3);
            sprite = u_aol_c.at(0);
            let text4: JStr = u_str_j.get();
            sprite.um_a_158(text4.clone(), Arr::<u16>::NULL);
            let var49: i32 = device_config::SCREEN_WIDTH.get() - animated_sprite::TEXT_WIDTH.get() - 4 >> 1;
            sprite = u_aol_c.at(0);
            let var50: i32 = var18 - 140;
            let text5: JStr = u_str_j.get();
            graphics = game_engine::GRAPHICS.get();
            sprite.um_a_166(graphics.clone(), text5.clone(), var49, var50, 20, true);
        }
        if um_i_356() {
            u_aol_c.at(2).um_a_72(0);
            let sprite2: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let graphics3: Graphics = game_engine::GRAPHICS.get();
            let text6: JStr = game_engine::um_b_244(22);
            let var55: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var56: i32 = device_config::SCREEN_HEIGHT.get() - (device_config::SCREEN_HEIGHT.get() >> 3);
            let var57: i32 = var55;
            let text7: JStr = text6.clone();
            let g: Graphics = graphics3.clone();
            sprite2.um_a_166(g.clone(), text7.clone(), var57, var56, 17, true);
        }
    }
}

pub fn km_ab_357(mut var0: i32) {
    if var0 == 0 {
        if !IS_RACE_LOADED.get() {
            um_r_409();
        }
        um_ah_224();
        um_c_285(3, -1);
        u_z_e.set(true);
        um_v_421();
    }
    if var0 == 3 {
        show_on_display_0();
    }
    if var0 == 1 {
        let just_released_key: i32 = game_engine::get_just_released_key();
        let mut var2: i32 = 0;
        um_g_341({
            var2 = milli_to_fixed(game_engine::k_i_fe.get());
            var2
        });
        var2 = var2;
        let mut var3: bool = false;
        if u_i_bX.get() == 1 {
            if u_i_bY.assign(u_i_bY.get() + var2) >= u_i_bW.get() {
                u_i_bX.set(0);
                if u_i_bZ.assign(u_i_bZ.get() + 2) >= RACERS.len() {
                    var3 = true;
                }
            }
        } else if u_i_bX.get() == 0 {
            let mut var4: i32 = RACERS.at(u_i_bZ.get()).segment_index.get();
            let mut var5: i32 = 0;
            if ({
                var5 = RACERS.at(u_i_bZ.get()).segment_progress.get() - CAMERA_DISTANCE_BEHIND.get();
                var5
            }) < 0
            {
                var5 += 1024;
                if pre_dec(&mut var4) < 0 {
                    var4 += SEGMENT_COUNT.get();
                }
            }
            MAYBE_CAMERA_PRESET.set(u_i_fw.get());
            PREVIOUS_CAMERA_YAW.set(CAMERA_YAW.get());
            um_c_290(-race_entity::distance_in_track_units(kmh_to_fixed_meters_per_second(50), var2), 0, false);
            CAMERA_PITCH.set(um_b_251(CAMERA_PITCH.get(), SEGMENT_SLOPE.at(CAMERA_SEGMENT.get()), var2 * 6));
            if CAMERA_SEGMENT.get() < var4 || CAMERA_SEGMENT.get() == var4 && CAMERA_PROGRESS.get() <= var5 {
                CAMERA_PROGRESS.set(var5);
                CAMERA_SEGMENT.set(var4);
                u_i_bY.set(0);
                u_i_bX.set(1);
            }
        }
        if var3 || just_released_key == 18 || just_released_key == 5 || just_released_key == 11 || km_C_10() || um_n_392() {
            um_g_340(41);
        }
    }
    if var0 == 2 {
        um_b_274(false);
        if um_i_356() {
            u_aol_c.at(2).um_a_72(0);
            let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let graphics: Graphics = game_engine::GRAPHICS.get();
            let text: JStr = game_engine::um_b_244(50);
            let var9: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var10: i32 = device_config::SCREEN_HEIGHT.get() - 45;
            let var11: i32 = var9;
            let text2: JStr = text.clone();
            let g: Graphics = graphics.clone();
            sprite.um_a_166(g.clone(), text2.clone(), var11, var10, 17, true);
        }
        if u_i_bX.get() == 1 {
            let ints: Arr<i32> = Arr::<i32>::new(4);
            {
                let mut var15: i32 = 1;
                while var15 >= 0 {
                    var0 = RACERS.at(u_i_bZ.get() - var15).screen_x.get();
                    let var16: i32 = RACERS.at(u_i_bZ.get() - var15).screen_y.get()
                        - game_engine::fixed_to_int(RACERS.at(u_i_bZ.get() - var15).sprite_scale.get() * 50);
                    let mut var17: i32 = 0;
                    let mut sprite2: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                    let text3: JStr = RACERS.at(u_i_bZ.get() - var15).driver_name.get();
                    sprite2.um_a_158(text3.clone(), Arr::<u16>::NULL);
                    let mut text_width: i32 = animated_sprite::TEXT_WIDTH.get();
                    MENU_SPRITES.at(62).um_a_112(10, 2, ints.clone(), 0);
                    if ints.at(2) < text_width {
                        var17 = text_width - ints.at(2);
                    }
                    MENU_SPRITES.at(62).um_a_112(10, 0, ints.clone(), 0);
                    text_width = 0;
                    if var0 + ints.at(0) + var17 + ints.at(2) > device_config::SCREEN_WIDTH.get() {
                        text_width = var0 + ints.at(0) + var17 + ints.at(2) - device_config::SCREEN_WIDTH.get();
                    }
                    game_engine::set_translucent_fill_color(-1150917018);
                    game_engine::fill_rect_translucent(
                        game_engine::GRAPHICS.get(),
                        var0 - text_width + ints.at(0),
                        var16 + ints.at(1),
                        var17 + ints.at(2),
                        ints.at(3),
                    );
                    MENU_SPRITES.at(62).um_a_112(10, 1, ints.clone(), 0);
                    game_engine::GRAPHICS.get().set_color(0);
                    game_engine::GRAPHICS.get().fill_rect(
                        var0 - text_width + ints.at(0),
                        var16 + ints.at(1),
                        var17 + ints.at(2),
                        ints.at(3),
                    );
                    sprite2 = MENU_SPRITES.at(62);
                    let var21: i32 = var16;
                    let var22: i32 = var0;
                    let graphics2: Graphics = game_engine::GRAPHICS.get();
                    sprite2.um_a_163(graphics2.clone(), 10, var22, var21, 0, 0, 0);
                    MENU_SPRITES.at(62).um_a_112(10, 2, ints.clone(), 0);
                    u_aol_c.at(2).um_a_72(0);
                    sprite2 = u_aol_c.at(2);
                    let var24: i32 = var0 - text_width + ints.at(0) + (var17 + ints.at(2) >> 1);
                    let var25: i32 = var16 + ints.at(1);
                    text_width = var24;
                    let text4: JStr = RACERS.at(u_i_bZ.get() - var15).driver_name.get();
                    let graphics3: Graphics = game_engine::GRAPHICS.get();
                    sprite2.um_a_166(graphics3.clone(), text4.clone(), text_width, var25, 17, true);
                    var15 -= 1;
                }
            }
        }
    }
}

pub fn um_C_9(var0: i32) {
    if var0 == 0 {
        if !IS_RACE_LOADED.get() {
            um_r_409();
        }
        if !IS_RACE_FINISHED.get() {
            let var1: bool = true;
            let var2: i32 = u_i_aE.get();
            let var3: bool = false;
            um_a_109(0, var2, var1, 0);
        }
        um_Q_46(0);
        um_c_285(3, -1);
        u_z_e.set(true);
        um_v_421();
    }
    if var0 == 3 {
        k_z_h.set(false);
    }
    if var0 == 1 {
        let mut var4: i32 = 0;
        let mut var5: bool = false;
        var4 = game_engine::get_just_released_key();
        let mut var6: i32 = 0;
        um_g_341({
            var6 = milli_to_fixed(game_engine::k_i_fe.get());
            var6
        });
        var6 = var6;
        'label58: {
            if !INTRO_CAMERA_PATHS.get().is_null() {
                let mut var7: i32 = INTRO_CAMERA_PATHS.at(INTRO_PATH_INDEX.get()).len() / 4 - 1;
                if INTRO_KEYFRAME.get() < var7 {
                    var7 = um_I_26(INTRO_KEYFRAME.get() + 1) - um_I_26(INTRO_KEYFRAME.get()) << 10;
                    let var8: i32 = um_K_32(INTRO_KEYFRAME.get() + 1) - um_K_32(INTRO_KEYFRAME.get());
                    let var9: i32 = um_J_29(INTRO_KEYFRAME.get() + 1) - um_J_29(INTRO_KEYFRAME.get());
                    let mut var10: i32 = um_L_35(INTRO_KEYFRAME.get() + 1) - um_L_35(INTRO_KEYFRAME.get());
                    let mut var11: i32 = CAMERA_PROGRESS.get() + (CAMERA_SEGMENT.get() - um_I_26(INTRO_KEYFRAME.get()) << 10);
                    var10 = um_L_35(INTRO_KEYFRAME.get()) + var10 * var11 / var7;
                    MAYBE_CAMERA_PRESET.set(u_i_fw.get());
                    PREVIOUS_CAMERA_YAW.set(CAMERA_YAW.get());
                    um_c_290(race_entity::distance_in_track_units(kmh_to_fixed_meters_per_second(var10), var6), 0, false);
                    CAMERA_PITCH.set(um_b_251(CAMERA_PITCH.get(), SEGMENT_SLOPE.at(CAMERA_SEGMENT.get()), var6 * 6));
                    var11 = CAMERA_PROGRESS.get() + (CAMERA_SEGMENT.get() - um_I_26(INTRO_KEYFRAME.get()) << 10);
                    CAMERA_YAW_EXTRA.set(um_K_32(INTRO_KEYFRAME.get()) + var8 * var11 / var7);
                    APPLIED_CAMERA_HEIGHT.set(CAMERA_HEIGHT.assign(um_J_29(INTRO_KEYFRAME.get()) + var9 * var11 / var7));
                    if CAMERA_SEGMENT.get() >= um_I_26(INTRO_KEYFRAME.get() + 1) {
                        INTRO_KEYFRAME.inc();
                    }
                } else {
                    if INTRO_PATH_INDEX.pre_inc() >= INTRO_CAMERA_PATHS.len() {
                        var5 = true;
                        break 'label58;
                    }
                    um_Q_46(INTRO_PATH_INDEX.get());
                }
                var5 = false;
            } else {
                var5 = true;
            }
        }
        if var5 || var4 == 18 || var4 == 5 || var4 == 11 || km_C_10() || um_n_392() {
            let var12: i32 = 0;
            if RACE_EVENT_TYPE.at(var12) as i32 == 0 {
                um_g_340(39);
            } else {
                um_g_340(41);
            }
        }
    }
    if var0 == 2 {
        um_b_274(false);
        if um_i_356() {
            u_aol_c.at(2).um_a_72(0);
            let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let graphics: Graphics = game_engine::GRAPHICS.get();
            let text: JStr = game_engine::um_b_244(50);
            let var16: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var17: i32 = device_config::SCREEN_HEIGHT.get() - (device_config::SCREEN_HEIGHT.get() >> 3);
            let var18: i32 = var16;
            let text2: JStr = text.clone();
            let g: Graphics = graphics.clone();
            sprite.um_a_166(g.clone(), text2.clone(), var18, var17, 17, true);
        }
    }
}

pub fn um_D_12(var0: i32) {
    if var0 == 0 {
        if !IS_RACE_LOADED.get() {
            um_r_409();
        }
        um_c_285(if IS_RACE_FINISHED.get() { -1 } else { 4 }, -1);
        u_z_e.set(false);
        if (PREVIOUS_GAME_STATE.get() == 41 || k_z_h.get() || u_i_bd.get() > -1 && u_i_bd.get() < 8) && !IS_RACE_FINISHED.get() {
            if PLAYER_RACER.get().power_state.get() != 32 {
                let var1: bool = true;
                let var2: i32 = u_i_aE.get();
                let var3: bool = false;
                um_a_109(0, var2, var1, 0);
            } else {
                let var4: bool = true;
                let var5: i32 = 4;
                let var6: bool = false;
                um_a_109(0, var5, var4, 0);
            }
        }
    }
    if var0 == 1 {
        let mut var7: i32 = 0;
        let mut var8: bool = false;
        'label642: {
            um_at_236();
            let mut var9: i32 = {
                var7 = game_engine::get_just_released_key();
                var7
            };
            if ARE_CHEATS_ENABLED.get() || ARE_DEBUG_KEYS_ENABLED.get() {
                if var9 == 5 {
                    var9 = 11;
                } else if var9 == 1 {
                    var9 = 8;
                } else if var9 == 2 {
                    var9 = 14;
                } else if var9 == 3 {
                    var9 = 10;
                } else if var9 == 4 {
                    var9 = 12;
                }
                if var9 == 17 {
                    IS_INSTANT_FINISH_ARMED.set(!IS_INSTANT_FINISH_ARMED.get());
                } else {
                    if u_z_G.get() && var9 == 16 {
                        u_z_H.set(u_i_bK.assign(u_i_bJ.get()) == 0);
                        um_a_78(4, 38);
                        push_or_rewind_to_state(4);
                        var8 = true;
                        break 'label642;
                    }
                    if IS_INSTANT_FINISH_ARMED.get() && var9 >= 7 && var9 <= 15 {
                        PLAYER_RACER.get().lap.set(LAP_COUNT.get());
                        let var10: i32 = 0;
                        'sw1: {
                            'case1_2: {
                                'case1_1: {
                                    'case1_0: {
                                        match RACE_EVENT_TYPE.at(var10) {
                                            0 | 1 | 3 | 7 | 8 | 9 | 10 => break 'case1_0,
                                            2 | 11 => break 'case1_1,
                                            4 | 5 | 6 => break 'case1_2,
                                            _ => break 'sw1,
                                        }
                                    }
                                    u_z_ao.set(PLAYER_RACER.get().race_position.get() < 3);
                                    break 'sw1;
                                }
                                u_z_ao.set(PLAYER_RACER.get().race_position.get() == 0);
                            }
                        }
                        IS_RACE_FINISHED.set(true);
                        um_O_41();
                        IS_INSTANT_FINISH_ARMED.set(false);
                        var8 = true;
                        break 'label642;
                    }
                }
            }
            var8 = false;
        }
        if var8 {
            return;
        }
        if um_a_86(0, 0, 60, 60) {
            u_i_eu.inc();
        }
        if um_a_86(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get()) && !um_b_255(0, 0, 60, 60) {
            u_i_eu.set(0);
        }
        if u_i_eu.get() >= 5 {
            PLAYER_RACER.get().lap.set(LAP_COUNT.get());
            let var11: i32 = 0;
            'sw2: {
                'case2_2: {
                    'case2_1: {
                        'case2_0: {
                            match RACE_EVENT_TYPE.at(var11) {
                                0 | 1 | 3 | 7 | 8 | 9 | 10 => break 'case2_0,
                                2 | 11 => break 'case2_1,
                                4 | 5 | 6 => break 'case2_2,
                                _ => break 'sw2,
                            }
                        }
                        u_z_ao.set(PLAYER_RACER.get().race_position.get() < 3);
                        break 'sw2;
                    }
                    u_z_ao.set(PLAYER_RACER.get().race_position.get() == 0);
                }
            }
            IS_RACE_FINISHED.set(true);
            um_O_41();
            IS_INSTANT_FINISH_ARMED.set(false);
            u_i_eu.set(0);
            var8 = true;
        } else {
            var8 = false;
        }
        if var8 {
            return;
        }
        if IS_RACE_FINISHED.get() {
            um_c_285(-1, -1);
        }
        FRAME_DELTA_FIXED.set(milli_to_fixed(game_engine::k_i_fe.get()));
        if !IS_RACE_FINISHED.get() {
            let mut var12: i32 = 0;
            'label557: {
                match RACE_EVENT_TYPE.at(var12) {
                    0 => {
                        if PLAYER_RACER.get().lap.get() > LAP_COUNT.get() {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(PLAYER_RACER.get().race_position.get() < 3);
                        }
                    }
                    1 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        let player_racer2: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        let var14: i32 = PLAYER_RACER.get().segment_index.get() + player_racer2.lap.get() * SEGMENT_COUNT.get();
                        if HAS_NO_RECORD_YET.get() {
                            u_i_ca.set(TIME_ATTACK_TIME.get());
                        }
                        if var14 >= TIME_ATTACK_ZONE_END.get() {
                            IS_RACE_FINISHED.set(true);
                            if u_z_ao.assign(TIME_ATTACK_TIME.get() <= TIME_ATTACK_MEDAL_TIMES.at(2)) {
                                {
                                    let mut var15: i32 = 0;
                                    while var15 < TIME_ATTACK_MEDAL_TIMES.len() {
                                        if TIME_ATTACK_TIME.get() <= TIME_ATTACK_MEDAL_TIMES.at(var15) {
                                            player_racer2.race_position.set(var15);
                                            insert_time_attack_record(var15, TIME_ATTACK_TIME.get());
                                            um_o_397();
                                            break;
                                        }
                                        var15 += 1;
                                    }
                                }
                            }
                            if HAS_NO_RECORD_YET.get() {
                                u_z_ao.set(true);
                                player_racer2.race_position.set(0);
                                insert_time_attack_record(0, TIME_ATTACK_TIME.get());
                                um_o_397();
                            }
                        } else {
                            TIME_ATTACK_TIME.set(TIME_ATTACK_TIME.get() + var12);
                        }
                    }
                    2 => {
                        if PLAYER_RACER.get().lap.get() > LAP_COUNT.get() {
                            IS_RACE_FINISHED.set(true);
                            let mut var16: i32 = 0;
                            let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var16) as i32);
                            var16 = 0;
                            u_z_ao.set(PLAYER_RACER.get().ring_count.get() >= ints.at(RACE_VARIANT_INDEX.at(var16) as i32).at(1));
                        }
                    }
                    3 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        let player_racer3: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        let mut var19: i32 = 0;
                        if ({
                            var19 = PLAYER_RACER.get().segment_index.get() + player_racer3.lap.get() * SEGMENT_COUNT.get();
                            var19
                        }) >= DRIFT_ZONE_END.get()
                        {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(false);
                            player_racer3.race_position.set(3);
                            {
                                let mut var20: i32 = 0;
                                while var20 < DRIFT_MEDAL_SCORES.len() {
                                    if DRIFT_SCORE.get() >= DRIFT_MEDAL_SCORES.at(var20) {
                                        player_racer3.race_position.set(var20);
                                        u_z_ao.set(true);
                                        break 'label557;
                                    }
                                    var20 += 1;
                                }
                            }
                        } else if player_racer3.drift_direction.get() != 0 && player_racer3.speed.get() != 0 {
                            DRIFT_SCORE.set(DRIFT_SCORE.get() + var12 / 10);
                        }
                    }
                    4 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        let player_racer4: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        if HAS_NO_RECORD_YET.get() {
                            u_i_ca.set(STOP_AND_GO_TIME.get());
                        }
                        if player_racer4.lap.get() > LAP_COUNT.get() {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(false);
                            player_racer4.race_position.set(3);
                            if STOP_AND_GO_TIME.get() <= STOP_AND_GO_BEST_SCORE.get() || HAS_NO_RECORD_YET.get() {
                                u_z_ao.set(true);
                                player_racer4.race_position.set(0);
                                k_ai_e.put(k_as_b.at(12) as i32, STOP_AND_GO_TIME.get());
                                um_n_391();
                            }
                        } else {
                            STOP_AND_GO_PHASE_TIMER.set(STOP_AND_GO_PHASE_TIMER.get() - var12);
                            match STOP_AND_GO_LIGHT_FRAME.get() {
                                0 => {
                                    if STOP_AND_GO_PHASE_TIMER.get() <= 0 {
                                        um_k_377(1, STOP_AND_GO_PHASE_TIME1.get());
                                    }
                                }
                                1 => {
                                    if STOP_AND_GO_PHASE_TIMER.get() <= 0 {
                                        um_k_377(2, STOP_AND_GO_PHASE_TIME2.get());
                                    }
                                }
                                2 => {
                                    if player_racer4.speed.get() != 0 && !IS_STOP_AND_GO_PENALTY_ACTIVE.get() {
                                        IS_STOP_AND_GO_PENALTY_ACTIVE.set(true);
                                        STOP_AND_GO_TIME.set(STOP_AND_GO_TIME.get() + STOP_AND_GO_PENALTY_TIME.get());
                                        STOP_AND_GO_VIOLATION_COUNT.inc();
                                        player_racer4.apply_hit(
                                            16384,
                                            player_racer4.speed.get(),
                                            Ref::<race_entity::RaceEntity>::NULL,
                                        );
                                        um_k_377(2, STOP_AND_GO_PENALTY_COOLDOWN.get());
                                    }
                                    if STOP_AND_GO_PHASE_TIMER.get() <= 0 {
                                        if !IS_STOP_AND_GO_PENALTY_ACTIVE.get() {
                                            PLAYER_RACER.get().u_i_L.set(2);
                                            PLAYER_RACER.get().item_uses_left.set(1);
                                        }
                                        IS_STOP_AND_GO_PENALTY_ACTIVE.set(false);
                                        um_k_377(0, STOP_AND_GO_PHASE_TIME2.get());
                                    }
                                }
                                _ => {}
                            }
                            STOP_AND_GO_TIME.set(STOP_AND_GO_TIME.get() + var12);
                        }
                    }
                    5 => {
                        if PLAYER_RACER.get().lap.get() > LAP_COUNT.get() {
                            IS_RACE_FINISHED.set(true);
                            if HAS_NO_RECORD_YET.get() {
                                LAST_BUT_NOT_LEAST_BEST_SCORE.set(LAST_BUT_NOT_LEAST_SCORE.get());
                            }
                            if PLAYER_RACER.get().race_position.get() == 0 {
                                if LAST_BUT_NOT_LEAST_SCORE.get() > k_ai_f.at(k_as_b.at(12) as i32) {
                                    k_ai_f.put(k_as_b.at(12) as i32, LAST_BUT_NOT_LEAST_SCORE.get());
                                    um_n_391();
                                }
                                u_z_ao.set(true);
                            } else {
                                u_z_ao.set(false);
                            }
                        } else if rt::host_now_0() - LAST_BUT_NOT_LEAST_TICK_MS.get() > 1000 && PLAYER_RACER.get().lap.get() != 0
                        {
                            LAST_BUT_NOT_LEAST_TICK_MS.set(rt::host_now_0());
                            LAST_BUT_NOT_LEAST_SCORE.set(
                                LAST_BUT_NOT_LEAST_SCORE.get()
                                    + LAST_BUT_NOT_LEAST_POINTS_BY_POSITION.at(PLAYER_RACER.get().race_position.get()),
                            );
                        }
                    }
                    6 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        if TUTORIAL_STEP.get() <= 9 {
                            if IS_FIRE_HELD_AT_START.get() > 0 {
                                if IS_FIRE_HELD_AT_START.assign(IS_FIRE_HELD_AT_START.get() - (var12 << 8)) < 0 {
                                    TUTORIAL_STEP.inc();
                                    IS_FIRE_HELD_AT_START.set(0);
                                    TUTORIAL_RING_BASE.set(PLAYER_RACER.get().ring_count.assign(0));
                                }
                            } else {
                                let mut var22: i32 = 0;
                                if ({
                                    var22 = game_engine::get_just_pressed_key();
                                    var22
                                }) != 17
                                    && !um_n_392()
                                {
                                    'sw9: {
                                        'case9_7: {
                                            'case9_6: {
                                                'case9_5: {
                                                    'case9_4: {
                                                        'case9_3: {
                                                            'case9_2: {
                                                                'case9_1: {
                                                                    'case9_0: {
                                                                        match TUTORIAL_STEP.get() {
                                                                            0 => break 'case9_0,
                                                                            1 => break 'case9_1,
                                                                            2 => break 'case9_2,
                                                                            3 => break 'case9_3,
                                                                            4 => break 'case9_4,
                                                                            5 | 6 => break 'case9_5,
                                                                            7 => break 'case9_6,
                                                                            8 | 9 => break 'case9_7,
                                                                            _ => break 'sw9,
                                                                        }
                                                                    }
                                                                    if var22 == 10 || var22 == 3 || km_b_408() {
                                                                        IS_FIRE_HELD_AT_START.set(TUTORIAL_STEP_DONE_TIME);
                                                                    }
                                                                    break 'sw9;
                                                                }
                                                                if var22 == 12 || var22 == 4 || km_e_570() {
                                                                    IS_FIRE_HELD_AT_START.set(TUTORIAL_STEP_DONE_TIME);
                                                                }
                                                                break 'sw9;
                                                            }
                                                            if PLAYER_RACER.get().speed.get() == 0 {
                                                                IS_FIRE_HELD_AT_START.set(TUTORIAL_STEP_DONE_TIME);
                                                            }
                                                            break 'sw9;
                                                        }
                                                        if var22 == 6 || um_a_64() {
                                                            IS_FIRE_HELD_AT_START.set(TUTORIAL_STEP_DONE_TIME);
                                                        }
                                                        break 'sw9;
                                                    }
                                                    if PLAYER_RACER.get().item_roulette_timer.get() > 0 {
                                                        IS_FIRE_HELD_AT_START.set(TUTORIAL_STEP_DONE_TIME);
                                                    }
                                                    break 'sw9;
                                                }
                                                if IS_FIRE_HELD_AT_START.get() == 0 {
                                                    PLAYER_RACER.get().u_i_N.set(4);
                                                    PLAYER_RACER.get().u_i_O.set(1);
                                                }
                                                break 'sw9;
                                            }
                                            PLAYER_RACER.get().um_b_274(false);
                                            if PLAYER_RACER.get().ring_count.get() >= 10 {
                                                IS_FIRE_HELD_AT_START.set(TUTORIAL_STEP_DONE_TIME);
                                            }
                                        }
                                    }
                                } else {
                                    um_a_78(4, 17);
                                    push_or_rewind_to_state(4);
                                }
                            }
                        }
                    }
                    7 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        let player_racer5: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        let var24: i32 = PLAYER_RACER.get().segment_index.get() + player_racer5.lap.get() * SEGMENT_COUNT.get();
                        if (player_racer5.k_i_Q.get() == 0 || player_racer5.k_i_Q.get() == 3) && !player_racer5.k_z_i.get() {
                            if u_i_cG.get() > u_ai_ai.at(2) {
                                u_i_cG.set(u_ai_ai.at(2));
                                IS_RACE_FINISHED.set(true);
                                u_z_ao.set(false);
                                player_racer5.race_position.set(3);
                            } else if var24 >= u_i_cF.get() {
                                IS_RACE_FINISHED.set(true);
                                u_z_ao.set(true);
                                {
                                    let mut var25: i32 = 0;
                                    while var25 < u_ai_ai.len() {
                                        if u_i_cG.get() <= u_ai_ai.at(var25) {
                                            player_racer5.race_position.set(var25);
                                            break 'label557;
                                        }
                                        var25 += 1;
                                    }
                                }
                            } else {
                                u_i_cG.set(u_i_cG.get() + var12);
                            }
                        } else {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(false);
                            player_racer5.race_position.set(3);
                        }
                    }
                    8 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        let player_racer6: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        let var27: i32 = PLAYER_RACER.get().segment_index.get() + player_racer6.lap.get() * SEGMENT_COUNT.get();
                        if u_i_cD.get() > u_ai_ah.at(2) || player_racer6.k_i_Q.get() == 2 {
                            u_i_cD.set(u_ai_ah.at(2));
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(false);
                            player_racer6.race_position.set(3);
                        } else if var27 >= u_i_cC.get() + 2 {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(false);
                            player_racer6.race_position.set(3);
                        } else if var27 >= u_i_cC.get() && var27 < u_i_cC.get() + 2 && player_racer6.speed.get() == 0 {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(true);
                            {
                                let mut var28: i32 = 0;
                                while var28 < u_ai_ah.len() {
                                    if u_i_cD.get() <= u_ai_ah.at(var28) {
                                        player_racer6.race_position.set(var28);
                                        break 'label557;
                                    }
                                    var28 += 1;
                                }
                            }
                        } else {
                            u_i_cD.set(u_i_cD.get() + var12);
                        }
                    }
                    9 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        let player_racer7: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        let var30: i32 = PLAYER_RACER.get().segment_index.get() + player_racer7.lap.get() * SEGMENT_COUNT.get();
                        if (player_racer7.k_i_Q.get() == 0 || player_racer7.k_i_Q.get() == 3) && !player_racer7.k_z_i.get() {
                            if MAYBE_EVENT_TIMER_EVENT9.get() > MEDAL_TIMES_EVENT9.at(2) {
                                MAYBE_EVENT_TIMER_EVENT9.set(MEDAL_TIMES_EVENT9.at(2));
                                IS_RACE_FINISHED.set(true);
                                u_z_ao.set(false);
                                player_racer7.race_position.set(3);
                            } else if var30 >= EVENT_ZONE_END_EVENT9.get() {
                                IS_RACE_FINISHED.set(true);
                                u_z_ao.set(true);
                                {
                                    let mut var31: i32 = 0;
                                    while var31 < MEDAL_TIMES_EVENT9.len() {
                                        if MAYBE_EVENT_TIMER_EVENT9.get() <= MEDAL_TIMES_EVENT9.at(var31) {
                                            player_racer7.race_position.set(var31);
                                            break 'label557;
                                        }
                                        var31 += 1;
                                    }
                                }
                            } else {
                                MAYBE_EVENT_TIMER_EVENT9.set(MAYBE_EVENT_TIMER_EVENT9.get() + var12);
                            }
                        } else {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(false);
                            player_racer7.race_position.set(3);
                        }
                    }
                    10 => {
                        var12 = FRAME_DELTA_FIXED.get();
                        let player_racer8: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        if EVENT_TIMER_EVENT10.get() > MEDAL_TIMES_EVENT10.at(2) {
                            u_i_cD.set(MEDAL_TIMES_EVENT10.at(2));
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(false);
                            player_racer8.race_position.set(3);
                        } else {
                            EVENT_TIMER_EVENT10.set(EVENT_TIMER_EVENT10.get() + var12);
                        }
                    }
                    11 => {
                        let player_racer9: Ref<race_entity::RaceEntity> = PLAYER_RACER.get();
                        let mut var34: i32 = 0;
                        if ({
                            var34 = PLAYER_RACER.get().segment_index.get() + player_racer9.lap.get() * SEGMENT_COUNT.get();
                            var34
                        }) >= EVENT_ZONE_END_EVENT11.get()
                        {
                            IS_RACE_FINISHED.set(true);
                            u_z_ao.set(PLAYER_RACER.get().race_position.get() == 0);
                        }
                    }
                    _ => {}
                }
            }
            if IS_RACE_FINISHED.get() {
                um_O_41();
            }
        }
        if IS_RACE_FINISHED.get() {
            if PLAYER_RACER.get().previous_lap.get() != PLAYER_RACER.get().lap.get()
                && PLAYER_RACER.get().previous_lap.get() == LAP_COUNT.get()
            {
                {
                    let mut var35: i32 = 0;
                    while var35 < RACERS.len() {
                        let mut racer: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
                        if ({
                            racer = RACERS.at(var35);
                            racer.clone()
                        })
                        .lap
                        .get()
                            <= LAP_COUNT.get()
                        {
                            let var37: i32 = game_engine::fixed_divide(
                                race_entity::track_units_to_meters(
                                    ((LAP_COUNT.get() - racer.lap.get() + 1) * SEGMENT_COUNT.get() - racer.segment_index.get()
                                        + 1
                                        << 10)
                                        - racer.segment_progress.get(),
                                ) << device_config::FIXED_POINT_SHIFT,
                                kmh_to_fixed_meters_per_second(200),
                            );
                            u_ai_s.put(RACERS.at(var35).racer_id.get(), u_ai_s.at(RACERS.at(var35).racer_id.get()) + var37);
                        }
                        u_ai_s.put(
                            RACERS.at(var35).racer_id.get(),
                            u_ai_s.at(RACERS.at(var35).racer_id.get()) + RACERS.at(var35).race_position.get() * 50,
                        );
                        var35 += 1;
                    }
                }
            }
        } else {
            {
                let mut var38: i32 = 0;
                while var38 < RACERS.len() {
                    let var39: i32 = RACERS.at(var38).lap.get();
                    if RACERS.at(var38).lap.get() <= LAP_COUNT.get() {
                        u_ai_s.put(
                            RACERS.at(var38).racer_id.get(),
                            u_ai_s.at(RACERS.at(var38).racer_id.get()) + FRAME_DELTA_FIXED.get(),
                        );
                    }
                    var38 += 1;
                }
            }
            let mut lap: i32 = PLAYER_RACER.get().lap.get();
            if PLAYER_RACER.get().lap.get() == 0 {
                lap = 1;
            } else if lap > LAP_COUNT.get() {
                lap = LAP_COUNT.get();
            }
            u_ai_bg.put(lap - 1, u_ai_bg.at(lap - 1) + FRAME_DELTA_FIXED.get());
        }
        if !IS_RACE_FINISHED.get()
            && PLAYER_RACER.get().previous_lap.get() != PLAYER_RACER.get().lap.get()
            && PLAYER_RACER.get().lap.get() > 1
        {
            let mut var41: i32 = 0;
            if ({
                var41 = PLAYER_RACER.get().lap.get() - 2;
                var41
            }) >= LAP_COUNT.get()
            {
                var41 = LAP_COUNT.get() - 1;
            }
            let var42: i32 = u_ai_bg.at(var41);
            u_i_fx.set(race_hud_layout::u_i_f.get());
            if u_i_fz.get() > var42 {
                u_i_fz.set(var42);
            }
        }
        um_L_36(FRAME_DELTA_FIXED.get());
        um_V_56(FRAME_DELTA_FIXED.get());
        randomize_speed_lines();
        if IS_RACE_FINISHED.get() {
            'label434: {
                PLAYER_RACER.get().heading_angle.set(0);
                u_z_Q.set(false);
                u_z_P.set(false);
                let var43: i32 = 0;
                'sw20: {
                    'case20_3: {
                        'case20_2: {
                            'case20_1: {
                                'case20_0: {
                                    match RACE_EVENT_TYPE.at(var43) {
                                        0 | 1 | 4 | 5 => break 'case20_0,
                                        2 | 3 => break 'case20_1,
                                        6 | 7 | 8 | 9 | 10 | 11 | 12 => break 'case20_2,
                                        _ => break 'case20_3,
                                    }
                                }
                                u_i_cA.set(u_i_cA.get() + FRAME_DELTA_FIXED.get());
                            }
                            u_z_P.set(true);
                            u_ox_a.get().um_a_72(50);
                            if !u_ox_a.get().is_animation_finished() {
                                break 'label434;
                            }
                            break 'sw20;
                        }
                        if PLAYER_RACER.get().speed.get() == 0 && MAYBE_BOOST_CAMERA_LAG.get() == 0 {
                            u_z_P.set(true);
                            if u_z_ao.get() {
                                u_ox_a.get().um_a_72(50);
                                if !u_ox_a.get().is_animation_finished() {
                                    break 'label434;
                                }
                            }
                            break 'sw20;
                        }
                    }
                    break 'label434;
                }
                u_z_Q.set(true);
            }
            let just_released_key: i32 = game_engine::get_just_released_key();
            um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
            if (just_released_key == 5
                || just_released_key == 11
                || u_i_cA.get() > u_i_cz.get() && SELECTED_EVENT_CATEGORY.get() == 0
                || (u_i_eg.get() != -1 || u_i_eh.get() != -1)
                    && (u_i_eg.get() >= u_i_ee
                        && u_i_eg.get() <= u_i_ag.get() - u_i_ef
                        && u_i_eh.get() > u_i_ah.get() - 21
                        && u_i_eh.get() < u_i_ah.get()
                        || u_i_eh.get() >= 0 && u_i_eh.get() <= u_i_ah.get() - 21))
                && u_z_Q.get()
            {
                k_i_cm.set(0);
                let var45: i32 = 0;
                match RACE_EVENT_TYPE.at(var45) {
                    0 | 1 | 4 | 5 => {
                        um_g_340(43);
                    }
                    2 | 3 => {
                        push_or_rewind_to_state(36);
                    }
                    6 => {
                        um_a_78(4, 6);
                        push_or_rewind_to_state(4);
                    }
                    _ => {
                        um_a_78(4, 38);
                        push_or_rewind_to_state(4);
                    }
                }
            }
        }
        if (var7 == 18 || game_engine::HAS_JUST_RESUMED.get() && !u_z_e.get()) && !IS_RACE_FINISHED.get() {
            u_z_e.set(true);
            u_i_bS.set(0);
            um_g_340(33);
        }
    }
    if var0 == 2 {
        um_q_405();
    }
}

pub fn draw_score_result() {
    if PLAYER_RACER.get().race_position.get() != 0 {
        game_engine::set_translucent_fill_color(i32::MIN);
        game_engine::fill_rect_translucent(
            game_engine::GRAPHICS.get(),
            0,
            0,
            device_config::SCREEN_WIDTH.get(),
            device_config::SCREEN_HEIGHT.get(),
        );
        let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(15);
        let var1: i32 = race_hud_layout::LOSE_PICTURE_Y.get();
        let var2: i32 = race_hud_layout::LOSE_PICTURE_X.get();
        let graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), 13, var2, var1, 0, 0, 0);
    } else {
        let ints: Arr<i32> = Arr::<i32>::new(4);
        MENU_SPRITES.at(4).um_a_112(3, 0, ints.clone(), 0);
        let var5: i32 = device_config::SCREEN_WIDTH.get() - MENU_SPRITES.at(4).um_f_330(0) >> 1;
        let mut var6: i32 = ints.at(2);
        let var7: i32 = device_config::SCREEN_HEIGHT.get() - ints.at(3) - 5 >> 1;
        for var8 in 0..2 {
            if var8 % 2 == 0 {
                game_engine::set_translucent_fill_color(-1726934767);
                game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), var5 + ints.at(0), var7 + ints.at(1), var6, 72);
            } else {
                game_engine::set_translucent_fill_color(-2130706433);
                game_engine::fill_rect_translucent(
                    game_engine::GRAPHICS.get(),
                    var5 + ints.at(0),
                    var7 + ints.at(1) + 72,
                    var6,
                    72,
                );
            }
        }
        let mut sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(4);
        let graphics2: Graphics = game_engine::GRAPHICS.get();
        sprite2.um_a_163(graphics2.clone(), 3, var5, var7, 0, 0, 0);
        u_aol_c.at(1).um_a_72(1);
        sprite2 = u_aol_c.at(1);
        let mut graphics3: Graphics = game_engine::GRAPHICS.get();
        let mut text: JStr = game_engine::um_b_244(54);
        let mut var13: i32 = device_config::SCREEN_WIDTH.get() >> 1;
        let mut var14: i32 = var7 + 4;
        let mut var15: i32 = var13;
        let text2: JStr = text.clone();
        let g: Graphics = graphics3.clone();
        sprite2.um_a_166(g.clone(), text2.clone(), var15, var14, 17, true);
        let var18: i32 = race_results_layout::FIRST_ROW_Y.get();
        for var19 in 0..1 {
            var6 = var7 + 62;
            var15 = PLAYER_RACER.get().character_type.get();
            sprite2 = MENU_SPRITES.at(61);
            graphics3 = game_engine::GRAPHICS.get();
            let var20: i32 = var5 + 4;
            let var21: i32 = var6 + 15 - (MENU_SPRITES.at(61).um_g_339(var15) >> 1);
            let mut var22: i32 = var20;
            let g2: Graphics = graphics3.clone();
            sprite2.um_a_163(g2.clone(), var15, var22, var21, 0, 0, 0);
            let var24: u16 = game_engine::um_b_244(81).to_char_array().at(0);
            format_thousands(LAST_BUT_NOT_LEAST_SCORE.get(), var24, false);
            u_aol_c.at(0).um_a_72(3);
            sprite2 = u_aol_c.at(0);
            graphics3 = game_engine::GRAPHICS.get();
            text = NUMBER_BUFFER.get().to_string();
            var13 = var5 + var18 + 110;
            var22 = var6 + 10;
            let var25: i32 = var13;
            let text3: JStr = text.clone();
            let g3: Graphics = graphics3.clone();
            sprite2.um_a_166(g3.clone(), text3.clone(), var25, var22, 20, true);
        }
        var6 = var7 + 62 + 72;
        sprite2 = u_aol_c.at(2);
        graphics3 = game_engine::GRAPHICS.get();
        text = game_engine::um_b_244(49);
        var13 = var5 + 4;
        let var28: i32 = var6 + 10 + 2;
        var14 = var13;
        let text4: JStr = text.clone();
        let g4: Graphics = graphics3.clone();
        sprite2.um_a_166(g4.clone(), text4.clone(), var14, var28, 20, true);
        let var31: u16 = game_engine::um_b_244(81).to_char_array().at(0);
        format_thousands(LAST_BUT_NOT_LEAST_BEST_SCORE.get(), var31, false);
        sprite2 = u_aol_c.at(0);
        graphics3 = game_engine::GRAPHICS.get();
        text = NUMBER_BUFFER.get().to_string();
        var13 = var5 + var18 + 110;
        let var32: i32 = var6 + 10 + 4;
        var6 = var13;
        let text5: JStr = text.clone();
        let g5: Graphics = graphics3.clone();
        sprite2.um_a_166(g5.clone(), text5.clone(), var6, var32, 20, true);
    }
    if um_i_356() {
        u_aol_c.at(2).um_a_72(0);
        let sprite3: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
        let graphics4: Graphics = game_engine::GRAPHICS.get();
        let text6: JStr = game_engine::um_b_244(50);
        let var38: i32 = device_config::SCREEN_WIDTH.get() >> 1;
        let var39: i32 = device_config::SCREEN_HEIGHT.get() - 14;
        let var40: i32 = var38;
        let text7: JStr = text6.clone();
        let g6: Graphics = graphics4.clone();
        sprite3.um_a_166(g6.clone(), text7.clone(), var40, var39, 3, true);
    }
}

pub fn draw_time_result(var0: i32) {
    let ints: Arr<i32> = Arr::<i32>::new(4);
    MENU_SPRITES.at(4).um_a_112(3, 0, ints.clone(), 0);
    let var2: i32 = device_config::SCREEN_WIDTH.get() - MENU_SPRITES.at(4).um_f_330(3) >> 1;
    let mut var3: i32 = ints.at(2);
    let var4: i32 = device_config::SCREEN_HEIGHT.get() - ints.at(3) - 5 >> 1;
    for var5 in 0..2 {
        if var5 % 2 == 0 {
            game_engine::set_translucent_fill_color(-1726934767);
            game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), var2 + ints.at(0), var4 + ints.at(1), var3, 72);
        } else {
            game_engine::set_translucent_fill_color(-2130706433);
            game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), var2 + ints.at(0), var4 + ints.at(1) + 72, var3, 72);
        }
    }
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(4);
    let graphics: Graphics = game_engine::GRAPHICS.get();
    sprite.um_a_163(graphics.clone(), 3, var2, var4, 0, 0, 0);
    u_aol_c.at(1).um_a_72(1);
    sprite = u_aol_c.at(1);
    let text: JStr = game_engine::um_b_244(54);
    sprite.um_a_158(text.clone(), Arr::<u16>::NULL);
    sprite = u_aol_c.at(1);
    let mut graphics2: Graphics = game_engine::GRAPHICS.get();
    let mut text2: JStr = game_engine::um_b_244(54);
    let mut var11: i32 = device_config::SCREEN_WIDTH.get() - animated_sprite::TEXT_WIDTH.get() >> 1;
    let mut var12: i32 = var4 + 4;
    let mut var13: i32 = var11;
    let mut text3: JStr = text2.clone();
    let g: Graphics = graphics2.clone();
    sprite.um_a_166(g.clone(), text3.clone(), var13, var12, 20, true);
    let var16: i32 = race_results_layout::FIRST_ROW_Y.get();
    for var17 in 0..1 {
        var3 = var4 + 62;
        var13 = PLAYER_RACER.get().character_type.get();
        sprite = MENU_SPRITES.at(61);
        graphics2 = game_engine::GRAPHICS.get();
        let var18: i32 = var2 + 4;
        let var19: i32 = var3 + 15 - (MENU_SPRITES.at(61).um_g_339(var13) >> 1);
        let mut var20: i32 = var18;
        let g2: Graphics = graphics2.clone();
        sprite.um_a_163(g2.clone(), var13, var20, var19, 0, 0, 0);
        format_time(var0, true, true, false);
        u_aol_c.at(0).um_a_72(3);
        sprite = u_aol_c.at(0);
        graphics2 = game_engine::GRAPHICS.get();
        text2 = NUMBER_BUFFER.get().to_string();
        var11 = var2 + var16 + 110;
        var20 = var3 + 10;
        let var22: i32 = var11;
        let text4: JStr = text2.clone();
        let g3: Graphics = graphics2.clone();
        sprite.um_a_166(g3.clone(), text4.clone(), var22, var20, 20, true);
    }
    var3 = var4 + 62 + 72;
    sprite = u_aol_c.at(2);
    graphics2 = game_engine::GRAPHICS.get();
    text2 = game_engine::um_b_244(46);
    var11 = var2 + 4;
    var12 = var3 + 10 + 6;
    var13 = var11;
    text3 = text2.clone();
    let g4: Graphics = graphics2.clone();
    sprite.um_a_166(g4.clone(), text3.clone(), var13, var12, 20, true);
    format_time(u_i_ca.get(), true, true, false);
    sprite = u_aol_c.at(0);
    graphics2 = game_engine::GRAPHICS.get();
    text2 = NUMBER_BUFFER.get().to_string();
    var11 = var2 + var16 + 110;
    var3 = var3 + 10 + 4;
    let var26: i32 = var11;
    let text5: JStr = text2.clone();
    let g5: Graphics = graphics2.clone();
    sprite.um_a_166(g5.clone(), text5.clone(), var26, var3, 20, true);
    if um_i_356() {
        u_aol_c.at(2).um_a_72(0);
        sprite = u_aol_c.at(2);
        graphics2 = game_engine::GRAPHICS.get();
        text2 = game_engine::um_b_244(50);
        var11 = device_config::SCREEN_WIDTH.get() >> 1;
        var3 = device_config::SCREEN_HEIGHT.get() - 14;
        let var29: i32 = var11;
        let text6: JStr = text2.clone();
        let g6: Graphics = graphics2.clone();
        sprite.um_a_166(g6.clone(), text6.clone(), var29, var3, 3, true);
    }
}

pub fn um_F_18(mut var0: i32) {
    if var0 == 0 {
        u_z_L.set(false);
        if u_z_G.get() {
            {
                let mut var1: i32 = 0;
                while var1 < RACERS.len() {
                    u_ai_P.put(RACERS.at(var1).character_type.get(), u_ai_Q.at(RACERS.at(var1).character_type.get()));
                    u_ai_Q.put(
                        RACERS.at(var1).character_type.get(),
                        u_ai_Q.at(RACERS.at(var1).character_type.get()) + u_ai_R.at(var1),
                    );
                    var1 += 1;
                }
            }
            let bytes: Arr<Arr<i8>> = Arr::fill(u_ai_Q.len(), || Arr::<i8>::new(2));
            {
                let mut var3: i32 = 0;
                while var3 < u_ai_Q.len() {
                    bytes.at(var3).put(0, u_ai_Q.at(var3) as i8);
                    bytes.at(var3).put(1, var3 as i8);
                    var3 += 1;
                }
            }
            for var4 in 0..bytes.len() {
                for var5 in var4 + 1..bytes.len() {
                    if bytes.at(var5).at(0) as i32 > bytes.at(var4).at(0) as i32 {
                        let var6: i8 = bytes.at(var5).at(0);
                        bytes.at(var5).put(0, bytes.at(var4).at(0));
                        bytes.at(var4).put(0, var6);
                        let var7: i8 = bytes.at(var5).at(1);
                        bytes.at(var5).put(1, bytes.at(var4).at(1));
                        bytes.at(var4).put(1, var7);
                    }
                }
            }
            {
                let mut var8: i32 = 0;
                while var8 < u_ai_ab.len() {
                    u_ai_ab.put(var8, bytes.at(var8).at(1) as i32);
                    var8 += 1;
                }
            }
            let mut var9: i32 = 0;
            {
                let mut var10: i32 = 0;
                while var10 < u_ai_ab.len() {
                    if PLAYER_RACER.get().character_type.get() == u_ai_ab.at(var10) {
                        var9 = var10;
                        break;
                    }
                    var10 += 1;
                }
            }
            u_i_bK.set(var9);
            u_z_H.set(var9 == 0);
        }
        um_c_285(-1, -1);
        um_v_421();
        u_i_cb.set(if RACERS.len() <= 6 { RACERS.len() } else { 6 });
        u_i_cc.set(0);
        u_i_cd.set(0);
        u_i_ce.set(0);
        u_z_K.set(false);
    }
    if var0 == 1 {
        um_L_36(FRAME_DELTA_FIXED.assign(milli_to_fixed(game_engine::k_i_fe.get())));
        if km_C_10() {
            u_z_L.set(true);
        }
        PLAYER_RACER.get().heading_angle.set(0);
        let just_released_key: i32 = game_engine::get_just_released_key();
        um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
        match u_i_ce.get() {
            0 => {
                'sw12: {
                    'case12_2: {
                        'case12_1: {
                            'case12_0: {
                                match SELECTED_EVENT_CATEGORY.get() {
                                    0 => break 'case12_0,
                                    1 | 4 | 5 => break 'case12_1,
                                    2 | 3 => break 'case12_2,
                                    _ => break 'sw12,
                                }
                            }
                            if u_i_cd.get() < 140 {
                                u_i_cd.set(u_i_cd.get() + 30);
                            } else if u_i_cc.get() < u_i_cb.get() {
                                if u_z_L.get() {
                                    u_i_cc.set(u_i_cb.get());
                                    return;
                                }
                                u_i_cc.inc();
                                u_i_cd.set(0);
                            } else {
                                u_z_K.set(true);
                            }
                            break 'sw12;
                        }
                        u_i_cc.set(u_i_cb.get());
                        u_z_K.set(true);
                    }
                }
                if (just_released_key == 5 || just_released_key == 11 || km_C_10()) && u_z_K.get() {
                    if u_z_G.get() {
                        u_i_ce.inc();
                        u_i_cd.set(140);
                    } else if 0 == RACE_COUNT.get() - 1 {
                        push_or_rewind_to_state(36);
                    } else {
                        um_a_78(8, 40);
                        push_or_rewind_to_state(4);
                    }
                    u_z_K.set(false);
                }
            }
            1 => {
                if u_i_cd.assign(u_i_cd.get() - 30) <= 0 {
                    u_i_cd.set(0);
                    u_i_ce.inc();
                }
            }
            2 => {
                if u_i_cd.assign(u_i_cd.get() + 30) > 140 {
                    u_i_cd.set(140);
                    u_i_ce.inc();
                }
            }
            3 => {
                u_z_K.set(true);
                {
                    let mut var12: i32 = 0;
                    while var12 < RACERS.len() {
                        if u_ai_P.at(RACERS.at(var12).character_type.get()) < u_ai_Q.at(RACERS.at(var12).character_type.get()) {
                            u_ai_P.inc_at(RACERS.at(var12).character_type.get());
                            u_z_K.set(false);
                        }
                        var12 += 1;
                    }
                }
                if (just_released_key == 5 || just_released_key == 11 || km_C_10()) && u_z_K.get() {
                    u_i_ce.inc();
                    u_z_K.set(false);
                    {
                        let mut var13: i32 = 0;
                        while var13 < RACERS.len() {
                            if u_ai_P.at(RACERS.at(var13).character_type.get()) < u_ai_Q.at(RACERS.at(var13).character_type.get())
                            {
                                u_ai_P
                                    .put(RACERS.at(var13).character_type.get(), u_ai_Q.at(RACERS.at(var13).character_type.get()));
                            }
                            var13 += 1;
                        }
                    }
                    let mut var14: bool = false;
                    {
                        let mut var15: i32 = 0;
                        while var15 < u_ai_ab.len() {
                            let racer: Ref<race_entity::RaceEntity> = um_d_302(u_ai_ab.at(var15));
                            if u_ai_ad.at(racer.race_position.get()) > u_ai_ac.at(var15) {
                                u_ai_ad.put(racer.race_position.get(), u_ai_ad.at(racer.race_position.get()) - 10);
                                if u_ai_ad.at(racer.race_position.get()) < u_ai_ac.at(var15) {
                                    u_ai_ad.put(racer.race_position.get(), u_ai_ac.at(var15));
                                }
                                var14 = true;
                            } else if u_ai_ad.at(racer.race_position.get()) < u_ai_ac.at(var15) {
                                u_ai_ad.put(racer.race_position.get(), u_ai_ad.at(racer.race_position.get()) + 10);
                                if u_ai_ad.at(racer.race_position.get()) > u_ai_ac.at(var15) {
                                    u_ai_ad.put(racer.race_position.get(), u_ai_ac.at(var15));
                                }
                                var14 = true;
                            }
                            var15 += 1;
                        }
                    }
                    if u_i_bJ.get() == 0 || !var14 {
                        if u_i_bJ.pre_inc() >= u_aai_g.at(k_as_b.at(16) as i32).len() {
                            um_a_78(4, 38);
                            push_or_rewind_to_state(4);
                        } else {
                            um_a_78(8, 40);
                            push_or_rewind_to_state(4);
                        }
                    }
                }
            }
            4 => {
                u_z_K.set(true);
                {
                    let mut var17: i32 = 0;
                    while var17 < u_ai_ab.len() {
                        let racer2: Ref<race_entity::RaceEntity> = um_d_302(u_ai_ab.at(var17));
                        if u_ai_ad.at(racer2.race_position.get()) > u_ai_ac.at(var17) {
                            u_ai_ad.put(racer2.race_position.get(), u_ai_ad.at(racer2.race_position.get()) - 10);
                            if u_ai_ad.at(racer2.race_position.get()) < u_ai_ac.at(var17) {
                                u_ai_ad.put(racer2.race_position.get(), u_ai_ac.at(var17));
                            }
                            u_z_K.set(false);
                        } else if u_ai_ad.at(racer2.race_position.get()) < u_ai_ac.at(var17) {
                            u_ai_ad.put(racer2.race_position.get(), u_ai_ad.at(racer2.race_position.get()) + 10);
                            if u_ai_ad.at(racer2.race_position.get()) > u_ai_ac.at(var17) {
                                u_ai_ad.put(racer2.race_position.get(), u_ai_ac.at(var17));
                            }
                            u_z_K.set(false);
                        }
                        var17 += 1;
                    }
                }
                if (just_released_key == 5 || just_released_key == 11 || km_C_10()) && u_z_K.get() {
                    u_z_K.set(false);
                    if u_i_bJ.pre_inc() >= u_aai_g.at(k_as_b.at(16) as i32).len() {
                        um_a_78(4, 38);
                        push_or_rewind_to_state(4);
                    } else {
                        um_a_78(8, 40);
                        push_or_rewind_to_state(4);
                    }
                }
            }
            _ => {}
        }
    }
    if var0 == 2 {
        um_b_274(false);
        match SELECTED_EVENT_CATEGORY.get() {
            0 => {
                let var19: i32 = if RACERS.len() <= 6 { RACERS.len() } else { 6 };
                let ints: Arr<i32> = Arr::<i32>::new(4);
                MENU_SPRITES.at(4).um_a_112(0, 0, ints.clone(), 0);
                let mut var21: i32 = var19;
                let var22: i32 = device_config::SCREEN_WIDTH.get() - MENU_SPRITES.at(4).um_f_330(0) >> 1;
                var0 = ints.at(2);
                for var23 in 0..var21 {
                    if var23 % 2 == 0 {
                        game_engine::set_translucent_fill_color(-2130706433);
                        game_engine::fill_rect_translucent(
                            game_engine::GRAPHICS.get(),
                            var22 + ints.at(0),
                            5 + ints.at(1) + var23 * 72,
                            var0,
                            72,
                        );
                    } else {
                        game_engine::set_translucent_fill_color(-1726934767);
                        game_engine::fill_rect_translucent(
                            game_engine::GRAPHICS.get(),
                            var22 + ints.at(0),
                            5 + ints.at(1) + var23 * 72,
                            var0,
                            72,
                        );
                    }
                }
                MENU_SPRITES.at(4).um_a_112(0, 1, ints.clone(), 0);
                game_engine::set_translucent_fill_color(-1726934767);
                game_engine::fill_rect_translucent(
                    game_engine::GRAPHICS.get(),
                    var22 + ints.at(0),
                    5 + ints.at(1),
                    ints.at(2),
                    var21 * 72,
                );
                let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(4);
                let var25: i32 = var22;
                let graphics: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics.clone(), 0, var25, 5, 0, 0, 0);
                var0 = race_results_layout::FIRST_ROW_Y.get();
                'label312: {
                    match u_i_ce.get() {
                        0 | 1 => {
                            let var27: bool = !um_i_356() && u_i_ce.get() == 0;
                            u_aol_c.at(1).um_a_72(1);
                            if u_i_ce.get() == 1 {
                                let var28: i32 = u_i_cd.get() * device_config::SCREEN_WIDTH.get() / 140;
                                game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, var28, 30);
                            }
                            sprite = u_aol_c.at(1);
                            let mut graphics2: Graphics = game_engine::GRAPHICS.get();
                            let mut text: JStr = game_engine::um_b_244(54);
                            let mut var31: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                            let text2: JStr = text.clone();
                            let g: Graphics = graphics2.clone();
                            sprite.um_a_166(g.clone(), text2.clone(), var31, 8, 17, true);
                            if u_i_ce.get() == 1 {
                                var21 = device_config::SCREEN_HEIGHT.get();
                                let screen_width2: i32 = device_config::SCREEN_WIDTH.get();
                                game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, screen_width2, var21);
                            }
                            for var35 in 0..var19 {
                                let mut racer3: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
                                if var35 == var19 - 1 && PLAYER_RACER.get().race_position.get() >= var19 {
                                    racer3 = PLAYER_RACER.get();
                                    var31 = PLAYER_RACER.get().race_position.get() + 1;
                                } else {
                                    racer3 = RACERS.at(var35);
                                    var31 = var35 + 1;
                                }
                                let var37: i32 = 67 + var35 * 72;
                                let mut var38: i32 = racer3.k_i_aq.get();
                                if racer3.entity_kind.get() == 0 && var27 {
                                    var38 = racer3.character_type.get();
                                    u_aol_c.at(0).um_a_72(3);
                                    sprite = u_aol_c.at(0);
                                    graphics2 = game_engine::GRAPHICS.get();
                                    text = rt::string_value_of_1(var31);
                                    let var39: i32 = var37 + 10;
                                    let var40: i32 = var22;
                                    let text3: JStr = text.clone();
                                    let g2: Graphics = graphics2.clone();
                                    sprite.um_a_166(g2.clone(), text3.clone(), var40, var39, 20, true);
                                } else {
                                    u_aol_c.at(0).um_a_72(0);
                                    sprite = u_aol_c.at(0);
                                    graphics2 = game_engine::GRAPHICS.get();
                                    text = rt::string_value_of_1(var31);
                                    let var43: i32 = var37 + 10;
                                    let var44: i32 = var22;
                                    let text4: JStr = text.clone();
                                    let g3: Graphics = graphics2.clone();
                                    sprite.um_a_166(g3.clone(), text4.clone(), var44, var43, 20, true);
                                }
                                sprite = MENU_SPRITES.at(61);
                                graphics2 = game_engine::GRAPHICS.get();
                                let mut var47: i32 = var22 + var0 - (MENU_SPRITES.at(61).um_f_330(var38) >> 1);
                                let var48: i32 = var37 + 15 - (MENU_SPRITES.at(61).um_g_339(var38) >> 1);
                                let var49: i32 = var47;
                                let var50: i32 = var38;
                                let g4: Graphics = graphics2.clone();
                                sprite.um_a_163(g4.clone(), var50, var49, var48, 0, 0, 0);
                                format_time(u_ai_s.at(racer3.racer_id.get()), true, true, false);
                                sprite = u_aol_c.at(0);
                                graphics2 = game_engine::GRAPHICS.get();
                                text = NUMBER_BUFFER.get().to_string();
                                var47 = var22 + var0 + (MENU_SPRITES.at(61).um_f_330(var38) >> 1) + 5;
                                let var52: i32 = var37 + 10;
                                let var53: i32 = var47;
                                let text5: JStr = text.clone();
                                let g5: Graphics = graphics2.clone();
                                sprite.um_a_166(g5.clone(), text5.clone(), var53, var52, 20, true);
                                let screen_height2: i32 = device_config::SCREEN_HEIGHT.get();
                                let screen_width3: i32 = device_config::SCREEN_WIDTH.get();
                                game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, screen_width3, screen_height2);
                                if u_i_cc.get() == var35 && !u_z_L.get() {
                                    break 'label312;
                                }
                            }
                        }
                        2 | 3 => {
                            let var58: bool = !um_i_356() && u_i_ce.get() == 3;
                            u_aol_c.at(1).um_a_72(1);
                            if u_i_ce.get() == 2 {
                                let var59: i32 = u_i_cd.get() * device_config::SCREEN_WIDTH.get() / 140;
                                game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, var59, 30);
                            }
                            sprite = u_aol_c.at(1);
                            let mut graphics3: Graphics = game_engine::GRAPHICS.get();
                            let mut text6: JStr = game_engine::um_b_244(63);
                            let var62: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                            let text7: JStr = text6.clone();
                            let g6: Graphics = graphics3.clone();
                            sprite.um_a_166(g6.clone(), text7.clone(), var62, 8, 17, true);
                            if u_i_ce.get() == 2 {
                                var21 = device_config::SCREEN_HEIGHT.get();
                                let screen_width4: i32 = device_config::SCREEN_WIDTH.get();
                                game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, screen_width4, var21);
                            }
                            for var66 in 0..var19 {
                                let mut racer4: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
                                let mut var68: i32 = 0;
                                if var66 == var19 - 1 && PLAYER_RACER.get().race_position.get() >= var19 {
                                    racer4 = PLAYER_RACER.get();
                                    var68 = PLAYER_RACER.get().race_position.get() + 1;
                                } else {
                                    racer4 = RACERS.at(var66);
                                    var68 = var66 + 1;
                                }
                                let var69: i32 = 67 + var66 * 72;
                                let mut var70: i32 = racer4.k_i_aq.get();
                                if racer4.entity_kind.get() == 0 && var58 {
                                    var70 = racer4.character_type.get();
                                    u_aol_c.at(0).um_a_72(3);
                                    sprite = u_aol_c.at(0);
                                    graphics3 = game_engine::GRAPHICS.get();
                                    text6 = rt::string_value_of_1(var68);
                                    let var71: i32 = var69 + 10;
                                    let var72: i32 = var22;
                                    let text8: JStr = text6.clone();
                                    let g7: Graphics = graphics3.clone();
                                    sprite.um_a_166(g7.clone(), text8.clone(), var72, var71, 20, true);
                                } else {
                                    u_aol_c.at(0).um_a_72(0);
                                    sprite = u_aol_c.at(0);
                                    graphics3 = game_engine::GRAPHICS.get();
                                    text6 = rt::string_value_of_1(var68);
                                    let var75: i32 = var69 + 10;
                                    let var76: i32 = var22;
                                    let text9: JStr = text6.clone();
                                    let g8: Graphics = graphics3.clone();
                                    sprite.um_a_166(g8.clone(), text9.clone(), var76, var75, 20, true);
                                }
                                sprite = MENU_SPRITES.at(61);
                                graphics3 = game_engine::GRAPHICS.get();
                                let mut var79: i32 = var22 + var0 - (MENU_SPRITES.at(61).um_f_330(var70) >> 1);
                                let var80: i32 = var69 + 15 - (MENU_SPRITES.at(61).um_g_339(var70) >> 1);
                                let var81: i32 = var79;
                                let mut var82: i32 = var70;
                                let g9: Graphics = graphics3.clone();
                                sprite.um_a_163(g9.clone(), var82, var81, var80, 0, 0, 0);
                                if u_i_ce.get() == 2 {
                                    let var84: i32 = var22 + var0 + 45;
                                    let var85: i32 = var69 + 10;
                                    var82 = u_i_cd.get();
                                    let var86: i32 = var85;
                                    var68 = var84;
                                    game_engine::um_b_271(game_engine::GRAPHICS.get(), var68, var86, var82, 57);
                                }
                                u_ai_ac.put(var66, var69);
                                u_ai_ad.put(var66, var69);
                                sprite = u_aol_c.at(0);
                                graphics3 = game_engine::GRAPHICS.get();
                                text6 = JStr::concat(&[&u_ai_P.at(racer4.character_type.get()), &jstr("")]);
                                var79 = var22 + var0 + (MENU_SPRITES.at(61).um_f_330(var70) << 1);
                                let var87: i32 = var69 + 10;
                                let var88: i32 = var79;
                                let text10: JStr = text6.clone();
                                let g10: Graphics = graphics3.clone();
                                sprite.um_a_166(g10.clone(), text10.clone(), var88, var87, 24, true);
                                u_aol_c.at(2).um_a_72(0);
                                if u_ai_P.at(racer4.character_type.get()) > 1 {
                                    sprite = u_aol_c.at(2);
                                    graphics3 = game_engine::GRAPHICS.get();
                                    text6 = game_engine::um_b_244(64);
                                    var79 = var22 + var0 + (MENU_SPRITES.at(61).um_f_330(var70) << 1) + 20;
                                    let var91: i32 = var69 + 10 + 5;
                                    let var92: i32 = var79;
                                    let text11: JStr = text6.clone();
                                    let g11: Graphics = graphics3.clone();
                                    sprite.um_a_166(g11.clone(), text11.clone(), var92, var91, 20, true);
                                } else {
                                    sprite = u_aol_c.at(2);
                                    graphics3 = game_engine::GRAPHICS.get();
                                    text6 = game_engine::um_b_244(65);
                                    var79 = var22 + var0 + (MENU_SPRITES.at(61).um_f_330(var70) << 1) + 20;
                                    let var95: i32 = var69 + 10 + 5;
                                    let var96: i32 = var79;
                                    let text12: JStr = text6.clone();
                                    let g12: Graphics = graphics3.clone();
                                    sprite.um_a_166(g12.clone(), text12.clone(), var96, var95, 20, true);
                                }
                                let screen_height3: i32 = device_config::SCREEN_HEIGHT.get();
                                let screen_width5: i32 = device_config::SCREEN_WIDTH.get();
                                game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, screen_width5, screen_height3);
                            }
                        }
                        4 => {
                            u_aol_c.at(1).um_a_72(1);
                            sprite = u_aol_c.at(1);
                            let mut graphics4: Graphics = game_engine::GRAPHICS.get();
                            let mut text13: JStr = game_engine::um_b_244(63);
                            let var103: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                            let text14: JStr = text13.clone();
                            let g13: Graphics = graphics4.clone();
                            sprite.um_a_166(g13.clone(), text14.clone(), var103, 8, 17, true);
                            {
                                let mut var106: i32 = var19 - 1;
                                while var106 >= 0 {
                                    let mut var107: i32 = var106 + 1;
                                    let racer5: Ref<race_entity::RaceEntity> = um_d_302(u_ai_ab.at(var106));
                                    let var109: i32 = u_ai_ad.at(racer5.race_position.get());
                                    let mut var110: i32 = racer5.k_i_aq.get();
                                    if racer5.entity_kind.get() == 0 && !um_i_356() {
                                        var110 = racer5.character_type.get();
                                        u_aol_c.at(0).um_a_72(3);
                                        sprite = u_aol_c.at(0);
                                        graphics4 = game_engine::GRAPHICS.get();
                                        text13 = rt::string_value_of_1(var107);
                                        let var111: i32 = var109 + 10;
                                        let var112: i32 = var22;
                                        let text15: JStr = text13.clone();
                                        let g14: Graphics = graphics4.clone();
                                        sprite.um_a_166(g14.clone(), text15.clone(), var112, var111, 20, true);
                                    } else {
                                        u_aol_c.at(0).um_a_72(0);
                                        sprite = u_aol_c.at(0);
                                        graphics4 = game_engine::GRAPHICS.get();
                                        text13 = rt::string_value_of_1(var107);
                                        let var115: i32 = var109 + 10;
                                        let var116: i32 = var22;
                                        let text16: JStr = text13.clone();
                                        let g15: Graphics = graphics4.clone();
                                        sprite.um_a_166(g15.clone(), text16.clone(), var116, var115, 20, true);
                                    }
                                    sprite = MENU_SPRITES.at(61);
                                    graphics4 = game_engine::GRAPHICS.get();
                                    let mut var119: i32 = var22 + var0 - (MENU_SPRITES.at(61).um_f_330(var110) >> 1);
                                    let var120: i32 = var109 + 15 - (MENU_SPRITES.at(61).um_g_339(var110) >> 1);
                                    var107 = var119;
                                    let var121: i32 = var110;
                                    let g16: Graphics = graphics4.clone();
                                    sprite.um_a_163(g16.clone(), var121, var107, var120, 0, 0, 0);
                                    sprite = u_aol_c.at(0);
                                    graphics4 = game_engine::GRAPHICS.get();
                                    text13 = JStr::concat(&[&u_ai_P.at(u_ai_ab.at(var106)), &jstr("")]);
                                    var119 = var22 + var0 + (MENU_SPRITES.at(61).um_f_330(var110) << 1);
                                    let var123: i32 = var109 + 10;
                                    let var124: i32 = var119;
                                    let text17: JStr = text13.clone();
                                    let g17: Graphics = graphics4.clone();
                                    sprite.um_a_166(g17.clone(), text17.clone(), var124, var123, 24, true);
                                    u_aol_c.at(2).um_a_72(0);
                                    if u_ai_P.at(u_ai_ab.at(var106)) > 1 {
                                        sprite = u_aol_c.at(2);
                                        graphics4 = game_engine::GRAPHICS.get();
                                        text13 = game_engine::um_b_244(64);
                                        var119 = var22 + var0 + (MENU_SPRITES.at(61).um_f_330(var110) << 1) + 20;
                                        let var127: i32 = var109 + 10 + 5;
                                        let var128: i32 = var119;
                                        let text18: JStr = text13.clone();
                                        let g18: Graphics = graphics4.clone();
                                        sprite.um_a_166(g18.clone(), text18.clone(), var128, var127, 20, true);
                                    } else {
                                        sprite = u_aol_c.at(2);
                                        graphics4 = game_engine::GRAPHICS.get();
                                        text13 = game_engine::um_b_244(65);
                                        var119 = var22 + var0 + (MENU_SPRITES.at(61).um_f_330(var110) << 1) + 20;
                                        let var131: i32 = var109 + 10 + 5;
                                        let var132: i32 = var119;
                                        let text19: JStr = text13.clone();
                                        let g19: Graphics = graphics4.clone();
                                        sprite.um_a_166(g19.clone(), text19.clone(), var132, var131, 20, true);
                                    }
                                    var106 -= 1;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if um_i_356() && (u_z_K.get() || u_z_L.get()) {
                    u_aol_c.at(2).um_a_72(0);
                    sprite = u_aol_c.at(2);
                    let graphics5: Graphics = game_engine::GRAPHICS.get();
                    let text20: JStr = game_engine::um_b_244(50);
                    let var137: i32 = device_config::SCREEN_WIDTH.get() >> 1;
                    let var138: i32 = device_config::SCREEN_HEIGHT.get() - 10;
                    let var139: i32 = var137;
                    let text21: JStr = text20.clone();
                    let g20: Graphics = graphics5.clone();
                    sprite.um_a_166(g20.clone(), text21.clone(), var139, var138, 3, true);
                }
                return;
            }
            1 => {
                draw_time_result(u_ai_s.at(PLAYER_RACER.get().racer_id.get()));
                return;
            }
            4 => {
                let stop_and_go_time2: i32 = STOP_AND_GO_TIME.get();
                draw_time_result(STOP_AND_GO_TIME.get());
            }
            5 => {
                draw_score_result();
                return;
            }
            _ => {}
        }
    }
}

pub fn km_ai_371(var0: i32) {
    if var0 == 0 {
        um_c_285(0, -1);
        u_z_am.set(true);
    }
    if var0 == 1 {
        let just_released_key: i32 = game_engine::get_just_released_key();
        um_g_341(milli_to_fixed(game_engine::k_i_fe.get()));
        if just_released_key == 18 || km_C_10() {
            um_g_340(46);
        }
    }
    if var0 == 2 {
        game_engine::GRAPHICS.get().set_color(0);
        game_engine::GRAPHICS.get().fill_rect(0, 0, SCREEN_WIDTH.get(), SCREEN_HEIGHT.get());
        let text: JStr = game_engine::um_b_244(186);
        u_aol_c.at(2).um_a_72(1);
        let shorts: Arr<i16> = u_aol_c.at(2).um_a_149(text.clone(), 440);
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
        let var5: i32 = u_i_ct.get();
        let mut screen_center_x2: i32 = SCREEN_CENTER_X.get();
        let shorts2: Arr<i16> = shorts.clone();
        let mut text2: JStr = text.clone();
        let graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_167(graphics.clone(), text2.clone(), shorts2.clone(), screen_center_x2, var5, 0, -1, 3, -1);
        if um_i_356() {
            u_aol_c.at(2).um_a_72(0);
            sprite = u_aol_c.at(2);
            let graphics2: Graphics = game_engine::GRAPHICS.get();
            let text3: JStr = game_engine::um_b_244(22);
            let var12: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            screen_center_x2 = device_config::SCREEN_HEIGHT.get() - 30;
            let var13: i32 = var12;
            text2 = text3.clone();
            let g: Graphics = graphics2.clone();
            sprite.um_a_166(g.clone(), text2.clone(), var13, screen_center_x2, 3, true);
        }
    }
}

pub fn um_H_24(var0: i32) {
    if var0 == 0 {
        show_on_display_0();
        um_c_285(-1, -1);
        game_engine::map_key(false, 50, 1);
        game_engine::map_key(false, 52, 3);
        game_engine::map_key(false, 54, 4);
        game_engine::map_key(false, 56, 2);
        game_engine::map_key(false, 53, 5);
        u_z_as.set(false);
        save_game_data();
        in_game_promotion::um_a_147(game_engine::um_b_244(149), 0);
    }
    if var0 == 3 {
        game_engine::map_key(false, 50, 8);
        game_engine::map_key(false, 52, 10);
        game_engine::map_key(false, 54, 12);
        game_engine::map_key(false, 56, 14);
        game_engine::map_key(false, 53, 11);
    }
    if var0 == 1 {
        let mut var1: i32 = 0;
        match game_engine::get_just_released_key() {
            1 => {
                var1 = 21;
            }
            2 => {
                var1 = 32;
            }
            3 => {
                var1 = 23;
            }
            4 => {
                var1 = 24;
            }
            5 | 18 => {
                var1 = 25;
            }
            19 => {
                var1 = 26;
            }
            _ => {
                var1 = 0;
            }
        }
        if in_game_promotion::km_a_97(var1) {
            push_or_rewind_to_state(6);
        }
    }
    if var0 == 2 {
        if attempt(|| {
            in_game_promotion::um_a_160(game_engine::GRAPHICS.get());
        })
        .is_err()
        {}
    }
    if var0 == 4 {
        in_game_promotion::set_suspended(false);
    }
    if var0 == 5 {
        in_game_promotion::set_suspended(true);
    }
}

pub fn add_dynamic_road_object(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32) {
    if DYNAMIC_ROAD_OBJECTS.get().is_null() {
        DYNAMIC_ROAD_OBJECTS.set(Arr::<i32>::new(4));
    } else {
        DYNAMIC_ROAD_OBJECTS.set(grow_int_array(DYNAMIC_ROAD_OBJECTS.get(), 4));
    }
    let var5: i32 = DYNAMIC_ROAD_OBJECTS.len() - 4;
    let mut var6: i32 = 0;
    match var0 {
        2 => {
            var6 = race_effects::find_free_effect_slot();
            race_effects::EFFECT_POOL.at(var6).um_a_85(34, 0, 4200, 1);
            race_effects::EFFECT_POOL.at(var6).maybe_owner_id.set(var5);
        }
        3 => {
            var6 = race_effects::find_free_effect_slot();
            race_effects::EFFECT_POOL.at(var6).um_a_85(35, 0, 4200, 1);
            race_effects::EFFECT_POOL.at(var6).maybe_owner_id.set(var5);
        }
        4 => {
            var6 = race_effects::find_free_effect_slot();
            race_effects::EFFECT_POOL.at(var6).um_a_85(31, 8, 5000, 1);
            race_effects::EFFECT_POOL.at(var6).maybe_owner_id.set(var5);
        }
        5 => {
            var6 = race_effects::find_free_effect_slot();
            race_effects::EFFECT_POOL.at(var6).um_a_85(28, 0, 4200, 1);
            race_effects::EFFECT_POOL.at(var6).maybe_owner_id.set(var5);
        }
        _ => {
            var6 = 0;
        }
    }
    DYNAMIC_ROAD_OBJECTS.put(var5, (var0 & 255) << 24 | (var6 & 255) << 16 | var1 & 65535);
    DYNAMIC_ROAD_OBJECTS.put(var5 + 1, var2);
    DYNAMIC_ROAD_OBJECTS.put(var5 + 2, var3);
    DYNAMIC_ROAD_OBJECTS.put(var5 + 3, var4);
}

pub fn grow_int_array(ints: Arr<i32>, var1: i32) -> Arr<i32> {
    let mut ints2: Arr<i32> = Arr::<i32>::NULL;
    if ints.is_null() {
        ints2 = Arr::<i32>::new(var1);
    } else {
        let mut var3: i32 = 0;
        ints2 = Arr::<i32>::new({
            var3 = i32::max(0, ints.len() + var1);
            var3
        });
        var3 = i32::min(var3, ints.len());
        if attempt(|| {
            game_engine::um_a_141(ints.clone().into(), 0, ints2.clone().into(), 0, var3);
        })
        .is_err()
        {}
    }
    {
        let mut var5: i32 = ints2.len() - 1;
        while var5 >= ints2.len() - var1 {
            ints2.put(var5, -1);
            var5 -= 1;
        }
    }
    return ints2.clone();
}

pub fn remove_int_range(ints: Arr<i32>, var1: i32, var2: i32) -> Arr<i32> {
    if !ints.is_null() && var1 >= 0 && var1 < ints.len() && 4 <= ints.len() {
        let ints2: Arr<i32> = Arr::<i32>::new(i32::max(0, ints.len() - 4));
        for var4 in 0..var1 {
            ints2.put(var4, ints.at(var4));
        }
        for var5 in var1 + 4..ints.len() {
            ints2.put(var5 - 4, ints.at(var5));
        }
        return ints2.clone();
    } else {
        return Arr::<i32>::NULL;
    }
    unreachable!()
}

pub fn insert_int_descending(ints: Arr<i32>, var1: i32) {
    let mut var2: i32 = 0;
    for var3 in 0..ints.len() {
        if var1 > ints.at(var3) {
            var2 = var3;
            break;
        }
    }
    {
        let mut var4: i32 = ints.len() - 1;
        while var4 > var2 {
            ints.put(var4, ints.at(var4 - 1));
            var4 -= 1;
        }
    }
    ints.put(var2, var1);
}

pub fn get_left_lane_block_edge(mut var0: i32) -> i32 {
    let segment: i32 = var0;
    var0 = SEGMENT_ROAD_FLAGS.at(var0) as i32 & 1;
    return -ROAD_HALF_WIDTH.get() + var0 * LANE_WIDTH.get() - hd::verge(segment);
}

pub fn get_right_lane_block_edge(mut var0: i32) -> i32 {
    let segment: i32 = var0;
    var0 = SEGMENT_ROAD_FLAGS.at(var0) as i32 >> 1 & 1;
    return ROAD_HALF_WIDTH.get() - var0 * LANE_WIDTH.get() + hd::verge(segment);
}

pub fn um_a_212(
    ints: Arr<i32>,
    mut var1: i32,
    mut var2: i32,
    mut var3: i32,
    mut var4: i32,
    mut var5: i32,
    mut var6: i32,
    mut var7: i32,
    mut var8: i32,
    mut var9: i32,
) {
    if var1 < var2 && var3 <= var4 && var5 <= var6 {
        var7 = device_config::SCREEN_WIDTH.get();
        var8 = device_config::SCREEN_HEIGHT.get();
        if var2 > 0 && var1 < var8 {
            var9 = u_i_cu.get();
            let mut var10: i32 = u_i_cv.get();
            if var3 <= var4 && var5 <= var6 {
                let mut var11: i32 = 0;
                let mut var12: i32 = {
                    var11 = var2 - var1;
                    var11
                };
                let mut var13: i32 = 0;
                let var14: i32 = ({
                    var13 = var10 << device_config::FIXED_POINT_SHIFT;
                    var13
                }) / var12;
                let mut var15: i32 = 0;
                let mut var16: i32 = var5 - var3;
                let mut var17: i32 = var6 - var4;
                var16 = (var16 << device_config::FIXED_POINT_SHIFT) / var12;
                var17 = (var17 << device_config::FIXED_POINT_SHIFT) / var12;
                let mut var18: i32 = var3 << device_config::FIXED_POINT_SHIFT;
                let mut var19: i32 = var4 << device_config::FIXED_POINT_SHIFT;
                if var1 < 0 {
                    let var20: i32 = 0 - var1;
                    if ({
                        var11 = var12 - var20;
                        var11
                    }) <= 0
                    {
                        return;
                    }
                    if ({
                        var15 = 0 + var14 * var20;
                        var15
                    }) < 0
                        || var15 >= var13
                    {
                        return;
                    }
                    var18 += var16 * var20;
                    var19 += var17 * var20;
                    var3 = game_engine::fixed_to_int(var18);
                    var4 = game_engine::fixed_to_int(var19);
                    var1 = 0;
                }
                let mut var21: i32 = 0;
                if ({
                    var21 = game_engine::fixed_to_int(var15);
                    var21
                }) >= 0
                    && var21 < var10
                {
                    if var2 > var8 {
                        var10 = var2 - var8;
                        if ({
                            var11 -= var10;
                            var11
                        }) <= 0
                        {
                            return;
                        }
                        var5 = game_engine::fixed_to_int((var5 << device_config::FIXED_POINT_SHIFT) - var16 * var10);
                        var6 = game_engine::fixed_to_int((var6 << device_config::FIXED_POINT_SHIFT) - var17 * var10);
                        var2 = var8;
                    }
                    var10 = if var3 <= var5 { var3 } else { var5 };
                    var4 = if var4 >= var6 { var4 } else { var6 };
                    if var10 < var7 && var4 > 0 {
                        if var10 < 0 {
                            var10 = 0;
                        }
                        if var4 > var7 {
                            var4 = var7;
                        }
                        if ({
                            var7 = var4 - var10;
                            var7
                        }) > 0
                        {
                            var8 = game_engine::fixed_to_int(var18);
                            var12 = game_engine::fixed_to_int(var19);
                            let mut var22: i32 = 0;
                            let ints2: Arr<i32> = u_ai_r.get();
                            let var24: bool = var6 <= var10;
                            let var25: bool = var5 >= var4;
                            let var26: i32 = (game_engine::FIXED_ONE.get() << 1) / 3;
                            for var27 in var1..var2 {
                                if var8 >= var4 {
                                    if var25 {
                                        var11 -= var2 - var27;
                                        break;
                                    }
                                } else if var12 <= var10 {
                                    if var24 {
                                        var11 -= var2 - var27;
                                        break;
                                    }
                                } else if var8 < var12 {
                                    var5 = 0;
                                    let mut var28: i32 = var22;
                                    var13 = var21 * var9;
                                    let mut var29: i32 = if ({
                                        var3 = (var9 << device_config::FIXED_POINT_SHIFT) / (var12 - var8);
                                        var3
                                    }) < var26
                                    {
                                        1
                                    } else {
                                        0
                                    };
                                    if var8 != var10 {
                                        if var8 < var10 {
                                            var5 = 0 + var3 * (var10 - var8);
                                            var8 = var10;
                                        } else {
                                            var6 = var8 - var10;
                                            var28 += var6;
                                            arraycopy(&u_ai_x.get(), 0, &ints2, var22, var6);
                                        }
                                    }
                                    if var12 != var4 {
                                        if var12 > var4 {
                                            var12 = var4;
                                        } else {
                                            arraycopy(&u_ai_x.get(), 0, &ints2, var22 + var12 - var10, var4 - var12);
                                        }
                                    }
                                    if var29 != 0 {
                                        var29 = 0;
                                        let mut var30: i32 = ints.at(var13);
                                        while var8 < var12 {
                                            var6 = var5 >> device_config::FIXED_POINT_SHIFT;
                                            if var29 != var6 {
                                                var13 += var6 - var29;
                                                var30 = ints.at(var13);
                                                var29 = var6;
                                            }
                                            ints2.put(var28, var30);
                                            var28 += 1;
                                            var5 += var3;
                                            var8 += 1;
                                        }
                                    } else {
                                        while var8 < var12 {
                                            ints2.put(var28, ints.at(var13 + (var5 >> device_config::FIXED_POINT_SHIFT)));
                                            var28 += 1;
                                            var5 += var3;
                                            var8 += 1;
                                        }
                                    }
                                }
                                var22 += var7;
                                var18 += var16;
                                var19 += var17;
                                var15 += var14;
                                var8 = var18 >> device_config::FIXED_POINT_SHIFT;
                                var12 = var19 >> device_config::FIXED_POINT_SHIFT;
                                var21 = var15 >> device_config::FIXED_POINT_SHIFT;
                            }
                            if var11 > 0 {
                                um_a_171(game_engine::GRAPHICS.get(), ints2.clone(), 0, var7, var10, var1, var7, var11, true);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn um_b_274(param0: bool) {
    let mut var0: i32 = if param0 { 1 } else { 0 };
    var0 = next_segment(CAMERA_SEGMENT.get());
    let mut var1: i32 = 0;
    if SEGMENT_CURVE.at(var0) != 0 {
        var1 = CAMERA_LATERAL.get();
        var0 = var0;
        var0 = if SEGMENT_CURVE.at(var0) == 0 {
            1024
        } else {
            if SEGMENT_CURVE.at(var0) > 0 {
                1024 + game_engine::fixed_to_int((ROAD_HALF_WIDTH.get() + var1) * game_engine::tan(SEGMENT_CURVE.at(var0)))
            } else {
                1024 + game_engine::fixed_to_int((ROAD_HALF_WIDTH.get() - var1) * game_engine::tan(-SEGMENT_CURVE.at(var0)))
            }
        };
        var1 = (CAMERA_PROGRESS.get() << 10) / var0;
    } else {
        var1 = CAMERA_PROGRESS.get();
    }
    if CAMERA_YAW.get() + CAMERA_YAW_EXTRA.get() != 0 {
        var1 = game_engine::fixed_to_int(var1 * game_engine::cos(CAMERA_YAW.get() + CAMERA_YAW_EXTRA.get()));
        var0 = -(CAMERA_LATERAL.get()
            - game_engine::fixed_to_int(game_engine::tan(CAMERA_YAW.get() + CAMERA_YAW_EXTRA.get()) * var1));
    } else {
        var0 = -CAMERA_LATERAL.get();
    }
    var1 = -var1;
    let var2: i32 = CAMERA_YAW.get() + CAMERA_YAW_EXTRA.get();
    let mut var3: i32 = -APPLIED_CAMERA_HEIGHT.get();
    let mut var4: i32 = var1;
    let var5: i32 = var0;
    var1 = var2;
    var0 = CAMERA_SEGMENT.get();
    let mut var6: i32 = 0;
    let mut var7: i32 = 0;
    let mut var8: i32 = 0;
    let mut var9: i32 = var0;
    let mut var10: i32 = var1;
    let mut var11: i32 = SEGMENT_SLOPE.at(var0) - CAMERA_PITCH.get();
    let mut var12: i32 = var5;
    let mut var13: i32 = var4;
    let mut var14: i32 =
        game_engine::fixed_to_int(PLAYER_RACER.get().segment_progress.get() * game_engine::cos(var11 - game_engine::ANGLE_90));
    if PLAYER_RACER.get().segment_index.get() != CAMERA_SEGMENT.get() {
        var14 += game_engine::fixed_to_int(
            game_engine::cos(SEGMENT_SLOPE.at(CAMERA_SEGMENT.get()) - CAMERA_PITCH.get() - game_engine::ANGLE_90) << 10,
        );
    }
    let mut var15: i32 = var3 - (var14 + MAYBE_SMOOTHED_PLAYER_VALUE.get());
    let mut var16: i32 = 0;
    let mut var17: i32 = 0;
    var17 = 0;
    while var17 < 15 {
        k_as_l.put(var17, 0);
        k_ai_aQ.put(var17, var10);
        let var18: i32 = -game_engine::cos(var10 - game_engine::ANGLE_90);
        var16 = game_engine::cos(var11);
        var11 = game_engine::cos(var11 - game_engine::ANGLE_90);
        SLOT_SEGMENT_INDEX.put(var17, var9);
        SLOT_CAMERA_X.put(var17, var12);
        SLOT_CAMERA_DEPTH.put(var17, var13);
        MAYBE_SLOT_CAMERA_Y.put(var17, var15);
        SLOT_DIR_X.put(var17, var18);
        SLOT_DIR_Z.put(var17, var16);
        SLOT_DIR_Y.put(var17, var11);
        var3 = var12 - ROAD_HALF_WIDTH.get();
        var0 = var13;
        var1 = var15;
        var12 += convert_fixed_point_bits(var18, device_config::FIXED_POINT_SHIFT, 10);
        var13 += convert_fixed_point_bits(var16, device_config::FIXED_POINT_SHIFT, 10);
        var15 += convert_fixed_point_bits(var11, device_config::FIXED_POINT_SHIFT, 10);
        var6 = var12 - ROAD_HALF_WIDTH.get();
        var7 = var13;
        var8 = var15;
        let var19: i32 = var8;
        let var20: i32 = var7;
        let var21: i32 = var6;
        let mut var22: i32 = var1;
        let mut var23: i32 = var0;
        let mut var24: i32 = var3;
        let var25: i32 = var16;
        let var26: i32 = var13;
        let var27: i32 = var17;
        k_ai_aJ.put(var27, 0);
        k_ai_aA.put(var27, 0);
        if var20 >= 200 {
            if var23 < 200 {
                var24 += (var21 - var24) * (200 - var23) / (var20 - var23);
                var22 += (var19 - var22) * (200 - var23) / (var20 - var23);
                var23 = 200;
            }
            var1 = MAYBE_CAMERA_PRESET_PARAM.get();
            var0 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var23;
            let var28: i32 = MAYBE_CAMERA_PRESET.get() - game_engine::fixed_to_int(var22 * var0);
            let mut var29: i32 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var24 * var0);
            let mut var30: i32 = 0;
            if ({
                var30 = game_engine::fixed_to_int((ROAD_HALF_WIDTH.get() << 1) * var0);
                var30
            }) < 50
            {
                var29 += var30 - 50 >> 1;
                var30 = 50;
            } else if var30 > 3200 {
                let var31: i32 = var30 - 3200;
                var29 += (var31 >> 1) + var31 * CAMERA_LATERAL.get() / (ROAD_HALF_WIDTH.get() << 1);
                var30 = 3200;
            }
            k_ai_aH.put(var27, var29);
            k_ai_aI.put(var27, var28);
            k_ai_aJ.put(var27, var30);
        }
        if var20 >= 200 {
            if ({
                var23 = var26 - convert_fixed_point_bits(var25, device_config::FIXED_POINT_SHIFT, 10);
                var23
            }) < 10
            {
                var23 = 10;
            }
            let maybe_camera_preset_param2: i32 = MAYBE_CAMERA_PRESET_PARAM.get();
            k_ai_aE
                .get()
                .put(var27, i32::wrapping_abs((MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var23));
            if var23 < 200 {
                var23 = 200;
            }
            var0 = MAYBE_CAMERA_PRESET_PARAM.get();
            k_ai_aA.put(var27, (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var23);
        }
        var9 = next_segment(var9);
        var10 += SEGMENT_CURVE.at(var9);
        var11 = SEGMENT_SLOPE.at(var9) - CAMERA_PITCH.get();
        var17 += 1;
    }
    k_ai_aJ.put(var17, 0);
    k_ai_aA.put(var17, 0);
    if var7 >= 200 && var16 > 0 {
        var10 = MAYBE_CAMERA_PRESET_PARAM.get();
        let var33: i32 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var7;
        let var34: i32 = MAYBE_CAMERA_PRESET.get() - game_engine::fixed_to_int(var8 * var33);
        let mut var35: i32 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var6 * var33);
        var10 = game_engine::fixed_to_int((ROAD_HALF_WIDTH.get() << 1) * var33);
        SLOT_CAMERA_X.put(var17, var12);
        SLOT_CAMERA_DEPTH.put(var17, var13);
        MAYBE_SLOT_CAMERA_Y.put(var17, var15);
        if var10 < 50 {
            var35 += var10 - 50 >> 1;
            var10 = 50;
        }
        k_ai_aH.put(var17, var35);
        k_ai_aI.put(var17, var34);
        k_ai_aJ.put(var17, var10);
        k_ai_aA.put(var17, var33);
    }
    var0 = CAMERA_SEGMENT.get();
    var1 = CAMERA_SEGMENT.get();
    for var36 in 0..15 {
        if pre_inc(&mut var1) >= SEGMENT_COUNT.get() {
            var1 = 0;
        }
        for var37 in 0..4 {
            var3 = var37;
            var11 = var0;
            if u_ab_o.at(var11 * 3) as i32 & 1 << var3 != 0 && SEGMENT_ROADSIDE_IMAGE.at((var0 << 1) + 1) as i32 != 5 {
                var3 = var37 << 1;
                let mut var38: bool = true;
                let mut var39: i32 = u_as_l.at((var0 << 3) + var3 + 1) as i32;
                var9 = SLOT_CAMERA_X.at(var36)
                    + ((SLOT_CAMERA_X.at(var36 + 1) - SLOT_CAMERA_X.at(var36)) * var39 >> 10)
                    + u_as_l.at((var0 << 3) + var3) as i32;
                var10 = MAYBE_SLOT_CAMERA_Y.at(var36)
                    + ((MAYBE_SLOT_CAMERA_Y.at(var36 + 1) - MAYBE_SLOT_CAMERA_Y.at(var36)) * var39 >> 10);
                if ({
                    var39 = var39 + SLOT_CAMERA_DEPTH.at(var36);
                    var39
                }) < 200
                {
                    if ({
                        var6 = um_j_368(var0, var37);
                        var6
                    }) >= 0
                        && var36 < 14
                    {
                        var12 = var6 << 1;
                        var13 = SLOT_CAMERA_DEPTH.at(var36 + 1) + u_as_l.at((var1 << 3) + var12 + 1) as i32;
                        var15 = SLOT_CAMERA_X.at(var36 + 1)
                            + (SLOT_CAMERA_X.at(var36 + 2) - SLOT_CAMERA_X.at(var36 + 1))
                                * u_as_l.at((var1 << 3) + var12 + 1) as i32
                                / 1024
                            + u_as_l.at((var1 << 3) + var12) as i32;
                        var7 = MAYBE_SLOT_CAMERA_Y.at(var36 + 1)
                            + (MAYBE_SLOT_CAMERA_Y.at(var36 + 2) - MAYBE_SLOT_CAMERA_Y.at(var36 + 1))
                                * u_as_l.at((var1 << 3) + var12 + 1) as i32
                                / 1024;
                        var9 += (var15 - var9) * (200 - var39) / (var13 - var39);
                        var10 += (var7 - var10) * (200 - var39) / (var13 - var39);
                        var39 = 200;
                    } else {
                        var38 = false;
                    }
                }
                if var38 {
                    var16 = MAYBE_CAMERA_PRESET_PARAM.get();
                    var6 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var39;
                    u_ai_ay
                        .get()
                        .put((var36 << 3) + var3 + 1, MAYBE_CAMERA_PRESET.get() - game_engine::fixed_to_int(var10 * var6));
                    u_ai_ay.get().put((var36 << 3) + var3, SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var9 * var6));
                    u_ai_az.get().put((var36 << 2) + var37, game_engine::fixed_to_int(var6 * 16));
                } else {
                    u_ai_az.put((var36 << 2) + var37, 0);
                }
            } else {
                u_ai_az.put((var36 << 2) + var37, 0);
            }
        }
        var0 = var1;
    }
    let mut var40: i32 = 0;
    let mut var41: i32 = 0;
    let mut var42: i32 = 0;
    let mut var43: i32 = u_i_eR.get();
    if u_i_eR.get() < k_ai_aI.at(15) {
        var43 = k_ai_aI.at(15);
    }
    game_engine::GRAPHICS.get().set_color(hd::sky_color(k_ai_al.at(5)));
    game_engine::GRAPHICS.get().fill_rect(0, 0, device_config::SCREEN_WIDTH.get(), var43);
    hd::draw_sun(RACE_TRACK_INDEX.at(0) as i32, RACE_FRAME_COUNT.get());
    if u_i_eN.get() >= 0 {
        if ({
            var6 = MENU_SPRITES.at(u_i_eN.get()).um_a_62();
            var6
        }) > 2
        {
            if RACE_FRAME_COUNT.get() & 2 == 0 && u_i_ea.pre_inc() > var6 - 1 {
                u_i_ea.set(u_i_ea.get() - (var6 - 1));
            }
        } else if var6 > 1 {
            u_i_ea.set(1);
        }
        let var44: bool = RACE_FRAME_COUNT.get() & 2 == 0 && var6 == 2 || var6 > 2;
        var13 = u_i_eO.get();
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(u_i_eN.get());
        var3 = var43;
        var11 = u_i_eQ.get();
        var16 = var13;
        let graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), var16, var11, var3, 0, 0, 0);
        if var44 {
            sprite = MENU_SPRITES.at(u_i_eN.get());
            let var47: i32 = var43;
            var8 = u_i_eQ.get();
            var7 = u_i_ea.get();
            let graphics2: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics2.clone(), var7, var8, var47, 0, 0, 0);
        }
        if u_i_eQ.get() > 0 {
            sprite = MENU_SPRITES.at(u_i_eN.get());
            let mut var49: i32 = u_i_eQ.get() - u_i_eS.get();
            var14 = var43;
            let mut var50: i32 = var49;
            var13 = var13;
            let graphics3: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics3.clone(), var13, var50, var14, 0, 0, 0);
            if var44 {
                sprite = MENU_SPRITES.at(u_i_eN.get());
                var49 = u_i_eQ.get() - u_i_eS.get();
                let var52: i32 = var43;
                let var53: i32 = var49;
                var50 = u_i_ea.get();
                let graphics4: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics4.clone(), var50, var53, var52, 0, 0, 0);
            }
        } else if u_i_eQ.get() + u_i_eS.get() < device_config::SCREEN_WIDTH.get() {
            sprite = MENU_SPRITES.at(u_i_eN.get());
            let mut var55: i32 = u_i_eQ.get() + u_i_eS.get();
            let var56: i32 = var43;
            let var57: i32 = var55;
            let var58: i32 = var13;
            let graphics5: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics5.clone(), var58, var57, var56, 0, 0, 0);
            if var44 {
                sprite = MENU_SPRITES.at(u_i_eN.get());
                var55 = u_i_eQ.get() + u_i_eS.get();
                let var60: i32 = var43;
                let var61: i32 = var55;
                let var62: i32 = u_i_ea.get();
                let graphics6: Graphics = game_engine::GRAPHICS.get();
                sprite.um_a_163(graphics6.clone(), var62, var61, var60, 0, 0, 0);
            }
        }
    }
    if !u_image_a.get().is_null() {
        var6 = u_image_a.get().get_width();
        var12 = device_config::SCREEN_WIDTH.get() / var6;
        for var64 in 0..var12 {
            game_engine::GRAPHICS.get().draw_image(u_image_a.get(), var64 * var6, var43 - 20, 0);
        }
    }
    um_e_325(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get());
    var42 = 1;
    var42 = 0;
    let mut var65: i32 = 0;
    let mut var66: i32 = 0;
    let mut var67: i32 = 0;
    let mut var68: i32 = 0;
    let mut var69: i32 = 0;
    let mut var70: i32 = 0;
    let mut var71: i32 = 0;
    let mut var72: i32 = 0;
    k_i_dQ.set(u_i_ft.get());
    var41 = u_i_ft.get();
    var40 = u_i_fv.get() - u_i_fn.get();
    var4 = u_i_fr.get();
    var3 = var40 + var4;
    let mut var73: i32 = 0;
    let mut var74: i32 = 0;
    let var75: bool = !u_ab_u.get().is_null();
    {
        let mut var76: i32 = 14;
        while var76 >= 0 {
            let mut var77: bool = false;
            let mut var78: bool = false;
            let mut var79: i32 = 0;
            if k_ai_aJ.at(var76) != 0
                && k_ai_aJ.at(var76 + 1) != 0
                && i32::wrapping_abs({
                    var79 = k_ai_aQ.at(var76);
                    var79
                }) < u_i_cf
            {
                var17 = SLOT_SEGMENT_INDEX.at(var76);
                if var75 {
                    var73 = u_ab_u.at(var17) as i32;
                    var74 = u_ab_u.at((var17 + 1) % SEGMENT_COUNT.get()) as i32;
                }
                k_ai_aB.put(var76, var41);
                k_ai_aC.put(var76, var40);
                k_ai_aD.put(var76, var4);
                var43 = k_ai_aH.at(var76);
                var9 = k_ai_aI.at(var76);
                var10 = k_ai_aJ.at(var76);
                var11 = k_ai_aH.at(var76 + 1);
                var6 = k_ai_aI.at(var76 + 1);
                var12 = k_ai_aJ.at(var76 + 1);
                let mut var80: i32 = SEGMENT_ROAD_FLAGS.at(var17) as i32 & 1;
                let mut var81: i32 = SEGMENT_ROAD_FLAGS.at(var17) as i32 >> 1 & 1;
                if var80 <= 0 && var81 <= 0 {
                    var15 = var43;
                    var7 = var11;
                    var16 = var10;
                    var11 = var12;
                    k_ai_aF.put(var76, -ROAD_HALF_WIDTH.get());
                    k_ai_aG.put(var76, ROAD_HALF_WIDTH.get());
                } else if var80 + var81 >= LANE_DIVISIONS.get() as i32 {
                    var15 = var43 + (var10 >> 1);
                    var7 = var11 + (var12 >> 1);
                    var16 = 0;
                    var11 = 0;
                } else {
                    let var82: i32 = var10 / LANE_DIVISIONS.get() as i32;
                    var14 = var12 / LANE_DIVISIONS.get() as i32;
                    var8 = var82 * var80;
                    let var83: i32 = var14 * var80;
                    var15 = var43 + var8;
                    var16 = var10 - (var8 + var82 * var81);
                    var7 = var11 + var83;
                    var11 = var12 - (var83 + var14 * var81);
                    k_ai_aF.put(var76, -ROAD_HALF_WIDTH.get() + LANE_WIDTH.get() * var80);
                    k_ai_aG.put(var76, ROAD_HALF_WIDTH.get() - LANE_WIDTH.get() * var81);
                }
                if var80 != var66 || var81 != var67 {
                    var70 = 0;
                }
                var66 = var80;
                var67 = var81;
                if var9 >= u_i_fu.get() && var6 <= u_i_ft.get() {
                    let mut var84: i32 = 0;
                    if ({
                        var10 = SLOT_CAMERA_DEPTH.at(var76);
                        var10
                    }) > k_i_dI.get()
                    {
                        var84 = (var10 - k_i_dI.get() << 8) / (15360 - k_i_dI.get());
                    } else {
                        var84 = 0;
                    }
                    if var6 < u_i_fu.get() {
                        var6 = u_i_fu.get();
                    }
                    if k_ai_aD.at(var76) > 0 {
                        var42 = if var17 & 1 == 0 { 0 } else { 1 };
                        var65 = get_road_palette_value(2, var17, var42);
                        var42 = get_road_palette_value(1, var17, var42);
                        var65 = blend_colors(k_i_dG.get(), var65, var84);
                        var42 = blend_colors(k_i_dG.get(), var42, var84);
                        var80 = get_road_palette_value(2, var17, 2);
                        var12 = get_road_palette_value(1, var17, 2);
                        var80 = blend_colors(k_i_dG.get(), var80, var84);
                        var12 = blend_colors(k_i_dG.get(), var12, var84);
                        if k_ab_o.at(var17) as i32 & 192 == 64 {
                            var14 = k_ab_o.at(var17) as i32 & 15;
                            var8 = k_aai_E.at(var14).at(var17 & 1) & 0xffffff;
                            let mut var85: bool = false;
                            let mut var86: bool = false;
                            var43 = (var17 + 1) % SEGMENT_COUNT.get();
                            if k_ab_o.at(var43) as i32 & 192 != 64 {
                                var85 = true;
                                var86 = true;
                                var70 = 0;
                            } else if k_ab_j.at(k_ab_o.at(var43) as i32 & 15) as i32 & 1 == 0 && k_ab_j.at(var14) as i32 & 1 != 0
                            {
                                var85 = true;
                                var70 = 0;
                            } else if k_ab_j.at(k_ab_o.at(var43) as i32 & 15) as i32 & 2 == 0 && k_ab_j.at(var14) as i32 & 2 != 0
                            {
                                var86 = true;
                                var70 = 0;
                            }
                            if ({
                                var10 = k_aai_E.at(var14).at(var17 & 1);
                                var10
                            }) & 0xffffff
                                != 0xff00ff
                            {
                                var10 = blend_colors(k_i_dH.get(), var10, var84);
                            }
                            var84 = k_ai_aL.at(var14);
                            var81 = k_ai_aA.at(var76);
                            if var70 == 0 {
                                var71 = 0;
                                var72 = 0;
                                let var87: i32 = k_ab_j.at(var14) as i32;
                                var13 = k_ai_aA.at(var76 + 1);
                                let var88: i32 = game_engine::fixed_to_int(var84 * var13);
                                if var87 & 1 != 0 {
                                    var68 = var7 - var88;
                                    var71 = 1;
                                }
                                if var87 & 2 != 0 {
                                    var69 = var7 + var11 + var88;
                                    var72 = 1;
                                }
                                var70 = 1;
                            }
                            var84 = game_engine::fixed_to_int(var84 * var81);
                            var43 = 0;
                            if var8 != 0x123456 {
                                if var71 != 0 {
                                    let var89: i32 = var68;
                                    var68 = {
                                        var8 = var15 - var84;
                                        var8
                                    };
                                    let var90: i32 = var15 + 4;
                                    let var91: i32 = var7 + 4;
                                    let var92: i32 = var12;
                                    let var93: bool = var85;
                                    let var94: i32 = var10;
                                    let var95: i32 = var42;
                                    let var96: i32 = var40;
                                    let var97: i32 = var6;
                                    let var98: i32 = var9;
                                    let var99: i32 = var91;
                                    let var100: i32 = var90;
                                    let mut var101: i32 = var89;
                                    let mut var102: i32 = var8;
                                    let mut var103: i32 = var98;
                                    let mut var104: i32 = 0;
                                    let mut var105: i32 = 0;
                                    let mut var106: i32 = 0;
                                    if var101 > var102 {
                                        if var102 < var96 {
                                            var103 = var97 + (var98 - var97) * (var96 - var101) / (var102 - var101) + 1;
                                            var102 = var96;
                                        }
                                        var103 -= 1;
                                        var104 = var102;
                                        var106 = var103;
                                        var105 = var101;
                                    } else {
                                        if var101 < var96 {
                                            var101 = var96;
                                        }
                                        var104 = var101;
                                        var106 = var97;
                                        var105 = var102;
                                    }
                                    let mut var107: i32 = 0;
                                    if ({
                                        var107 = i32::max(var100, var99);
                                        var107
                                    }) > var96
                                    {
                                        if var105 > var96 {
                                            if var93 {
                                                game_engine::GRAPHICS.get().set_color(var92);
                                                let var108: i32 = var101;
                                                fill_rect_clipped(0, var97, i32::max(var102, var108), u_i_ft.get() - var97);
                                            }
                                            if var102 > var101 {
                                                game_engine::GRAPHICS.get().set_color(var94);
                                                um_a_90(var105, var103, var101, var97, var104, var103);
                                                fill_rect_clipped(var104, var103, var105 - var104, u_i_ft.get() - var103);
                                            }
                                            game_engine::GRAPHICS.get().set_color(var95);
                                            um_a_90(var105, var103, var101, var97, var102, var106);
                                            if var103 != var98 {
                                                fill_rect_clipped(var104, var103, var105 - var104, var98 - var103);
                                            }
                                        }
                                        game_engine::GRAPHICS.get().set_color(var95);
                                        if var107 > var105 {
                                            fill_rect_clipped(var105, var97, var107 - var105, var98 - var97);
                                        }
                                    }
                                    var77 = true;
                                    let var109: i32 = var7;
                                    var43 = i32::max(var15, var109);
                                }
                                if var72 != 0 {
                                    let var110: i32 = var69;
                                    var69 = {
                                        var8 = var15 + var16 + var84;
                                        var8
                                    };
                                    let var111: i32 = var15 + var16 - 4;
                                    let var112: i32 = var7 + var11 - 4;
                                    let var113: i32 = var80;
                                    let var114: bool = var86;
                                    let var115: i32 = var10;
                                    let var116: i32 = var65;
                                    let var117: i32 = var3;
                                    let var118: i32 = var43;
                                    let var119: i32 = var6;
                                    let var120: i32 = var9;
                                    let var121: i32 = var112;
                                    let var122: i32 = var111;
                                    let mut var123: i32 = var110;
                                    let mut var124: i32 = var8;
                                    let mut var125: i32 = var120;
                                    let mut var126: i32 = 0;
                                    let mut var127: i32 = 0;
                                    let mut var128: i32 = 0;
                                    if var123 < var124 {
                                        if var124 > var117 {
                                            var125 = var119 + (var120 - var119) * (var117 - var123) / (var124 - var123) + 1;
                                            var124 = var117;
                                        }
                                        var125 -= 1;
                                        var126 = var124;
                                        var127 = var123;
                                        var128 = var125;
                                    } else {
                                        if var123 > var117 {
                                            var123 = var117;
                                        }
                                        var126 = var123;
                                        var127 = var124;
                                        var128 = var119;
                                    }
                                    let mut var129: i32 = 0;
                                    if ({
                                        var129 = i32::min(var122, var121);
                                        var129
                                    }) < var117
                                    {
                                        if var127 < var117 {
                                            if var114 {
                                                game_engine::GRAPHICS.get().set_color(var113);
                                                let var130: i32 = var123;
                                                let var131: i32 = i32::min(var124, var130);
                                                let var132: i32 = var123;
                                                fill_rect_clipped(
                                                    var131,
                                                    var119,
                                                    u_i_fr.get() - i32::min(var124, var132),
                                                    u_i_ft.get() - var119,
                                                );
                                            }
                                            if var124 < var123 {
                                                game_engine::GRAPHICS.get().set_color(var115);
                                                um_a_90(var127, var125, var123, var119, var126, var125);
                                                fill_rect_clipped(var127, var125, var126 - var127, u_i_ft.get() - var125);
                                            }
                                            game_engine::GRAPHICS.get().set_color(var116);
                                            um_a_90(var127, var125, var123, var119, var124, var128);
                                            if var125 != var120 {
                                                fill_rect_clipped(var123, var125, var126 - var127, var120 - var125);
                                            }
                                        }
                                        game_engine::GRAPHICS.get().set_color(var116);
                                        if var129 < var127 {
                                            if var129 < var118 {
                                                var129 = var118;
                                            }
                                            fill_rect_clipped(var129, var119, var127 - var129, var120 - var119);
                                        }
                                    }
                                    var78 = true;
                                }
                            } else {
                                if var71 != 0 {
                                    var77 = true;
                                }
                                if var72 != 0 {
                                    var78 = true;
                                }
                            }
                        }
                        let mut var133: i32 = var74;
                        let mut var134: i32 = var73;
                        let var135: i32 = var65;
                        let var136: i32 = var42;
                        let var137: i32 = var3;
                        let var138: i32 = var40;
                        let var139: i32 = var6;
                        let var140: i32 = var9;
                        let var141: i32 = var11;
                        let var142: i32 = var16;
                        let mut var143: i32 = var7;
                        let mut var144: i32 = var15;
                        let var145: bool = var78;
                        let var146: bool = var77;
                        let ground_hill_falling: bool = is_ground_hill_falling(var134);
                        let ground_hill_falling2: bool = is_ground_hill_falling(var133);
                        var134 = (var134 & 127) << 1;
                        var133 = (var133 & 127) << 1;
                        let var149: bool = var134 != 0 && !ground_hill_falling;
                        let var150: bool = var133 != 0 && !ground_hill_falling2;
                        if !var146 {
                            let var151: i32 = i32::min(i32::max(var144, var143) + 4, var137);
                            if var138 < var151 {
                                let var152: i32 = var136;
                                game_engine::GRAPHICS.get().set_color(var136);
                                if !ground_hill_falling && !ground_hill_falling2 {
                                    fill_rect_clipped(var138, var139, var151 - var138, var140 - var139);
                                } else if var134 != 0 && var144 > var138 {
                                    let var153: i32 =
                                        var140 - game_engine::fixed_to_int(game_engine::tan(var134) * (var144 - var138 + 4));
                                    if var140 >= u_i_ft.get() && var153 < u_i_ft.get() {
                                        let var154: i32 = u_i_fH.get();
                                        game_engine::GRAPHICS.get().set_color(var154);
                                        um_a_90(var138, var153, var138, var140, var144, var140);
                                    }
                                    game_engine::GRAPHICS.get().set_color(var152);
                                    um_a_90(var138, var153, var144, var140, var143, var139);
                                    if var133 != 0 {
                                        let mut var155: i32 = 0;
                                        if ({
                                            var155 = var139
                                                - game_engine::fixed_to_int(game_engine::tan(var133) * (var143 - var138 + 4));
                                            var155
                                        }) < var153
                                        {
                                            um_a_90(var138, var153, var143, var139, var138, var155);
                                        }
                                    } else if var139 < var153 {
                                        um_a_90(var138, var139, var138, var153, var143, var139);
                                    }
                                } else {
                                    fill_rect_clipped(var138, var139, var151 - var138, var140 - var139);
                                    if var133 != 0 {
                                        let var156: i32 =
                                            var139 - game_engine::fixed_to_int(game_engine::tan(var133) * (var143 - var138 + 4));
                                        um_a_90(var138, var156, var138, var139, var143, var139);
                                    }
                                }
                            }
                        }
                        if !var145 {
                            var144 += var142;
                            var143 += var141;
                            let var157: i32 = i32::max(i32::min(var144, var143) - 4, var138);
                            if var137 > var157 {
                                let var158: i32 = var135;
                                game_engine::GRAPHICS.get().set_color(var135);
                                if !var149 && !var150 {
                                    fill_rect_clipped(var157, var139, var137 - var157, var140 - var139);
                                } else if var134 != 0 && var144 < var137 {
                                    let var159: i32 =
                                        var140 - game_engine::fixed_to_int(game_engine::tan(var134) * (var137 - var144 + 4));
                                    game_engine::GRAPHICS.get().set_color(var158);
                                    if var140 >= u_i_ft.get() && var159 < u_i_ft.get() {
                                        let var160: i32 = u_i_fI.get();
                                        game_engine::GRAPHICS.get().set_color(var160);
                                        um_a_90(var144, var140, var137, var140, var137, var159);
                                    }
                                    um_a_90(var144, var140, var137, var159, var143, var139);
                                    if var133 != 0 {
                                        let mut var161: i32 = 0;
                                        if var137 > var143
                                            && ({
                                                var161 = var139
                                                    - game_engine::fixed_to_int(game_engine::tan(var133) * (var137 - var143 + 4));
                                                var161
                                            }) < var159
                                        {
                                            um_a_90(var143, var139, var137, var159, var137, var161);
                                        }
                                    } else if var139 < var159 {
                                        um_a_90(var143, var139, var137, var159, var137, var139);
                                    }
                                } else {
                                    fill_rect_clipped(var157, var139, var137 - var157, var140 - var139);
                                    if var133 != 0 && var137 > var143 {
                                        let var162: i32 =
                                            var139 - game_engine::fixed_to_int(game_engine::tan(var133) * (var137 - var143 + 4));
                                        um_a_90(var137, var162, var143, var139, var137, var139);
                                    }
                                }
                            }
                        }
                    }
                }
                if var9 >= u_i_ft.get() {
                    if var75 && u_ab_u.at(var17) as i32 != 0 {
                        u_i_fH.set(var42);
                        u_i_fI.set(var65);
                    } else {
                        u_i_fH.set(0xff00ff);
                        u_i_fI.set(0xff00ff);
                    }
                }
                if var76 + 1 < 15 {
                    var17 = SLOT_SEGMENT_INDEX.at(var76 + 1);
                }
                if k_ab_o.at(var17) as i32 & 32 != 0 {
                    var70 = 0;
                }
            }
            var76 -= 1;
        }
    }
    k_ai_aC.put(15, var40);
    k_ai_aD.put(15, var4);
    var42 = CAMERA_SEGMENT.get() - 1;
    let ints: Arr<i32> = u_ai_aC.get();
    let ints2: Arr<i32> = u_ai_r.get();
    var10 = u_i_dT.get();
    var43 = u_i_dU.get();
    let mut var165: i32 = uifc_j::u_i_a.get();
    let mut var166: i32 = 240;
    u_i_dP.set(240);
    u_i_dQ.set(var165);
    u_i_dR.set(var43);
    u_i_dS.set(var10);
    u_ai_aA.set(ints2.clone());
    var10 = ints2.len();
    var14 = 0;
    let ints3: Arr<i32> = ints2.clone();
    while var14 + u_i_bv.get() <= var10 {
        arraycopy(&u_ai_x.get(), 0, &ints3, var14, u_i_bv.get());
        var14 += u_i_bv.get();
    }
    if var14 < var10 {
        arraycopy(&u_ai_x.get(), 0, &ints3, var14, var10 - var14);
    }
    u_ai_aB.set(ints.clone());
    u_z_ab.set(false);
    for var168 in 0..15 {
        if pre_inc(&mut var42) >= SEGMENT_COUNT.get() {
            var42 = 0;
        }
        for var169 in 0..4 {
            if u_ai_az.at((var168 << 2) + var169) != 0
                && ({
                    var17 = um_j_368(var42, var169);
                    var17
                }) >= 0
                && u_ai_az.at((var168 + 1 << 2) + var17) != 0
            {
                var41 = var169 << 1;
                var43 = u_ai_ay.at((var168 << 3) + var41 + 1);
                var9 = u_ai_ay.at((var168 << 3) + var41) - u_ai_az.at((var168 << 2) + var169);
                var10 = u_ai_ay.at((var168 << 3) + var41) + u_ai_az.at((var168 << 2) + var169);
                var11 = var17 << 1;
                var6 = u_ai_ay.at((var168 + 1 << 3) + var11) - u_ai_az.at((var168 + 1 << 2) + var17);
                var12 = u_ai_ay.at((var168 + 1 << 3) + var11) + u_ai_az.at((var168 + 1 << 2) + var17);
                if ({
                    var13 = u_ai_ay.at((var168 + 1 << 3) + var11 + 1);
                    var13
                }) < var43
                    && var43 > 0
                    && (var10 > 0 || var12 > 0)
                    && var13 < device_config::SCREEN_HEIGHT.get()
                    && (var9 < device_config::SCREEN_WIDTH.get() || var6 < device_config::SCREEN_HEIGHT.get())
                {
                    let var170: i32 = var13 - k_ai_aI.at(15);
                    let var171: i32 = var43 - k_ai_aI.at(15);
                    let var172: i32 = 4;
                    var13 = var171;
                    let var173: i32 = var10;
                    var10 = var9;
                    var43 = var170;
                    var165 = var12;
                    var166 = var6;
                    var14 = var13 - var43;
                    let var174: i32 = 4096;
                    let var175: i32 = (({
                        var41 = var10 - var166;
                        var41
                    }) << device_config::FIXED_POINT_SHIFT)
                        / var14;
                    let var176: i32 = (({
                        var41 = var173 - var165;
                        var41
                    }) << device_config::FIXED_POINT_SHIFT)
                        / var14;
                    if var43 < 0 {
                        var166 = game_engine::fixed_to_int((var166 << device_config::FIXED_POINT_SHIFT) - var175 * var43);
                        var165 = game_engine::fixed_to_int((var165 << device_config::FIXED_POINT_SHIFT) - var176 * var43);
                        var43 = 0;
                    }
                    if var13 > u_i_dQ.get() {
                        var13 = u_i_dQ.get();
                    }
                    var67 = 0;
                    var66 = 0;
                    var69 = var166 << device_config::FIXED_POINT_SHIFT;
                    var70 = var165 << device_config::FIXED_POINT_SHIFT;
                    let mut var177: i32 = var43;
                    let mut var178: i32 = var43 * u_i_dP.get();
                    while var177 < var13 {
                        var71 = game_engine::fixed_to_int(var69);
                        var72 = game_engine::fixed_to_int(var70);
                        if var71 <= var72 && var72 >= 0 && var71 <= u_i_dP.get() - 1 {
                            u_z_ab.set(true);
                            let mut var179: i32 = 0;
                            var68 = ({
                                var179 = var67 * u_i_dR.get();
                                var179
                            }) << device_config::FIXED_POINT_SHIFT;
                            let mut var180: i32 = 0;
                            var73 = (({
                                var180 = u_i_dR.get() - 1;
                                var180
                            }) << device_config::FIXED_POINT_SHIFT)
                                / (var72 - var71);
                            if var71 < 0 {
                                var68 -= var71 * var73;
                                var71 = 0;
                            }
                            if var72 >= u_i_dP.get() {
                                var72 = u_i_dP.get() - 1;
                            }
                            while var71 < var72 {
                                var74 = game_engine::fixed_to_int(var68);
                                u_ai_aA.put(var178 + var71, u_ai_aB.at(var74));
                                var68 += var73;
                                var71 += 1;
                            }
                        }
                        var69 += var175;
                        var70 += var176;
                        var178 += u_i_dP.get();
                        if ({
                            var67 = game_engine::fixed_to_int({
                                var66 += var174;
                                var66
                            });
                            var67
                        }) >= u_i_dS.get()
                        {
                            var66 = ({
                                var67 -= u_i_dS.get();
                                var67
                            }) << device_config::FIXED_POINT_SHIFT;
                        }
                        var177 += 1;
                    }
                }
            }
        }
    }
    if u_z_ab.get() {
        let var181: i32 = k_ai_aI.at(15);
        var6 = u_i_dQ.get();
        var41 = u_i_dP.get();
        var42 = var181;
        var11 = u_i_dP.get();
        let ints4: Arr<i32> = u_ai_aA.get();
        let graphics7: Graphics = game_engine::GRAPHICS.get();
        game_engine::um_a_172(game_engine::GRAPHICS.get(), ints4.clone(), 0, var11, 0, var42, var41, var6, true, true, 0);
        u_z_ab.set(false);
    }
    {
        let mut var184: i32 = 0;
        while var184 < RACERS.len() {
            project_race_entity(RACERS.at(var184), true);
            var184 += 1;
        }
    }
    {
        let mut var185: i32 = 0;
        while var185 < ITEM_PROJECTILES.len() {
            if ITEM_PROJECTILES.at(var185).is_active.get() {
                project_race_entity(ITEM_PROJECTILES.at(var185), true);
            }
            var185 += 1;
        }
    }
    if u_i_dO.get() == 1 {
        um_ar_234();
    }
    um_c_296(false);
    race_effects::um_h_346();
    race_effects::draw_popups();
    draw_speed_lines();
}

pub fn next_segment(mut var0: i32) -> i32 {
    if pre_inc(&mut var0) >= SEGMENT_COUNT.get() {
        var0 = 0;
    }
    return var0;
}

pub fn previous_segment(mut var0: i32) -> i32 {
    if pre_dec(&mut var0) < 0 {
        var0 = SEGMENT_COUNT.get() - 1;
    }
    return var0;
}

pub fn um_f_330(var0: i32) -> i32 {
    return MAYBE_BRANCH_TABLE_A.at(2);
}

pub fn um_g_339(var0: i32) -> i32 {
    return MAYBE_BRANCH_TABLE_A.at(3);
}

pub fn um_h_348(var0: i32) -> i32 {
    return MAYBE_BRANCH_TABLE_B.at(0);
}

pub fn um_i_357(var0: i32) -> i32 {
    return MAYBE_BRANCH_TABLE_B.at(1);
}

pub fn project_race_entity(racer: Ref<race_entity::RaceEntity>, param1: bool) {
    let mut var1: i32 = if param1 { 1 } else { 0 };
    racer.visible_slot.set(-1);
    if racer.is_active.get() {
        var1 = if var1 != 0 { 0 } else { 16 };
        let mut var2: i32 = -1;
        for var3 in var1..var1 + 15 {
            if racer.segment_index.get() == SLOT_SEGMENT_INDEX.at(var3) {
                var2 = var3;
                break;
            }
        }
        if var2 >= 0 {
            racer.visible_slot.set(var2);
            if (var2 < var1 + 15 - 1 || var2 == var1 + 15 - 1 && racer.segment_progress.get() < CAMERA_PROGRESS.get())
                && racer.project_to_screen(var2)
            {
                let var4: i32 = k_as_l.at(var2) as i32;
                let var5: Arr<Ref<race_entity::RaceEntity>> = k_aaos_a.at(var2);
                let mut var6: i32 = 0;
                if var4 < var5.len() {
                    while var6 < var4 && var5.at(var6).segment_progress.get() >= racer.segment_progress.get() {
                        var6 += 1;
                    }
                    {
                        let mut var7: i32 = var4;
                        while var7 > var6 {
                            var5.put(var7, var5.at(var7 - 1));
                            var7 -= 1;
                        }
                    }
                    var5.put(var6, racer.clone());
                    k_as_l.inc_at(var2);
                }
            }
        }
    }
}

pub fn um_f_334(var0: i32, var1: i32) {
    let var2: i32 = var0 - u_i_fn.get();
    let var3: i32 = var1 - u_i_fo.get();
    let var4: i32 = var2;
    game_engine::GRAPHICS.get().translate(var4, var3);
    u_i_fn.set(var0);
    u_i_fo.set(var1);
}

pub fn um_e_325(mut var0: i32, mut var1: i32, var2: i32, var3: i32) {
    let var4: i32 = 0 - u_i_fn.get();
    var1 -= u_i_fo.get();
    var0 = var4;
    game_engine::um_b_271(game_engine::GRAPHICS.get(), var0, var1, var2, var3);
}

pub fn fill_rect_clipped(mut var0: i32, mut var1: i32, mut var2: i32, mut var3: i32) {
    let mut var4: i32 = 0;
    let var5: i32 = ({
        var4 = game_engine::um_a_159(game_engine::GRAPHICS.get());
        var4
    }) + game_engine::um_c_293(game_engine::GRAPHICS.get());
    let mut var6: i32 = 0;
    let var7: i32 = ({
        var6 = game_engine::um_b_269(game_engine::GRAPHICS.get());
        var6
    }) + game_engine::um_d_313(game_engine::GRAPHICS.get());
    if var0 < var5 && var0 + var2 >= var4 && var1 < var7 && var1 + var3 >= var6 {
        if var0 < var4 {
            var4 -= var0;
            var0 += var4;
            var2 -= var4;
        }
        if var0 + var2 >= var5 {
            var4 = var0 + var2 - var5;
            var2 -= var4;
        }
        if var1 < var6 {
            var4 = var6 - var1;
            var1 += var4;
            var3 -= var4;
        }
        if var1 + var3 >= var7 {
            var4 = var1 + var3 - var7;
            var3 -= var4;
        }
        var3 = var3;
        var2 = var2;
        var1 = var1;
        var0 = var0;
        game_engine::um_c_295(game_engine::GRAPHICS.get(), var0, var1, var2, var3);
    }
}

pub fn blend_colors(var0: i32, var1: i32, var2: i32) -> i32 {
    let mut var3: i32 = 0xff0000;
    let mut var4: i32 = -16777216;
    if var2 <= 0 {
        return var1;
    }
    if var2 >= 256 {
        return var0;
    }
    let var5: i32 = 256 - var2;
    while var3 > 0 {
        var4 |= (var0 & var3) * var2 + (var1 & var3) * var5 >> 8 & var3;
        var3 >>= 8;
    }
    return var4;
}

pub fn um_a_65() -> Arr<i32> {
    if u_aai_h.get().is_null() {
        u_aai_h.set(Arr::fill(1, || Arr::<i32>::new(1024)));
    }
    return u_aai_h.at(0);
}

pub fn um_a_171(g: Graphics, mut ints: Arr<i32>, var2: i32, var3: i32, var4: i32, var5: i32, var6: i32, var7: i32, param8: bool) {
    let mut var8: i32 = if param8 { 1 } else { 0 };
    if ({
        var8 = var6 * var7;
        var8
    }) <= 1024
    {
        let ints2: Arr<i32> = um_a_65();
        for var10 in 0..var8 {
            ints2.put(var10, ints.at(var10));
        }
        ints = ints2.clone();
        game_engine::um_a_172(g.clone(), ints.clone(), 0, var3, var4, var5, var6, var7, true, true, 0);
    } else {
        let var11: i32 = 1024 / var6;
        let mut var12: i32 = 0;
        let ints3: Arr<i32> = um_a_65();
        {
            let mut var14: i32 = 0;
            while var14 < var7 {
                if ({
                    var8 = var7 - var14;
                    var8
                }) > var11
                {
                    var8 = var11;
                }
                for var15 in 0..var8 * var6 {
                    ints3.put(var15, ints.at(var12 + var15));
                }
                var12 += var8 * var6;
                let var16: i32 = var5 + var14;
                let var17: i32 = var8;
                let var18: i32 = var16;
                let ints4: Arr<i32> = ints3.clone();
                game_engine::um_a_172(g.clone(), ints4.clone(), 0, var3, var4, var18, var6, var17, true, true, 0);
                var14 += var11;
            }
        }
    }
}

pub fn draw_speed_lines() {
    if PLAYER_RACER.get().boost_timer.get() > 0 {
        let var0: i32 = u_i_fr.get() - 2;
        let mut var1: i32 = u_i_fs.get() - 2;
        let mut var2: i32 = var0;
        let mut var3: i32 = 1;
        let mut var4: i32 = 1;
        let var5: i32 = 1 - u_i_fn.get();
        var3 -= u_i_fo.get();
        var4 = var5;
        game_engine::um_a_162(game_engine::GRAPHICS.get(), var4, var3, var2, var1);
        for var6 in 0..10 {
            let mut var7: i32 = 0;
            if ({
                var7 = if var6 % 2 == 1 { 1 } else { 0 };
                var7
            }) == 0
                || PLAYER_RACER.get().drift_direction.get() != 0
            {
                var2 = game_engine::cos(u_aai_i.at(var6).at(0) - game_engine::ANGLE_90) << 4;
                var1 = game_engine::cos(u_aai_i.at(var6).at(0)) << 4;
                let var8: i32 = (60 + u_aai_i.at(var6).at(1)) / 10;
                if u_aai_i.at(var6).at(0) >= 624 && u_aai_i.at(var6).at(0) <= 1416 {
                    var7 = if PLAYER_RACER.get().drift_direction.get() != 0 && var7 != 0 { 0xff7200 } else { 0xd0ccc8 };
                    game_engine::GRAPHICS.get().set_color(var7);
                } else {
                    var7 = if PLAYER_RACER.get().drift_direction.get() != 0 && var7 != 0 { 0xff5400 } else { 0xffffff };
                    game_engine::GRAPHICS.get().set_color(var7);
                }
                game_engine::um_c_289(
                    race_hud_layout::k_i_h.get() + game_engine::fixed_to_int(var2 * 20),
                    race_hud_layout::k_i_i.get() + game_engine::fixed_to_int(var1 * 20),
                    race_hud_layout::k_i_h.get() - u_i_cg.get() + game_engine::fixed_to_int(var2 * var8),
                    race_hud_layout::k_i_i.get() + game_engine::fixed_to_int(var1 * var8),
                );
            }
        }
        um_e_325(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get());
    }
}

pub fn randomize_speed_lines() {
    for var0 in 0..10 {
        u_aai_i.at(var0).put(0, game_engine::random_range(0, game_engine::ANGLE_FULL_CIRCLE));
        u_aai_i.at(var0).put(1, game_engine::random_range(0, 50));
    }
}

pub fn um_c_296(var0: bool) {
    let mut image: Image = Image::NULL;
    if u_i_Y.get() > 0 && u_i_Y.assign(u_i_Y.get() - FRAME_DELTA_FIXED.get()) < 0 {
        u_i_Y.set(0);
    }
    u_z_a.set(false);
    u_i_cg.set((SLOT_CAMERA_X.at(3) - SLOT_CAMERA_X.at(0)) / 10);
    {
        let mut var1: i32 = 12;
        while var1 >= 0 {
            {
                let mut var2: i32 = 0;
                while var2 <= (if var0 { 16 } else { 0 }) {
                    let var3: i32 = var1 + var2;
                    let var4: i32 = SLOT_SEGMENT_INDEX.at(var3);
                    um_e_325(0, 0, device_config::SCREEN_WIDTH.get(), k_ai_aB.at(var3));
                    let mut var5: i32 = 0;
                    if (var2 == 0 || SLOT_SEGMENT_INDEX.at(var3) != SLOT_SEGMENT_INDEX.at(var3 - var2))
                        && i32::wrapping_abs({
                            var5 = k_ai_aQ.at(var3);
                            var5
                        }) < u_i_cf
                    {
                        {
                            let mut var6: i32 = 0;
                            while var6 < OBJECT_SLOTS_PER_SEGMENT.get() {
                                let mut var7: i32 = 0;
                                if ({
                                    var7 = k_as_n.at(var4 * OBJECT_SLOTS_PER_SEGMENT.get() + var6) as i32;
                                    var7
                                }) != 0
                                    && var3 <= var2 + 15
                                    && var7 & 61440 == 4096
                                    && var7 & 768 != 0
                                {
                                    draw_scenery_object_if_visible(var7, var3, 0);
                                }
                                var6 += 1;
                            }
                        }
                    }
                    var2 += 16;
                }
            }
            var1 -= 1;
        }
    }
    let mut var8: i32 = 1;
    k_i_dQ.set(u_i_ft.get());
    let mut var9: i32 = u_i_ft.get();
    let mut var10: i32 = u_i_fv.get() - u_i_fn.get();
    var8 = u_i_fr.get();
    for var11 in 0..15 {
        let mut var12: i32 = 0;
        if k_ai_aJ.at(var11) != 0
            && k_ai_aJ.at(var11 + 1) != 0
            && i32::wrapping_abs({
                var12 = k_ai_aQ.at(var11);
                var12
            }) < u_i_cf
        {
            let mut var13: i32 = SLOT_SEGMENT_INDEX.at(var11);
            k_ai_aB.put(var11, var9);
            k_ai_aC.put(var11, var10);
            k_ai_aD.put(var11, var8);
            let mut var14: i32 = k_ai_aH.at(var11);
            let var15: i32 = k_ai_aI.at(var11);
            let mut var16: i32 = k_ai_aJ.at(var11);
            let var17: i32 = k_ai_aH.at(var11 + 1);
            let mut var18: i32 = k_ai_aI.at(var11 + 1);
            let mut var19: i32 = k_ai_aJ.at(var11 + 1);
            let var20: i32 = SEGMENT_ROAD_FLAGS.at(var13) as i32 & 1;
            let var21: i32 = SEGMENT_ROAD_FLAGS.at(var13) as i32 >> 1 & 1;
            if var15 >= u_i_fu.get() && var18 <= u_i_ft.get() {
                if var15 < var18 {
                    if var15 < var9 {
                        var9 = var15 + 1;
                    }
                    k_ai_aB.put(var11, var9);
                } else if var15 >= var18 {
                    let mut var22: i32 = var15;
                    if var15 >= k_i_dQ.get() {
                        var22 = k_i_dQ.get() - 1;
                    } else if var22 >= u_i_ft.get() {
                        var22 = u_i_ft.get() - 1;
                    }
                    if var18 < u_i_fu.get() {
                        var18 = u_i_fu.get();
                    }
                    if var22 >= var18 && k_ai_aD.at(var11) > 0 {
                        var12 = (var17 - var14 << 16) / (var18 - var15 - 1);
                        let var23: i32 = (var19 - var16 << 16) / (var18 - var15 - 1);
                        var14 = (var14 << 16) + (var22 - var15) * var12;
                        var16 = (var16 << 16) + (var22 - var15) * var23;
                        if var20 + var21 >= LANE_DIVISIONS.get() as i32 {
                            k_i_dQ.set(var18);
                        } else {
                            if SEGMENT_ROADSIDE_IMAGE.at((var13 << 1) + 1) as i32 != 6 {
                                let images: Arr<Image> = k_aaimage_a.at(SEGMENT_ROADSIDE_IMAGE.at(var13 << 1) as i32);
                                while var22 >= var18 {
                                    var19 = 0;
                                    let mut var25: i32 = 0;
                                    let mut var26: i32 = 0;
                                    loop {
                                        var25 = {
                                            var13 = var16 >> 16;
                                            var13
                                        };
                                        var13 >>= 1;
                                        var13 -= 50;
                                        if ({
                                            var13 = (var13 >> 3) + post_inc(&mut var19);
                                            var13
                                        }) >= images.len() - 1
                                        {
                                            var13 = images.len() - 1;
                                            var26 = ({
                                                image = images.at(var13);
                                                image.clone()
                                            })
                                            .get_width()
                                                << 1;
                                            break;
                                        }
                                        if var13 < 0 {
                                            var13 = 0;
                                        }
                                        if !(({
                                            var26 = ({
                                                image = images.at(var13);
                                                image.clone()
                                            })
                                            .get_width()
                                                << 1;
                                            var26
                                        }) < var25)
                                        {
                                            break;
                                        }
                                    }
                                    var26 -= var25;
                                    var19 = var14 >> 16;
                                    let mut var28: i32 = var26 >> 1;
                                    var26 = k_as_k.at(var13) as i32 * var20;
                                    var19 += var26;
                                    let mut var29: i32 = 0;
                                    var25 = ({
                                        var29 = var25 - var26;
                                        var29
                                    }) - var21 * k_as_k.at(var13) as i32;
                                    if ({
                                        var26 = var19 - k_ai_aC.at(var11);
                                        var26
                                    }) < 0
                                    {
                                        var25 += var26;
                                        var28 -= var26;
                                        var19 = k_ai_aC.at(var11);
                                    }
                                    if ({
                                        var26 = k_ai_aC.at(var11) + k_ai_aD.at(var11) - (var19 + var25);
                                        var26
                                    }) < 0
                                    {
                                        var25 += var26;
                                    }
                                    if var25 > 0 {
                                        var26 = var25;
                                        if var28 + var26 > image.get_width() {
                                            var26 = image.get_width() - var28;
                                        }
                                        if var19 + var26 > 0 {
                                            game_engine::GRAPHICS.get().set_clip(var19, var22, var26, 1);
                                            game_engine::GRAPHICS.get().draw_image(image.clone(), var19 - var28, var22, 0);
                                            game_engine::GRAPHICS.get().set_clip(
                                                0,
                                                0,
                                                device_config::SCREEN_WIDTH.get(),
                                                device_config::SCREEN_HEIGHT.get(),
                                            );
                                        }
                                        if var19 + var26 < device_config::SCREEN_WIDTH.get() {
                                            var13 = var25 - var26;
                                            game_engine::draw_region(
                                                image.clone(),
                                                image.get_width() - var13,
                                                0,
                                                var13,
                                                1,
                                                2,
                                                var19 + var26,
                                                var22,
                                                20,
                                            );
                                        }
                                    }
                                    var22 -= 1;
                                    var14 -= var12;
                                    var16 -= var23;
                                }
                            } else {
                                game_engine::GRAPHICS.get().set_color(0x3d2d47);
                                game_engine::GRAPHICS.get().fill_rect(-10, var18, SCREEN_WIDTH.get() + 20, var15 - var18);
                            }
                            k_i_dQ.set(var22 + 1);
                        }
                    }
                }
            }
        }
    }
    k_ai_aC.put(15, var10);
    k_ai_aD.put(15, var8);
    {
        let mut var30: i32 = 12;
        while var30 >= 0 {
            {
                let mut var31: i32 = 0;
                while var31 <= (if var0 { 16 } else { 0 }) {
                    let var32: i32 = var30 + var31;
                    let mut var33: i32 = 0;
                    if (var31 == 0 || SLOT_SEGMENT_INDEX.at(var32) != SLOT_SEGMENT_INDEX.at(var32 - var31))
                        && i32::wrapping_abs({
                            var33 = k_ai_aQ.at(var32);
                            var33
                        }) < u_i_cf
                    {
                        um_e_325(0, 0, device_config::SCREEN_WIDTH.get(), k_ai_aB.at(var32));
                        var33 = SLOT_SEGMENT_INDEX.at(var32);
                        var8 = SLOT_CAMERA_DEPTH.at(var32);
                        if var33 == 0 && var8 > 200 {
                            var8 = 0xffffff;
                            draw_start_line_row(3, var32, var8);
                            draw_start_line_row(2, var32, var8);
                            draw_start_line_row(1, var32, var8);
                            draw_start_line_row(0, var32, var8);
                        }
                        {
                            let mut var34: i32 = 0;
                            while var34 < OBJECT_SLOTS_PER_SEGMENT.get() {
                                let mut var35: i32 = 0;
                                if ({
                                    var35 = k_as_n.at(var33 * OBJECT_SLOTS_PER_SEGMENT.get() + var34) as i32;
                                    var35
                                }) != 0
                                    && var32 <= var31 + 15
                                {
                                    if var35 & 61440 == 20480 {
                                        draw_scenery_object_if_visible(7, var32, -2560 + ((var35 & 15) << 9));
                                    } else if var35 & 61440 == 28672 {
                                        draw_scenery_object_if_visible(8, var32, -1536 + ((var35 & 15) << 9));
                                    } else if var35 & 61440 != 16384 && var35 & 61440 != 40960 {
                                        if var35 & 61440 == 4096 {
                                            let var36: bool = var35 & 255 == u_i_U.get();
                                            let var37: bool = var35 & 2048 != 0;
                                            if var35 & 255 > 3 && !var36 {
                                                if var35 & 768 == 0 {
                                                    draw_scenery_object_if_visible(var35, var32, 0);
                                                }
                                            } else if SELECTED_EVENT_CATEGORY.get() == 0
                                                && var36
                                                && var36
                                                && k_ai_aP.at(var33) != 1
                                            {
                                                if var37 {
                                                    if u_i_T.get() > ROAD_HALF_WIDTH.get() - LANE_WIDTH.get()
                                                        || u_i_T.get() < -ROAD_HALF_WIDTH.get() + LANE_WIDTH.get()
                                                    {
                                                        u_i_T.set(if u_i_dM.assign(-u_i_dM.get()) > 0 {
                                                            -ROAD_HALF_WIDTH.get() + LANE_WIDTH.get()
                                                        } else {
                                                            ROAD_HALF_WIDTH.get() - LANE_WIDTH.get()
                                                        });
                                                    }
                                                    let ints: Arr<i32> =
                                                        race_effects::project_to_screen(var32, u_i_T.get(), 0, 0);
                                                    var35 = if u_i_dM.get() > 0 { 1 } else { 0 };
                                                    if !ints.is_null() && !MOVING_HAZARD_ANIMATOR.get().is_null() {
                                                        MOVING_HAZARD_ANIMATOR.get().um_b_254(
                                                            ints.at(0),
                                                            ints.at(1),
                                                            i32::min(ints.at(2), 4096),
                                                            var35,
                                                        );
                                                    }
                                                    if GAME_STATE.get() == 42 {
                                                        u_i_T.set(u_i_T.get() + u_i_dM.get());
                                                    }
                                                } else {
                                                    if u_i_S.get() > ROAD_HALF_WIDTH.get() - LANE_WIDTH.get()
                                                        || u_i_S.get() < -ROAD_HALF_WIDTH.get() + LANE_WIDTH.get()
                                                    {
                                                        u_i_S.set(if u_i_dL.assign(-u_i_dL.get()) > 0 {
                                                            -ROAD_HALF_WIDTH.get() + LANE_WIDTH.get()
                                                        } else {
                                                            ROAD_HALF_WIDTH.get() - LANE_WIDTH.get()
                                                        });
                                                    }
                                                    let ints2: Arr<i32> =
                                                        race_effects::project_to_screen(var32, u_i_S.get(), 0, 0);
                                                    var35 = if u_i_dL.get() > 0 { 1 } else { 0 };
                                                    if !ints2.is_null() && !MOVING_HAZARD_ANIMATOR.get().is_null() {
                                                        MOVING_HAZARD_ANIMATOR.get().um_b_254(
                                                            ints2.at(0),
                                                            ints2.at(1),
                                                            i32::min(ints2.at(2), 4096),
                                                            var35,
                                                        );
                                                    }
                                                    if GAME_STATE.get() == 42 {
                                                        u_i_S.set(u_i_S.get() + u_i_dL.get());
                                                    }
                                                }
                                            }
                                        } else if var35 & 61440 == 8192 {
                                            var9 = var32;
                                            let var40: i32 = var35;
                                            var10 = (var35 & 3840) >> 8;
                                            let mut var41: i32 = 0;
                                            if RACE_VARIANT_INDEX.at(var41) as i32 == var10 {
                                                var35 = var40 & 255;
                                                var41 = 0;
                                                let ints3: Arr<Arr<i32>> = EVENT_EXTRA_INTS.at(RACE_TRACK_INDEX.at(var41) as i32);
                                                var41 = 0;
                                                let mut var43: i32 = 0;
                                                var41 = (({
                                                    var43 = ints3.at(RACE_VARIANT_INDEX.at(var41) as i32).at(var35);
                                                    var43
                                                }) & 28672)
                                                    >> 12;
                                                let mut var44: i32 = var43 & 256;
                                                let var45: bool = var43 & 32768 != 0;
                                                if (var41 == PLAYER_RACER.get().lap.get()
                                                    || var45
                                                    || var41 == PLAYER_RACER.get().lap.get() + 1
                                                        && PLAYER_RACER.get().segment_index.get() + 15
                                                            >= SEGMENT_COUNT.get() + SLOT_SEGMENT_INDEX.at(var9))
                                                    && (var44 != 0 && u_i_dO.get() == 2 || var44 == 0)
                                                {
                                                    let var46: i32 = var43 & 3072;
                                                    if var43 & -16777216 == -16777216 {
                                                        let mut var47: i32 = 0;
                                                        'sw17: {
                                                            'case17_5: {
                                                                'case17_4: {
                                                                    'case17_3: {
                                                                        'case17_2: {
                                                                            'case17_1: {
                                                                                'case17_0: {
                                                                                    match ({
                                                                                        var47 = var43 & 255;
                                                                                        var47
                                                                                    }) {
                                                                                        1 => break 'case17_0,
                                                                                        2 | 10 => break 'case17_1,
                                                                                        3 | 11 => break 'case17_2,
                                                                                        7 => break 'case17_4,
                                                                                        8 => break 'case17_5,
                                                                                        _ => break 'case17_3,
                                                                                    }
                                                                                }
                                                                                if SELECTED_EVENT_CATEGORY.get() != 6
                                                                                    || TUTORIAL_STEP.get() == 4
                                                                                {
                                                                                    let var48: i32 = var43;
                                                                                    var35 = var9;
                                                                                    var10 = (var48 & 0xf0000) >> 16;
                                                                                    var9 = -1536 + (var10 << 9);
                                                                                    let mut ints4: Arr<i32> = Arr::<i32>::NULL;
                                                                                    if !({
                                                                                        ints4 = race_effects::project_to_screen(
                                                                                            var35, var9, 0, 0,
                                                                                        );
                                                                                        ints4.clone()
                                                                                    })
                                                                                    .is_null()
                                                                                        && !race_effects::k_ob_a.get().is_null()
                                                                                        && k_ab_m.at(SLOT_SEGMENT_INDEX.at(var35))
                                                                                            as i32
                                                                                            & 1 << var10
                                                                                            == 0
                                                                                    {
                                                                                        if u_ai_d.at(var10) != -99999 {
                                                                                            u_ai_d.put(var10, var9);
                                                                                        }
                                                                                        u_z_a.set(true);
                                                                                        race_effects::k_ob_a.get().um_b_254(
                                                                                            ints4.at(0),
                                                                                            ints4.at(1),
                                                                                            i32::min(ints4.at(2), 4096),
                                                                                            0,
                                                                                        );
                                                                                    }
                                                                                }
                                                                                break 'sw17;
                                                                            }
                                                                            if if var47 == 10 {
                                                                                SELECTED_EVENT_CATEGORY.get() != 6
                                                                                    || TUTORIAL_STEP.get() >= 8
                                                                            } else {
                                                                                SELECTED_EVENT_CATEGORY.get() != 6
                                                                                    || TUTORIAL_STEP.get() >= 7
                                                                            } {
                                                                                let var50: bool = var47 == 10;
                                                                                let var51: i32 = var43;
                                                                                var35 = var9;
                                                                                var9 = (var51 & 0xf0000) >> 16;
                                                                                var44 = -1536 + (var9 << 9);
                                                                                let mut ints5: Arr<i32> = Arr::<i32>::NULL;
                                                                                if !({
                                                                                    ints5 = race_effects::project_to_screen(
                                                                                        var35, var44, 0, 0,
                                                                                    );
                                                                                    ints5.clone()
                                                                                })
                                                                                .is_null()
                                                                                    && !race_effects::SHARED_ANIMATOR_B
                                                                                        .get()
                                                                                        .is_null()
                                                                                    && !race_effects::SHARED_ALPHA_ANIMATOR_B
                                                                                        .get()
                                                                                        .is_null()
                                                                                    && k_ab_n.at(SLOT_SEGMENT_INDEX.at(var35))
                                                                                        as i32
                                                                                        & 1 << var9
                                                                                        == 0
                                                                                {
                                                                                    if var50 {
                                                                                        race_effects::SHARED_ALPHA_ANIMATOR_B
                                                                                            .get()
                                                                                            .um_b_254(
                                                                                                ints5.at(0),
                                                                                                ints5.at(1),
                                                                                                i32::min(ints5.at(2), 4096),
                                                                                                0,
                                                                                            );
                                                                                    } else {
                                                                                        race_effects::SHARED_ANIMATOR_B
                                                                                            .get()
                                                                                            .um_b_254(
                                                                                                ints5.at(0),
                                                                                                ints5.at(1),
                                                                                                i32::min(ints5.at(2), 4096),
                                                                                                0,
                                                                                            );
                                                                                    }
                                                                                }
                                                                            }
                                                                            break 'sw17;
                                                                        }
                                                                        if SELECTED_EVENT_CATEGORY.get() != 6 {
                                                                            let var53: i32 = LANE_WIDTH.get() >> 1;
                                                                            let var54: i32 = (var43 & 0xf0000) >> 16;
                                                                            draw_boost_pad(
                                                                                var53 + var54 * LANE_WIDTH.get()
                                                                                    - ROAD_HALF_WIDTH.get(),
                                                                                var9,
                                                                                var47 == 11,
                                                                            );
                                                                        }
                                                                    }
                                                                    break 'sw17;
                                                                }
                                                                if SELECTED_EVENT_CATEGORY.get() != 6 || TUTORIAL_STEP.get() >= 8
                                                                {
                                                                    draw_scenery_object_if_visible(
                                                                        7,
                                                                        var9,
                                                                        -2560 + ((var43 & 0xf0000) >> 16 << 9),
                                                                    );
                                                                }
                                                                break 'sw17;
                                                            }
                                                            draw_scenery_object_if_visible(
                                                                8,
                                                                var9,
                                                                -1536 + ((var43 & 0xf0000) >> 16 << 9),
                                                            );
                                                        }
                                                    } else if var43 & 255 > 3 {
                                                        um_h_353(var43, var9, 0, var46);
                                                    }
                                                }
                                            }
                                        }
                                    } else if SELECTED_EVENT_CATEGORY.get() != 6 {
                                        var9 = LANE_WIDTH.get() >> 1;
                                        var10 = var35 & 15;
                                        draw_boost_pad(
                                            var9 + var10 * LANE_WIDTH.get() - ROAD_HALF_WIDTH.get(),
                                            var32,
                                            var35 & 61440 == 40960,
                                        );
                                    }
                                }
                                var34 += 1;
                            }
                        }
                        if !DYNAMIC_ROAD_OBJECTS.get().is_null() {
                            {
                                let mut var55: i32 = 0;
                                while var55 < DYNAMIC_ROAD_OBJECTS.len() {
                                    var9 = DYNAMIC_ROAD_OBJECTS.at(var55) & 65535;
                                    var10 = (DYNAMIC_ROAD_OBJECTS.at(var55) as u32 >> 24) as i32;
                                    let var56: i32 = DYNAMIC_ROAD_OBJECTS.at(var55) >> 16 & 255;
                                    let mut ints6: Arr<i32> = Arr::<i32>::NULL;
                                    if var9 == var33
                                        && !({
                                            ints6 = race_effects::project_to_screen(
                                                var32,
                                                DYNAMIC_ROAD_OBJECTS.at(var55 + 1),
                                                DYNAMIC_ROAD_OBJECTS.at(var55 + 2),
                                                DYNAMIC_ROAD_OBJECTS.at(var55 + 3),
                                            );
                                            ints6.clone()
                                        })
                                        .is_null()
                                    {
                                        match var10 {
                                            2 | 3 | 4 | 5 => {
                                                race_effects::um_a_89(
                                                    var56,
                                                    ints6.at(0),
                                                    ints6.at(1),
                                                    i32::min(ints6.at(2) << 1, 4096),
                                                    1,
                                                );
                                            }
                                            _ => {}
                                        }
                                    }
                                    var55 += 4;
                                }
                            }
                        }
                    }
                    var31 += 16;
                }
            }
            {
                let mut var58: i32 = 0;
                while var58 <= (if var0 { 16 } else { 0 }) {
                    let var59: i32 = var30 + var58;
                    um_e_325(0, 0, device_config::SCREEN_WIDTH.get(), k_ai_aB.at(var59));
                    let mut var60: i32 = 0;
                    if (var58 == 0 || SLOT_SEGMENT_INDEX.at(var59) != SLOT_SEGMENT_INDEX.at(var59 - var58))
                        && i32::wrapping_abs({
                            var60 = k_ai_aQ.at(var59);
                            var60
                        }) < u_i_cf
                        && var59 <= var58 + 15
                    {
                        let var61: Arr<Ref<race_entity::RaceEntity>> = k_aaos_a.at(var59);
                        let var62: i32 = k_as_l.at(var59) as i32;
                        for var63 in 0..var62 {
                            var61.at(var63).um_a_63();
                        }
                    }
                    var58 += 16;
                }
            }
            var30 -= 1;
        }
    }
    um_e_325(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get());
}

pub fn draw_start_line_row(var0: i32, var1: i32, mut var2: i32) {
    let mut var3: i32 = LANE_DIVISIONS.get() as i32 >> 1;
    let mut var4: i32 = SEGMENT_ROAD_FLAGS.at(var1) as i32 & 1;
    let mut var5: i32 = SEGMENT_ROAD_FLAGS.at(var1) as i32 >> 1 & 1;
    let var6: i32 = (ROAD_HALF_WIDTH.get() << 1) / LANE_DIVISIONS.get() as i32;
    var4 = SLOT_CAMERA_X.at(var1) + (var3 - var4) * -var6;
    var3 = SLOT_CAMERA_X.at(var1) + (var3 - var5) * var6;
    if ({
        var5 = game_engine::fixed_to_int((SLOT_DIR_Z.at(var1) << 7) * var0) + SLOT_CAMERA_DEPTH.at(var1);
        var5
    }) == 0
    {
        var5 = 1;
    }
    let mut maybe_camera_preset_param2: i32 = MAYBE_CAMERA_PRESET_PARAM.get();
    maybe_camera_preset_param2 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var5;
    let mut var8: i32 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var4 * maybe_camera_preset_param2);
    let mut var9: i32 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var3 * maybe_camera_preset_param2);
    var5 = MAYBE_CAMERA_PRESET.get() - game_engine::fixed_to_int(MAYBE_SLOT_CAMERA_Y.at(var1) * maybe_camera_preset_param2);
    let mut var10: i32 = 0;
    if ({
        var10 = game_engine::fixed_to_int((SLOT_DIR_Z.at(var1) << 7) * (var0 + 1)) + SLOT_CAMERA_DEPTH.at(var1);
        var10
    }) == 0
    {
        var10 = 1;
    }
    let mut maybe_camera_preset_param3: i32 = MAYBE_CAMERA_PRESET_PARAM.get();
    maybe_camera_preset_param3 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var10;
    let mut var12: i32 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var4 * maybe_camera_preset_param3);
    let mut var13: i32 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var3 * maybe_camera_preset_param3);
    var10 = MAYBE_CAMERA_PRESET.get() - game_engine::fixed_to_int(MAYBE_SLOT_CAMERA_Y.at(var1) * maybe_camera_preset_param3);
    var2 = var2;
    game_engine::GRAPHICS.get().set_color(var2);
    um_a_90(var8, var5, var12, var10, var13, var10);
    um_a_90(var8, var5, var13, var10, var9, var5);
    var2 = 0xff0000;
    game_engine::GRAPHICS.get().set_color(var2);
    while var4 <= SLOT_CAMERA_X.at(var1) {
        var3 -= var6 >> 1;
        var2 = if var0 & 1 == 0 { 0 } else { var6 >> 1 };
        if (SLOT_CAMERA_X.at(var1) - var4) % var6 == var2 {
            var8 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var4 * maybe_camera_preset_param2);
            var9 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int((var4 + (var6 >> 1)) * maybe_camera_preset_param2);
            var12 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var4 * maybe_camera_preset_param3);
            var13 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int((var4 + (var6 >> 1)) * maybe_camera_preset_param3);
            um_a_90(var8, var5, var12, var10, var13, var10);
            um_a_90(var8, var5, var13, var10, var9, var5);
            var8 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var3 * maybe_camera_preset_param2);
            var9 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int((var3 - (var6 >> 1)) * maybe_camera_preset_param2);
            var12 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int(var3 * maybe_camera_preset_param3);
            var13 = SCREEN_CENTER_X.get() + game_engine::fixed_to_int((var3 - (var6 >> 1)) * maybe_camera_preset_param3);
            um_a_90(var8, var5, var12, var10, var13, var10);
            um_a_90(var8, var5, var13, var10, var9, var5);
        }
        var4 += var6 >> 1;
    }
}

pub fn load_driver_stats() {
    if u_aai_j.get().is_null() {
        let mut var0: i32 = 0;
        u_aai_j.set(Arr::fill(
            {
                var0 = um_h_345();
                var0
            },
            || Arr::<i32>::new(24),
        ));
        u_aaai_c.set(Arr::fill(var0, || Arr::<Arr<i32>>::new(2)));
        match attempt(|| {
            game_engine::um_a_144(jstr("/3"));
            for var1 in 0..var0 {
                game_engine::um_w_425(var1);
                u_aai_j.at(var1).put(1, game_engine::read_byte() & 255);
                u_aai_j.at(var1).put(2, game_engine::read_byte() & 255);
                u_aai_j.at(var1).put(3, game_engine::read_byte() & 255);
                u_aai_j.at(var1).put(4, game_engine::read_byte() & 255);
                u_aai_j.at(var1).put(5, game_engine::read_short_le());
                u_aai_j.at(var1).put(6, game_engine::read_short_le());
                u_aai_j.at(var1).put(0, kmh_to_fixed_meters_per_second(game_engine::read_short_le()));
                let mut var2: i32 = game_engine::read_byte() & 255;
                u_aaai_c.at(var1).put(0, Arr::<i32>::new(var2 + 1));
                u_aaai_c.at(var1).at(0).put(0, 0);
                for var3 in 0..var2 {
                    u_aaai_c.at(var1).at(0).put(var3 + 1, kmh_to_fixed_meters_per_second(game_engine::read_short_le()));
                }
                var2 = game_engine::read_byte() & 255;
                u_aaai_c.at(var1).put(1, Arr::<i32>::new(var2 + 1));
                u_aaai_c.at(var1).at(1).put(0, 0);
                for var4 in 0..var2 {
                    u_aaai_c.at(var1).at(1).put(var4 + 1, milli_to_fixed(game_engine::read_short_le()));
                }
                u_aai_j.at(var1).put(7, game_engine::read_short_le() << device_config::FIXED_POINT_SHIFT);
                let ints: Arr<i32> = u_aai_j.at(var1);
                let var6: i32 = game_engine::read_short_le();
                let var7: i32 = 8;
                ints.put(8, convert_fixed_point_bits(var6, 8, device_config::FIXED_POINT_SHIFT));
                u_aai_j.at(var1).put(9, (game_engine::read_byte() & 255) * game_engine::ANGLE_FULL_CIRCLE / 360);
                u_aai_j.at(var1).put(10, game_engine::read_short_le());
                u_aai_j.at(var1).put(11, game_engine::read_byte() & 255);
                for var8 in 0..11 {
                    u_aai_j.at(var1).put(var8 + 12, game_engine::read_byte() & 255);
                }
                u_aai_j.at(var1).put(23, (game_engine::read_byte() & 255) * 10);
            }
            game_engine::close_pack_stream();
            return Some(());
        }) {
            Ok(Some(v_)) => return,
            Ok(None) => {}
            Err(_) => {}
        }
    }
}

pub fn apply_driver_stats(var0: i32, racer: Ref<race_entity::RaceEntity>) {
    if u_aai_j.get().is_null() {
        load_driver_stats();
    }
    let mut var2: i32 = u_aaai_c.at(var0).at(0).len();
    racer.gear_top_speeds.set(Arr::<i32>::new(var2));
    for var3 in 0..var2 {
        racer.gear_top_speeds.put(var3, u_aaai_c.at(var0).at(0).at(var3));
    }
    racer.maybe_boost_speed_limit.set(racer.get_top_speed() + racer.get_top_speed() / 10);
    var2 = u_aaai_c.at(var0).at(1).len();
    racer.gear_accel_resistance.set(Arr::<i32>::new(var2));
    for var4 in 0..var2 {
        racer.gear_accel_resistance.put(var4, u_aaai_c.at(var0).at(1).at(var4));
        if racer.gear_accel_resistance.at(var4) == 0 {
            racer.gear_accel_resistance.put(var4, 5000);
        }
    }
    racer.base_deceleration.set(u_aai_j.at(var0).at(7));
    racer.base_steering_rate.set(u_aai_j.at(var0).at(9));
    racer.mass.set(u_aai_j.at(var0).at(10));
    racer.drift_min_speed.set(racer_tuning::DRIFT_MIN_SPEED.get());
    racer.hitbox_widths.set(Arr::<i32>::new(12));
    for var5 in 0..12 {
        racer.hitbox_widths.put(var5, u_aai_j.at(var0).at(var5 + 12));
    }
    racer.um_a_89(0, 0, 0, 0, 0);
}

pub fn get_driver_sprite_id(var0: i32) -> i32 {
    return u_aai_j.at(get_driver_field(var0, 0)).at(1);
}

pub fn get_driver_secondary_sprite_id(var0: i32) -> i32 {
    return u_aai_j.at(get_driver_field(var0, 0)).at(2);
}

pub fn get_driver_portrait_sprite_id(var0: i32) -> i32 {
    return u_aai_j.at(get_driver_field(var0, 0)).at(3);
}

pub fn get_driver_name_text_id(var0: i32) -> i32 {
    return u_aai_j.at(get_driver_field(var0, 0)).at(5);
}

pub fn get_character_type_for_sprite(var0: i32) -> i32 {
    match var0 {
        41 => {
            return 0;
        }
        43 => {
            return 1;
        }
        45 => {
            return 5;
        }
        47 => {
            return 2;
        }
        49 => {
            return 4;
        }
        51 => {
            return 3;
        }
        _ => {
            return 0;
        }
    }
    unreachable!()
}

pub fn um_a_71(var0: i32) -> Ref<race_entity::RaceEntity> {
    {
        let mut var1: i32 = 0;
        while var1 < RACERS.len() {
            if RACERS.at(var1).racer_id.get() == var0 {
                return RACERS.at(var1);
            }
            var1 += 1;
        }
    }
    return Ref::<race_entity::RaceEntity>::NULL;
}

pub fn km_aa_354() {
    let mut var0: i32 = 0;
    let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
    var0 = 0;
    var0 = ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(16);
    if SELECTED_EVENT_CATEGORY.get() == 6 {
        var0 = 2;
    }
    RACERS.set(Arr::<Ref<race_entity::RaceEntity>>::new(var0));
    for var2 in 0..var0 - 1 {
        RACERS.get().put(var2, {
            let o_ = race_entity::RaceEntity::alloc();
            o_.init_0();
            o_
        });
    }
}

pub fn um_H_22() {
    if !u_ai_af.get().is_null() {
        u_ai_af.set(Arr::<i32>::NULL);
    }
    u_ai_af.set(Arr::<i32>::new(10));
    {
        let mut var0: i32 = 0;
        while var0 < u_ai_af.len() {
            u_ai_af.put(var0, -1);
            var0 += 1;
        }
    }
    u_ai_af.put(0, u_i_bw.get());
    u_i_ch.set(1);
    {
        let mut var1: i32 = 0;
        while var1 < RACERS.len() - 1 {
            RACERS.at(var1).racer_id.set(var1);
            let mut var2: i32 = 0;
            loop {
                var2 = u_i_bw.get();
                let mut var3: i32 = 0;
                let mut var4: i32 = 0;
                loop {
                    if var3 >= u_aas_a.len() {
                        var4 = -1;
                        break;
                    }
                    let var5: i32 = u_as_e.at(var3) as i32;
                    if var2 < var5 {
                        var4 = var3;
                        break;
                    }
                    var2 -= var5;
                    var3 += 1;
                }
                var2 = var4;
                let var6: i32 = u_as_e.at(var2) as i32;
                let mut var7: i32 = 0;
                for var8 in 0..var2 {
                    var7 += u_as_e.at(var8) as i32;
                }
                let mut var9: i32 = 0;
                let ints: Arr<i32> = Arr::<i32>::new(var6);
                let mut var11: i32 = 0;
                if um_H_23(RACE_TRACK_SLOT.at(var11) as i32) != -1 {
                    for var12 in 0..var6 {
                        var4 = get_driver_field(var12 + var7, 8);
                        var11 = 0;
                        if var4 == um_H_23(RACE_TRACK_SLOT.at(var11) as i32) {
                            ints.put(post_inc(&mut var9), var12);
                        }
                    }
                } else {
                    while var9 < var6 {
                        ints.put(var9, post_inc(&mut var9));
                    }
                }
                let var13: i32 = ints.at(game_engine::random_range(0, 6));
                let mut var14: bool = false;
                {
                    let mut var15: i32 = 0;
                    while var15 < u_ai_af.len() {
                        if u_ai_af.at(var15) == var13 {
                            var14 = true;
                            break;
                        }
                        var15 += 1;
                    }
                }
                if !var14 {
                    u_ai_af.put(u_i_ch.get(), var13);
                    u_i_ch.inc();
                    var4 = var13;
                } else {
                    var4 = -1;
                }
                var2 = var4;
                RACERS.at(var1).k_i_aq.set(var2);
                if !(RACERS.at(var1).k_i_aq.get() == -1) {
                    break;
                }
            }
            RACERS.at(var1).sprite_id.set(get_driver_sprite_id(var2));
            RACERS.at(var1).maybe_secondary_sprite_id.set(get_driver_secondary_sprite_id(var2));
            RACERS.at(var1).driver_name.set(game_engine::um_b_244(get_driver_name_text_id(var2)));
            RACERS.at(var1).character_type.set(get_character_type_for_sprite(RACERS.at(var1).sprite_id.get()));
            RACERS.at(var1).init_as_ai_racer(var1);
            if SELECTED_EVENT_CATEGORY.get() == 6 {
                RACERS.at(var1).is_active.set(false);
            }
            var1 += 1;
        }
    }
}

pub fn km_ad_360() {
    PLAYER_RACER.get().palette_index.set(0);
    MENU_SPRITES.at(PLAYER_SPRITE_ID.get()).um_a_72(0);
    MENU_SPRITES.at(PLAYER_SPRITE_ID.get()).um_a_82(0, 1, 127);
    PLAYER_RACER.get().all_star_anim_frame_count.set(MENU_SPRITES.at(PLAYER_SPRITE_ID.get()).um_a_67(3));
    PLAYER_RACER.get().all_star_loop_frames.set(1);
    for var0 in 0..10 {
        ucls_c::um_a_81(PLAYER_SPRITE_ID.get(), var0, 4);
    }
    ucls_c::um_b_252(PLAYER_SPRITE_ID.get(), 4, 4);
    for var1 in 43..=48 {
        ucls_c::um_a_81(PLAYER_SPRITE_ID.get(), var1, 4);
    }
    ucls_c::um_a_81(PLAYER_SPRITE_ID.get(), 23, 4);
    ucls_c::um_b_252(PLAYER_SPRITE_ID.get(), 2, 4);
    ucls_c::um_b_252(PLAYER_SPRITE_ID.get(), 5, 4);
    race_entity::k_ok_a.set(MENU_SPRITES.at(PLAYER_SPRITE_ID.get()));
    race_entity::k_ok_b.set(MENU_SPRITES.at(52));
    race_entity::k_i_aa.set(MENU_SPRITES.at(PLAYER_SPRITE_ID.get()).um_a_67(2));
    race_entity::k_ok_c.set(MENU_SPRITES.at(57));
    race_entity::k_oo_g.set({
        let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
        o_.init_5(PLAYER_SPRITE_ID.get(), 2, racer_tuning::WALL_CRASH_TIME.get(), 1, false);
        o_
    });
    race_entity::k_oo_h.set({
        let o_ = sprite_animator::SpriteAnimator::alloc();
        o_.init_5(53, 0, racer_tuning::WALL_CRASH_TIME.get(), 1, false);
        o_
    });
}

pub fn setup_ai_kart_sprites() {
    {
        let mut var0: i32 = 0;
        while var0 < RACERS.len() {
            let var1: i32 = RACERS.at(var0).sprite_id.get();
            if RACERS.at(var0).sprite_id.get() != PLAYER_SPRITE_ID.get() {
                RACERS.at(var0).palette_index.set(0);
                RACERS.at(var0).all_star_anim_frame_count.set(MENU_SPRITES.at(var1).um_a_67(3));
                RACERS.at(var0).all_star_loop_frames.set(1);
                MENU_SPRITES.at(RACERS.at(var0).sprite_id.get()).um_a_82(0, 1, 127);
                ucls_c::um_a_81(var1, 5, 4);
                ucls_c::um_a_81(var1, 2, 4);
            }
            var0 += 1;
        }
    }
    {
        let mut i: i32 = 0;
        while i < um_h_345() {
            let mut var3: i32 = 0;
            if ({
                var3 = get_driver_sprite_id(i);
                var3
            }) != PLAYER_SPRITE_ID.get()
            {
                unload_menu_sprite(var3);
            }
            i += 1;
        }
    }
}

pub fn setup_projectile_sprites() {
    {
        let mut var0: i32 = 0;
        while var0 < u_ai_ae.len() {
            let var1: i32 = MENU_SPRITES.at(u_ai_ae.at(var0)).um_a_62();
            for var2 in 0..var1 {
                ucls_c::um_a_81(u_ai_ae.at(var0), var2, 4);
            }
            var0 += 1;
        }
    }
    {
        let mut var3: i32 = 0;
        while var3 < u_ai_ae.len() {
            unload_menu_sprite(u_ai_ae.at(var3));
            var3 += 1;
        }
    }
}

pub fn um_L_34() {
    require_menu_sprite(PLAYER_SPRITE_ID.get());
    require_menu_sprite(55);
    require_menu_sprite(52);
    require_menu_sprite(57);
    require_menu_sprite(58);
    require_menu_sprite(31);
    require_menu_sprite(32);
    require_menu_sprite(34);
    require_menu_sprite(35);
    require_menu_sprite(33);
    require_menu_sprite(62);
    require_menu_sprite(14);
    require_menu_sprite(15);
    require_menu_sprite(12);
    if SELECTED_EVENT_CATEGORY.get() == 6 {
        require_menu_sprite(13);
    }
    require_menu_sprite(30);
    require_menu_sprite(26);
    if MENU_SPRITES.at(25).is_null() {
        require_menu_sprite(25);
    }
    require_menu_sprite(27);
    require_menu_sprite(28);
    require_menu_sprite(56);
    require_menu_sprite(29);
    {
        let mut var0: i32 = 0;
        while var0 < u_ai_ae.len() {
            require_menu_sprite(u_ai_ae.at(var0));
            var0 += 1;
        }
    }
    let var1: i32 = 0;
    if RACE_EVENT_TYPE.at(var1) as i32 == 4 {
        require_menu_sprite(39);
    }
    {
        let mut i: i32 = 0;
        while i < um_h_345() {
            require_menu_sprite_with(get_driver_sprite_id(i), 1, false, false);
            i += 1;
        }
    }
    require_menu_sprite_with(53, 1, false, false);
    require_menu_sprite(59);
    require_menu_sprite(64);
}

pub fn release_result_picture(var0: Ref<sound_manager::SoundManager>) {
    if !var0.is_null() {
        if !var0.sprite.get().is_null() {
            var0.sprite.get().um_a_63();
        }
        var0.sprite.set(Ref::<animated_sprite::AnimatedSprite>::NULL);
    }
}

pub fn um_I_27(mut var0: i32) {
    'sw1: {
        'case1_7: {
            'case1_6: {
                'case1_5: {
                    'case1_4: {
                        'case1_3: {
                            'case1_2: {
                                'case1_1: {
                                    'case1_0: {
                                        match var0 {
                                            19 => break 'case1_0,
                                            20 => break 'case1_1,
                                            21 => break 'case1_2,
                                            22 => break 'case1_3,
                                            23 => break 'case1_4,
                                            24 => break 'case1_5,
                                            25 => break 'case1_6,
                                            26 => break 'case1_7,
                                            _ => break 'sw1,
                                        }
                                    }
                                    ucls_c::um_a_78(62, 22);
                                    prepare_menu_sprite(62);
                                    return;
                                }
                                prepare_menu_sprite(14);
                                prepare_menu_sprite(15);
                                MENU_SPRITES.at(12).um_a_85(0, 0, -1, -1);
                                MENU_SPRITES.at(12).um_b_241();
                                if SELECTED_EVENT_CATEGORY.get() == 6 {
                                    prepare_menu_sprite(13);
                                    return;
                                }
                                break 'sw1;
                            }
                            prepare_menu_sprite(52);
                            return;
                        }
                        MENU_SPRITES.at(53).um_a_85(0, 0, -1, -1);
                        MENU_SPRITES.at(53).um_b_241();
                        MENU_SPRITES.at(32).um_a_78(0, 187);
                        return;
                    }
                    MENU_SPRITES.at(59).um_b_249(0, 1);
                    prepare_menu_sprite(59);
                    return;
                }
                var0 = -872415232 | MAYBE_OVERLAY_COLOR.get() & 0xffffff;
                MENU_SPRITES.at(55).um_a_78(0, var0);
                prepare_menu_sprite(55);
                prepare_menu_sprite(64);
                MENU_SPRITES.at(64).um_a_85(0, 0, -1, -1);
                MENU_SPRITES.at(64).um_b_241();
                return;
            }
            let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
            ({
                sprite = MENU_SPRITES.at(26);
                sprite.clone()
            })
            .um_a_81(0, 18, -1);
            for var2 in 0..=17 {
                let sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(26);
                let var4: i32 = var2;
                sprite2.um_a_81(0, var4, -1);
            }
        }
    }
}

pub fn um_d_315(param0: bool) {
    let mut var0: i32 = if param0 { 1 } else { 0 };
    'sw1: {
        'case1_32: {
            'case1_31: {
                'case1_30: {
                    'case1_29: {
                        'case1_28: {
                            'case1_27: {
                                'case1_26: {
                                    'case1_25: {
                                        'case1_24: {
                                            'case1_23: {
                                                'case1_22: {
                                                    'case1_21: {
                                                        'case1_20: {
                                                            'case1_19: {
                                                                'case1_18: {
                                                                    'case1_17: {
                                                                        'case1_16: {
                                                                            'case1_15: {
                                                                                'case1_14: {
                                                                                    'case1_13: {
                                                                                        'case1_12: {
                                                                                            'case1_11: {
                                                                                                'case1_10: {
                                                                                                    'case1_9: {
                                                                                                        'case1_8: {
                                                                                                            'case1_7: {
                                                                                                                'case1_6: {
                                                                                                                    'case1_5: {
                                                                                                                        'case1_4: {
                                                                                                                            'case1_3: {
                                                                                                                                'case1_2: {
                                                                                                                                    'case1_1: {
                                                                                                                                        'case1_0: {
                                                                                                                                            match k_i_j.get() {
0 => break 'case1_0,
1 => break 'case1_1,
2 => break 'case1_2,
3 => break 'case1_3,
4 => break 'case1_4,
5 => break 'case1_5,
6 => break 'case1_6,
7 => break 'case1_7,
8 => break 'case1_8,
9 => break 'case1_9,
10 => break 'case1_10,
11 => break 'case1_11,
12 => break 'case1_12,
13 => break 'case1_13,
14 => break 'case1_14,
15 => break 'case1_15,
16 => break 'case1_16,
17 => break 'case1_17,
18 => break 'case1_18,
19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 => break 'case1_19,
27 => break 'case1_20,
28 => break 'case1_21,
29 => break 'case1_22,
30 => break 'case1_23,
31 => break 'case1_24,
32 => break 'case1_25,
33 => break 'case1_26,
34 => break 'case1_27,
35 => break 'case1_28,
36 => break 'case1_29,
37 => break 'case1_30,
38 => break 'case1_31,
39 => break 'case1_32,
_ => break 'sw1,
}
                                                                                                                                        }
                                                                                                                                        if var0 != 0 {
um_e_326(false);
} else {
u_aaai_e.set(Arr::<Arr<Arr<i32>>>::NULL);
unload_menu_sprite(1);
unload_menu_sprite(2);
unload_menu_sprite(3);
unload_menu_sprite(11);
unload_menu_sprite(60);
{
let mut i: i32 = 0;
while i < um_h_345() {
if ({ var0 = get_driver_sprite_id(i); var0 }) >= 0 {
unload_menu_sprite(var0);
}
let mut var2: i32 = 0;
if ({ var2 = get_driver_portrait_sprite_id(i); var2 }) >= 0 && i != u_i_bO.get() {
unload_menu_sprite(var2);
}
i += 1;
}
}
u_aimage_b.put(5, Image::NULL);
}
                                                                                                                                        let var3: i32 = 0;
                                                                                                                                        let var4: i32 = 0 + RACE_TRACK_INDEX.at(var3) as i32;
                                                                                                                                        if attempt(|| {
game_engine::um_a_144(jstr("/7"));
let bytes: Arr<i8> = game_engine::um_a_74(var4);
game_engine::close_pack_stream();
let mut in_: DataInputStream = DataInputStream::NULL;
k_as_p.set(Arr::<i16>::new(k_i_fS.assign(({ in_ = DataInputStream::new_1(ByteArrayInputStream::new_1(bytes.clone())); in_.clone() }).read_short() as i32) * 3));
{
let mut var7: i32 = 0;
while var7 < k_i_fS.get() {
k_as_p.get().put(var7 * 3, in_.read_short());
k_as_p.get().put(var7 * 3 + 1, in_.read_byte() as i16);
k_as_p.get().put(var7 * 3 + 2, in_.read_byte() as i16);
var7 += 1;
}
}
}).is_err() {
}
                                                                                                                                        u_ai_r.set(animated_sprite::SHARED_DECODE_BUFFER.get());
                                                                                                                                        um_z_433();
                                                                                                                                        return;
                                                                                                                                    }
                                                                                                                                    return;
                                                                                                                                }
                                                                                                                                return;
                                                                                                                            }
                                                                                                                            return;
                                                                                                                        }
                                                                                                                        return;
                                                                                                                    }
                                                                                                                    if var0 == 0 {
                                                                                                                        SLOT_SEGMENT_INDEX
                                                                                                                            .set(
                                                                                                                            Arr::<i32>::new(
                                                                                                                                32,
                                                                                                                            ),
                                                                                                                        );
                                                                                                                        SLOT_CAMERA_X.set(
                                                                                                                            Arr::<i32>::new(
                                                                                                                                32,
                                                                                                                            ),
                                                                                                                        );
                                                                                                                        SLOT_CAMERA_DEPTH
                                                                                                                            .set(
                                                                                                                            Arr::<i32>::new(
                                                                                                                                32,
                                                                                                                            ),
                                                                                                                        );
                                                                                                                        MAYBE_SLOT_CAMERA_Y.set(Arr::<i32>::new(32));
                                                                                                                        k_ai_aQ.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        SLOT_DIR_X.set(
                                                                                                                            Arr::<i32>::new(
                                                                                                                                32,
                                                                                                                            ),
                                                                                                                        );
                                                                                                                        SLOT_DIR_Z.set(
                                                                                                                            Arr::<i32>::new(
                                                                                                                                32,
                                                                                                                            ),
                                                                                                                        );
                                                                                                                        SLOT_DIR_Y.set(
                                                                                                                            Arr::<i32>::new(
                                                                                                                                32,
                                                                                                                            ),
                                                                                                                        );
                                                                                                                        k_ai_aA.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aB.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aC.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aD.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_as_l.set(Arr::<
                                                                                                                            i16,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_aaos_a.set(Arr::fill(32, || Arr::<Ref<race_entity::RaceEntity>>::new(10)));
                                                                                                                        k_ai_aH.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aI.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aJ.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aE.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aF.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        k_ai_aG.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            32
                                                                                                                        ));
                                                                                                                        u_ai_bc.set(Arr::<
                                                                                                                            i32,
                                                                                                                        >::new(
                                                                                                                            4
                                                                                                                        ));
                                                                                                                        return;
                                                                                                                    }
                                                                                                                    break 'sw1;
                                                                                                                }
                                                                                                                let var9: i32 = 0;
                                                                                                                um_J_30(
                                                                                                                    RACE_TRACK_INDEX
                                                                                                                        .at(var9)
                                                                                                                        as i32,
                                                                                                                );
                                                                                                                ENGINE_CLASS_PERCENT.set(
                                                                                                                    70 + 15
                                                                                                                        * k_as_b.at(18)
                                                                                                                            as i32,
                                                                                                                );
                                                                                                                if SELECTED_EVENT_CATEGORY
                                                                                                                    .get()
                                                                                                                    == 6
                                                                                                                {
                                                                                                                    ENGINE_CLASS_PERCENT
                                                                                                                        .set(70);
                                                                                                                    return;
                                                                                                                }
                                                                                                                break 'sw1;
                                                                                                            }
                                                                                                            game_engine::um_a_144(
                                                                                                                jstr("/9"),
                                                                                                            );
                                                                                                            if hd::EXTRAS.get()
                                                                                                                && RACE_TRACK_INDEX.at(0)
                                                                                                                    as i32
                                                                                                                    == hd::CARNIVAL
                                                                                                            {
                                                                                                                um_a_120(hd::SUN, false);
                                                                                                                um_a_120(68, true);
                                                                                                            }
                                                                                                            if MENU_SPRITES
                                                                                                                .at(4)
                                                                                                                .is_null()
                                                                                                            {
                                                                                                                MENU_SPRITES.get().put(
                                                                                                                    4,
                                                                                                                    load_sprite_impl(
                                                                                                                        4, 1, 255, false,
                                                                                                                        false,
                                                                                                                    ),
                                                                                                                );
                                                                                                            }
                                                                                                            if u_i_eN.get() >= 0 {
                                                                                                                um_a_120(
                                                                                                                    u_i_eN.get(),
                                                                                                                    false,
                                                                                                                );
                                                                                                            }
                                                                                                            if u_i_eU.get() >= 0 {
                                                                                                                um_a_120(
                                                                                                                    u_i_eU.get(),
                                                                                                                    false,
                                                                                                                );
                                                                                                            }
                                                                                                            game_engine::close_pack_stream(
                                                                                                            );
                                                                                                            u_i_fb.set(
                                                                                                                k_ai_al.at(5),
                                                                                                            );
                                                                                                            k_i_dG.set(
                                                                                                                k_ai_al.at(7),
                                                                                                            );
                                                                                                            k_i_dH.set(
                                                                                                                k_ai_al.at(9),
                                                                                                            );
                                                                                                            if u_i_eN.get() < 0 {
                                                                                                                u_i_eS.set(device_config::SCREEN_WIDTH.get() << 1);
                                                                                                            }
                                                                                                            var0 = u_i_eS.get();
                                                                                                            u_i_eT.set((u_i_eS.get() << device_config::FIXED_POINT_SHIFT) / 360);
                                                                                                            u_i_fa.set(u_i_eZ.assign(device_config::SCREEN_WIDTH.get() << 1) << device_config::FIXED_POINT_SHIFT);
                                                                                                            if u_i_eU.get() >= 0 {
                                                                                                                MENU_SPRITES
                                                                                                                    .at(u_i_eU
                                                                                                                        .get())
                                                                                                                    .um_a_85(
                                                                                                                        0, 0, -1,
                                                                                                                        -1,
                                                                                                                    );
                                                                                                                MENU_SPRITES
                                                                                                                    .at(u_i_eU
                                                                                                                        .get())
                                                                                                                    .um_b_241();
                                                                                                            }
                                                                                                            k_aaimage_a.set(Arr::fill(
                                                                                                                k_as_j.len(),
                                                                                                                || Arr::<Image>::new(194),
                                                                                                            ));
                                                                                                            k_aimage_c.set(
                                                                                                                Arr::<Image>::new(
                                                                                                                    k_as_j.len(),
                                                                                                                ),
                                                                                                            );
                                                                                                            game_engine::um_a_144(
                                                                                                                jstr("/10"),
                                                                                                            );
                                                                                                            k_i_k.set(0);
                                                                                                            return;
                                                                                                        }
                                                                                                        um_ao_231();
                                                                                                        if u_aimage_a
                                                                                                            .get()
                                                                                                            .is_null()
                                                                                                        {
                                                                                                            u_aimage_a.set(
                                                                                                                Arr::<Image>::new(
                                                                                                                    3,
                                                                                                                ),
                                                                                                            );
                                                                                                        }
                                                                                                        if u_aai_k.get().is_null()
                                                                                                        {
                                                                                                            u_aai_k.set(
                                                                                                                Arr::<Arr<i32>>::new(3),
                                                                                                            );
                                                                                                        }
                                                                                                        match attempt(|| {
                                                                                                            u_aimage_a.get().put(
                                                                                                                0,
                                                                                                                load_image_from_pack(1),
                                                                                                            );
                                                                                                            u_aimage_a.get().put(
                                                                                                                1,
                                                                                                                load_image_from_pack(2),
                                                                                                            );
                                                                                                            u_aimage_a.get().put(
                                                                                                                2,
                                                                                                                load_image_from_pack(0),
                                                                                                            );
                                                                                                            return Some(());
                                                                                                        }) {
                                                                                                            Ok(Some(())) => {
                                                                                                                break 'sw1;
                                                                                                            }
                                                                                                            Ok(None) => {}
                                                                                                            Err(_) => {
                                                                                                                return;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    k_aimage_c.get().put(
                                                                                                        k_i_k.get(),
                                                                                                        load_image_from_pack(
                                                                                                            k_as_j.at(k_i_k.get())
                                                                                                                as i32,
                                                                                                        ),
                                                                                                    );
                                                                                                    if k_i_k.pre_inc()
                                                                                                        < k_as_j.len()
                                                                                                    {
                                                                                                        k_i_j.dec();
                                                                                                        return;
                                                                                                    }
                                                                                                    k_i_k.set(0);
                                                                                                    return;
                                                                                                }
                                                                                                let var11: i32 = k_i_k.post_inc();
                                                                                                if !k_aimage_c.at(var11).is_null()
                                                                                                {
                                                                                                    u_i_cu.set(
                                                                                                        k_aimage_c
                                                                                                            .at(var11)
                                                                                                            .get_width(),
                                                                                                    );
                                                                                                    u_i_cv.set(
                                                                                                        k_aimage_c
                                                                                                            .at(var11)
                                                                                                            .get_height(),
                                                                                                    );
                                                                                                    if k_ai_am.get().is_null()
                                                                                                        || k_ai_am.len()
                                                                                                            != u_i_cu.get()
                                                                                                                * u_i_cv.get()
                                                                                                    {
                                                                                                        k_ai_am.set(
                                                                                                            Arr::<i32>::NULL,
                                                                                                        );
                                                                                                        k_ai_am.set(
                                                                                                            Arr::<i32>::new(
                                                                                                                u_i_cu.get()
                                                                                                                    * u_i_cv
                                                                                                                        .get(),
                                                                                                            ),
                                                                                                        );
                                                                                                    }
                                                                                                    get_image_rgb(
                                                                                                        k_aimage_c.at(var11),
                                                                                                        k_ai_am.get(),
                                                                                                        0,
                                                                                                        u_i_cu.get(),
                                                                                                        0,
                                                                                                        0,
                                                                                                        u_i_cu.get(),
                                                                                                        u_i_cv.get(),
                                                                                                    );
                                                                                                    k_aimage_c
                                                                                                        .put(var11, Image::NULL);
                                                                                                    var0 = 0;
                                                                                                    let mut var12: i32 = 0;
                                                                                                    if u_i_dO.get() == 2 {
                                                                                                        var12 = (u_i_dN.get()
                                                                                                            - 50
                                                                                                            << 7)
                                                                                                            / 100;
                                                                                                        var0 = 0x101015;
                                                                                                    }
                                                                                                    um_a_214(
                                                                                                        k_ai_am.get(),
                                                                                                        k_aaimage_a.at(var11),
                                                                                                        50,
                                                                                                        1600,
                                                                                                        k_ai_al.at(3),
                                                                                                        k_ai_al.at(4),
                                                                                                        k_ai_al.at(2),
                                                                                                        var0,
                                                                                                        var12,
                                                                                                    );
                                                                                                }
                                                                                                if k_i_k.get() < k_as_j.len() {
                                                                                                    k_i_j.dec();
                                                                                                    return;
                                                                                                }
                                                                                                k_i_k.set(0);
                                                                                                return;
                                                                                            }
                                                                                            k_as_k.set(Arr::<i16>::new(194));
                                                                                            for var13 in 0..194 {
                                                                                                if !k_aaimage_a
                                                                                                    .at(0)
                                                                                                    .at(var13)
                                                                                                    .is_null()
                                                                                                {
                                                                                                    k_as_k.get().put(
                                                                                                        var13,
                                                                                                        (k_aaimage_a
                                                                                                            .at(0)
                                                                                                            .at(var13)
                                                                                                            .get_width()
                                                                                                            / (LANE_DIVISIONS
                                                                                                                .get()
                                                                                                                as i32
                                                                                                                >> 1))
                                                                                                            as i16,
                                                                                                    );
                                                                                                }
                                                                                            }
                                                                                            k_ai_am.set(Arr::<i32>::NULL);
                                                                                            convert_boost_pad_images();
                                                                                            create_haze_gradient_image(0, 40, 20);
                                                                                            game_engine::close_pack_stream();
                                                                                            return;
                                                                                        }
                                                                                        game_engine::um_j_363();
                                                                                        game_engine::um_a_147(u_str_l.get(), 2);
                                                                                        game_engine::close_pack_stream();
                                                                                        if !u_z_G.get() || u_i_bJ.get() == 0 {
                                                                                            game_engine::um_a_144(jstr("/3"));
                                                                                            km_aa_354();
                                                                                            PLAYER_RACER
                                                                                                .assign({
                                                                                                    let o_ =
                                                                                                        race_entity::RaceEntity::alloc();
                                                                                                    o_.init(0);
                                                                                                    o_
                                                                                                })
                                                                                                .k_i_aq
                                                                                                .set(get_driver_field(u_i_bw.get(), 0));
                                                                                            apply_driver_stats(
                                                                                                PLAYER_RACER.get().k_i_aq.get(),
                                                                                                PLAYER_RACER.get(),
                                                                                            );
                                                                                            PLAYER_SPRITE_ID.set(
                                                                                                get_driver_sprite_id(
                                                                                                    u_i_bw.get(),
                                                                                                ),
                                                                                            );
                                                                                            PLAYER_SECONDARY_SPRITE_ID.set(
                                                                                                get_driver_secondary_sprite_id(
                                                                                                    u_i_bw.get(),
                                                                                                ),
                                                                                            );
                                                                                            PLAYER_RACER
                                                                                                .get()
                                                                                                .sprite_id
                                                                                                .set(PLAYER_SPRITE_ID.get());
                                                                                            PLAYER_RACER
                                                                                                .get()
                                                                                                .maybe_secondary_sprite_id
                                                                                                .set(
                                                                                                    PLAYER_SECONDARY_SPRITE_ID
                                                                                                        .get(),
                                                                                                );
                                                                                            PLAYER_RACER.get().driver_name.set(
                                                                                                game_engine::um_b_244(
                                                                                                    get_driver_name_text_id(
                                                                                                        u_i_bw.get(),
                                                                                                    ),
                                                                                                ),
                                                                                            );
                                                                                            PLAYER_RACER
                                                                                                .get()
                                                                                                .character_type
                                                                                                .set(
                                                                                                    get_character_type_for_sprite(
                                                                                                        PLAYER_SPRITE_ID.get(),
                                                                                                    ),
                                                                                                );
                                                                                            RACERS.put(
                                                                                                RACERS.len() - 1,
                                                                                                PLAYER_RACER.get(),
                                                                                            );
                                                                                            game_engine::close_pack_stream();
                                                                                        }
                                                                                        ITEM_PROJECTILES.set(Arr::<
                                                                                            Ref<race_entity::RaceEntity>,
                                                                                        >::new(
                                                                                            10
                                                                                        ));
                                                                                        for var14 in 0..10 {
                                                                                            ITEM_PROJECTILES.get().put(var14, {
                                                                                                let o_ = race_entity::RaceEntity::alloc();
                                                                                                o_.init(2);
                                                                                                o_
                                                                                            });
                                                                                            ITEM_PROJECTILES
                                                                                                .at(var14)
                                                                                                .gear_top_speeds
                                                                                                .set(Arr::<i32>::new(1));
                                                                                            ITEM_PROJECTILES
                                                                                                .at(var14)
                                                                                                .gear_top_speeds
                                                                                                .put(0, 0x53555);
                                                                                        }
                                                                                        break 'sw1;
                                                                                    }
                                                                                    if !u_z_G.get() || u_i_bJ.get() == 0 {
                                                                                        um_H_22();
                                                                                    }
                                                                                    game_engine::close_pack_stream();
                                                                                    return;
                                                                                }
                                                                                game_engine::um_j_363();
                                                                                game_engine::um_a_147(u_str_l.get(), 3);
                                                                                game_engine::close_pack_stream();
                                                                                return;
                                                                            }
                                                                            return;
                                                                        }
                                                                        um_L_34();
                                                                        game_engine::um_a_144(jstr("/9"));
                                                                        return;
                                                                    }
                                                                    while k_i_k.get() < hd::menu_sprite_count()
                                                                        && !u_az_a.at(k_i_k.get())
                                                                    {
                                                                        k_i_k.inc();
                                                                        k_i_n.inc();
                                                                    }
                                                                    if k_i_k.get() < hd::menu_sprite_count() {
                                                                        let mut var15: bool = false;
                                                                        if k_i_k.get() == 30 {
                                                                            var15 = true;
                                                                        }
                                                                        um_a_120(k_i_k.get(), var15);
                                                                        u_az_a.put(k_i_k.get(), false);
                                                                        k_i_k.inc();
                                                                        k_i_j.dec();
                                                                        return;
                                                                    }
                                                                    k_i_k.set(0);
                                                                    game_engine::close_pack_stream();
                                                                    return;
                                                                }
                                                                return;
                                                            }
                                                            um_I_27(k_i_j.get());
                                                            return;
                                                        }
                                                        u_ol_a.set(MENU_SPRITES.at(62));
                                                        race_effects::km_a_87();
                                                        race_entity::u_op_a.set({
                                                            let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                                                            o_.init(false);
                                                            o_
                                                        });
                                                        let var16: i32 = 0;
                                                        um_W_58(RACE_TRACK_INDEX.at(var16) as i32);
                                                        kcls_v::um_b_252(25, 0, 2);
                                                        unload_menu_sprite(25);
                                                        MENU_SPRITES.at(30).palette_count.set(1);
                                                        kcls_v::um_b_252(30, 0, 6);
                                                        kcls_v::um_b_252(30, 3, 2);
                                                        kcls_v::um_b_252(30, 1, 5);
                                                        kcls_v::um_b_252(30, 2, 2);
                                                        kcls_v::um_b_252(27, 0, 6);
                                                        unload_menu_sprite(27);
                                                        kcls_v::um_b_252(31, 7, 6);
                                                        kcls_v::um_b_252(31, 3, 6);
                                                        ucls_c::um_b_252(31, 6, 6);
                                                        kcls_v::um_a_81(31, 9, 6);
                                                        ucls_c::um_b_252(31, 0, 6);
                                                        ucls_c::um_b_252(31, 1, 6);
                                                        ucls_c::um_b_252(31, 8, 6);
                                                        ucls_c::um_b_252(31, 2, 6);
                                                        unload_menu_sprite(31);
                                                        ucls_c::um_b_252(58, 0, 4);
                                                        unload_menu_sprite(58);
                                                        kcls_v::um_b_252(32, 0, 5);
                                                        ucls_c::um_b_252(32, 1, 6);
                                                        unload_menu_sprite(32);
                                                        ucls_c::um_b_252(28, 0, 6);
                                                        unload_menu_sprite(28);
                                                        ucls_c::um_b_252(34, 0, 6);
                                                        unload_menu_sprite(34);
                                                        kcls_v::um_b_252(56, 0, 2);
                                                        kcls_v::um_b_252(56, 1, 2);
                                                        kcls_v::um_b_252(56, 2, 2);
                                                        unload_menu_sprite(56);
                                                        ucls_c::um_b_252(35, 0, 6);
                                                        unload_menu_sprite(35);
                                                        ucls_c::um_b_252(33, 0, 6);
                                                        unload_menu_sprite(33);
                                                        ucls_c::um_a_78(29, 0);
                                                        ucls_c::um_a_78(29, 1);
                                                        ucls_c::um_a_78(29, 2);
                                                        unload_menu_sprite(29);
                                                        {
                                                            let mut var17: i32 = 0;
                                                            while var17 < RACERS.len() {
                                                                RACERS.at(var17).u_op_b.set({
                                                                    let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                                                                    o_.init(false);
                                                                    o_
                                                                });
                                                                RACERS.at(var17).u_ob_a.set({
                                                                    let o_ = sprite_animator::SpriteAnimator::alloc();
                                                                    o_.init(false);
                                                                    o_
                                                                });
                                                                RACERS.at(var17).u_op_e.set({
                                                                    let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                                                                    o_.init(false);
                                                                    o_
                                                                });
                                                                RACERS.at(var17).u_op_d.set({
                                                                    let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                                                                    o_.init(false);
                                                                    o_
                                                                });
                                                                RACERS.at(var17).u_op_c.set({
                                                                    let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                                                                    o_.init(false);
                                                                    o_
                                                                });
                                                                RACERS.at(var17).u_ob_b.set({
                                                                    let o_ = sprite_animator::SpriteAnimator::alloc();
                                                                    o_.init(false);
                                                                    o_
                                                                });
                                                                RACERS.at(var17).u_op_f.set({
                                                                    let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                                                                    o_.init(false);
                                                                    o_
                                                                });
                                                                var17 += 1;
                                                            }
                                                        }
                                                        kcls_v::um_a_81(26, 21, 4);
                                                        return;
                                                    }
                                                    kcls_v::um_a_81(53, 0, 2);
                                                    kcls_v::um_a_81(53, 1, 2);
                                                    kcls_v::um_a_81(53, 2, 2);
                                                    kcls_v::um_a_81(53, 3, 2);
                                                    kcls_v::um_a_81(53, 4, 2);
                                                    kcls_v::um_a_81(53, 5, 2);
                                                    kcls_v::um_a_78(53, 0);
                                                    unload_menu_sprite(53);
                                                    return;
                                                }
                                                setup_ai_kart_sprites();
                                                setup_projectile_sprites();
                                                return;
                                            }
                                            km_ad_360();
                                            return;
                                        }
                                        k_i_k.set(0);
                                        game_engine::um_a_144(jstr("/12"));
                                        return;
                                    }
                                    um_ap_232();
                                    return;
                                }
                                prepare_race_sprites();
                                return;
                            }
                            {
                                let mut var18: i32 = 0;
                                while var18 < hd::race_sprite_count() {
                                    let var19: i32 = var18;
                                    u_aol_b.put(var19, Ref::<animated_sprite::AnimatedSprite>::NULL);
                                    var18 += 1;
                                }
                            }
                            return;
                        }
                        let var20: i32 = 0;
                        'case13_6: {
                            'case13_5: {
                                'case13_4: {
                                    'case13_3: {
                                        'case13_2: {
                                            'case13_1: {
                                                'case13_0: {
                                                    match hd::original(RACE_TRACK_SLOT.at(var20) as i32) {
                                                        0 => break 'case13_0,
                                                        1 => break 'case13_1,
                                                        2 | 4 => break 'case13_2,
                                                        3 | 5 => break 'case13_3,
                                                        6 => break 'case13_4,
                                                        7 => break 'case13_5,
                                                        _ => break 'case13_6,
                                                    }
                                                }
                                                u_i_aE.set(0);
                                                return;
                                            }
                                            u_i_aE.set(1);
                                            return;
                                        }
                                        u_i_aE.set(2);
                                        return;
                                    }
                                    u_i_aE.set(3);
                                    return;
                                }
                                u_i_aE.set(24);
                                return;
                            }
                            u_i_aE.set(25);
                        }
                        return;
                    }
                    return;
                }
                return;
            }
            game_engine::atan2(100, 0);
            u_i_Y.set(0);
            return;
        }
        IS_RACE_LOADED.set(false);
    }
}

pub fn um_e_326(var0: bool) {
    if var0 {
        SLOT_SEGMENT_INDEX.set(Arr::<i32>::NULL);
        SLOT_CAMERA_X.set(Arr::<i32>::NULL);
        SLOT_CAMERA_DEPTH.set(Arr::<i32>::NULL);
        MAYBE_SLOT_CAMERA_Y.set(Arr::<i32>::NULL);
        k_ai_aQ.set(Arr::<i32>::NULL);
        SLOT_DIR_X.set(Arr::<i32>::NULL);
        SLOT_DIR_Z.set(Arr::<i32>::NULL);
        SLOT_DIR_Y.set(Arr::<i32>::NULL);
        k_ai_aA.set(Arr::<i32>::NULL);
        k_ai_aB.set(Arr::<i32>::NULL);
        k_ai_aC.set(Arr::<i32>::NULL);
        k_ai_aD.set(Arr::<i32>::NULL);
        k_as_l.set(Arr::<i16>::NULL);
        k_aaos_a.set(Arr::<Arr<Ref<race_entity::RaceEntity>>>::NULL);
        k_ai_aH.set(Arr::<i32>::NULL);
        k_ai_aI.set(Arr::<i32>::NULL);
        k_ai_aJ.set(Arr::<i32>::NULL);
        k_ai_aE.set(Arr::<i32>::NULL);
        k_ai_aF.set(Arr::<i32>::NULL);
        k_ai_aG.set(Arr::<i32>::NULL);
        u_ai_bc.set(Arr::<i32>::NULL);
        k_as_p.set(Arr::<i16>::NULL);
    }
    u_ol_a.set(Ref::<animated_sprite::AnimatedSprite>::NULL);
    race_entity::k_ok_b.set(Ref::<animated_sprite::AnimatedSprite>::NULL);
    race_entity::k_ok_a.set(Ref::<animated_sprite::AnimatedSprite>::NULL);
    race_entity::u_op_a.set(Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL);
    race_entity::k_ok_c.set(Ref::<animated_sprite::AnimatedSprite>::NULL);
    race_entity::k_oo_g.set(Ref::<alpha_sprite_animator::AlphaSpriteAnimator>::NULL);
    race_entity::k_oo_h.set(Ref::<sprite_animator::SpriteAnimator>::NULL);
    unload_menu_sprite(PLAYER_SPRITE_ID.get());
    unload_menu_sprite(55);
    unload_menu_sprite(52);
    unload_menu_sprite(57);
    unload_menu_sprite(56);
    unload_menu_sprite(58);
    unload_menu_sprite(31);
    unload_menu_sprite(32);
    unload_menu_sprite(34);
    unload_menu_sprite(35);
    unload_menu_sprite(33);
    unload_menu_sprite(14);
    unload_menu_sprite(62);
    ucls_c::um_b_249(62, 22);
    unload_menu_sprite(12);
    unload_menu_sprite(13);
    unload_menu_sprite(15);
    unload_menu_sprite(26);
    unload_menu_sprite(30);
    unload_menu_sprite(25);
    unload_menu_sprite(27);
    unload_menu_sprite(28);
    unload_menu_sprite(29);
    {
        let mut var1: i32 = 0;
        while var1 < u_ai_ae.len() {
            unload_menu_sprite(u_ai_ae.at(var1));
            var1 += 1;
        }
    }
    unload_menu_sprite(53);
    unload_menu_sprite(59);
    release_result_picture(u_ox_a.get());
    release_result_picture(Ref::<sound_manager::SoundManager>::NULL);
    unload_menu_sprite(64);
    kcls_v::um_b_249(53, 0);
    kcls_v::um_b_249(53, 1);
    kcls_v::um_b_249(53, 2);
    kcls_v::um_b_249(53, 3);
    kcls_v::um_b_249(53, 4);
    kcls_v::um_b_249(53, 5);
    kcls_v::um_c_285(53, 0);
    race_effects::um_f_328();
    if u_i_V.get() >= 0 {
        ucls_c::um_c_285(25, u_i_V.get());
    }
    ucls_c::um_c_285(58, 0);
    ucls_c::um_c_285(31, 0);
    if !u_az_c.get().is_null() {
        {
            let mut var2: i32 = 0;
            while var2 < hd::race_sprite_count() {
                if u_az_c.at(var2 << 2) {
                    u_az_c.put(var2 << 2, false);
                    if u_az_c.at((var2 << 2) + 1) {
                        u_az_c.put((var2 << 2) + 1, false);
                        ucls_c::um_b_259(var2, 0, true);
                    } else {
                        u_az_c.put((var2 << 2) + 1, false);
                        ucls_c::um_a_107(var2, 0, true);
                    }
                }
                var2 += 1;
            }
        }
    }
    if !PLAYER_RACER.get().is_null() {
        for var3 in 0..10 {
            ucls_c::um_b_249(PLAYER_SPRITE_ID.get(), var3);
        }
        for var4 in 43..=48 {
            ucls_c::um_b_249(PLAYER_SPRITE_ID.get(), var4);
        }
        ucls_c::um_b_249(PLAYER_SPRITE_ID.get(), 23);
        ucls_c::um_c_285(PLAYER_SPRITE_ID.get(), 2);
        ucls_c::um_c_285(PLAYER_SPRITE_ID.get(), 5);
    }
    if !RACERS.get().is_null() {
        {
            let mut var5: i32 = 0;
            while var5 < RACERS.len() - 1 {
                if !RACERS.at(var5).is_null() {
                    let var6: i32 = RACERS.at(var5).sprite_id.get();
                    ucls_c::um_b_249(RACERS.at(var5).sprite_id.get(), 5);
                    ucls_c::um_b_249(var6, 2);
                    ucls_c::um_b_249(var6, 13);
                    ucls_c::um_b_249(var6, 16);
                }
                var5 += 1;
            }
        }
    }
    kcls_v::um_c_285(25, 0);
    kcls_v::um_c_285(30, 0);
    kcls_v::um_c_285(30, 3);
    kcls_v::um_c_285(30, 1);
    kcls_v::um_c_285(30, 2);
    kcls_v::um_c_285(27, 0);
    kcls_v::um_c_285(31, 7);
    kcls_v::um_c_285(31, 3);
    ucls_c::um_c_285(31, 6);
    kcls_v::um_b_249(31, 9);
    ucls_c::um_c_285(31, 0);
    ucls_c::um_c_285(31, 1);
    ucls_c::um_c_285(31, 8);
    ucls_c::um_c_285(31, 2);
    ucls_c::um_c_285(58, 0);
    kcls_v::um_c_285(32, 0);
    ucls_c::um_c_285(32, 1);
    ucls_c::um_c_285(28, 0);
    ucls_c::um_c_285(34, 0);
    kcls_v::um_c_285(56, 0);
    kcls_v::um_c_285(56, 1);
    kcls_v::um_c_285(56, 2);
    ucls_c::um_c_285(35, 0);
    ucls_c::um_c_285(33, 0);
    ucls_c::um_b_249(29, 0);
    ucls_c::um_b_249(29, 1);
    ucls_c::um_b_249(29, 2);
    kcls_v::um_b_249(26, 21);
    u_aai_h.set(Arr::<Arr<i32>>::NULL);
    if !var0 {
        {
            let mut var7: i32 = 0;
            while var7 < RACERS.len() {
                RACER_GRID_ORDER.put(var7, RACERS.at(var7).racer_id.get());
                var7 += 1;
            }
        }
    } else {
        if !RACERS.get().is_null() {
            {
                let mut var8: i32 = 0;
                while var8 < RACERS.len() {
                    RACERS.put(var8, Ref::<race_entity::RaceEntity>::NULL);
                    var8 += 1;
                }
            }
            RACERS.set(Arr::<Ref<race_entity::RaceEntity>>::NULL);
        }
        RACER_GRID_ORDER.set(Arr::<i32>::NULL);
        PLAYER_RACER.set(Ref::<race_entity::RaceEntity>::NULL);
    }
    if u_i_eN.get() >= 0 {
        unload_menu_sprite(u_i_eN.get());
    }
    if hd::EXTRAS.get() {
        unload_menu_sprite(hd::SUN);
        unload_menu_sprite(68);
    }
    if u_i_eU.get() >= 0 {
        unload_menu_sprite(u_i_eU.get());
    }
    u_ai_aC.set(Arr::<i32>::NULL);
    k_ai_al.set(Arr::<i32>::NULL);
    k_as_j.set(Arr::<i16>::NULL);
    k_ai_aK.set(Arr::<i32>::NULL);
    if !k_aaas_a.get().is_null() {
        {
            let mut var9: i32 = 0;
            while var9 < k_aaas_a.len() {
                if !k_aaas_a.at(var9).is_null() {
                    {
                        let mut var10: i32 = 0;
                        while var10 < k_aaas_a.at(var9).len() {
                            k_aaas_a.at(var9).put(var10, Arr::<i16>::NULL);
                            var10 += 1;
                        }
                    }
                    k_aaas_a.put(var9, Arr::<Arr<i16>>::NULL);
                }
                var9 += 1;
            }
        }
        k_aaas_a.set(Arr::<Arr<Arr<i16>>>::NULL);
    }
    if !k_aas_f.get().is_null() {
        {
            let mut var11: i32 = 0;
            while var11 < k_aas_f.len() {
                k_aas_f.put(var11, Arr::<i16>::NULL);
                var11 += 1;
            }
        }
        k_aas_f.set(Arr::<Arr<i16>>::NULL);
    }
    k_ai_aL.set(Arr::<i32>::NULL);
    k_ab_j.set(Arr::<i8>::NULL);
    if !k_aai_E.get().is_null() {
        {
            let mut var12: i32 = 0;
            while var12 < k_aai_E.len() {
                k_aai_E.put(var12, Arr::<i32>::NULL);
                var12 += 1;
            }
        }
        k_aai_E.set(Arr::<Arr<i32>>::NULL);
    }
    k_ai_aM.set(Arr::<i32>::NULL);
    k_ab_l.set(Arr::<i8>::NULL);
    k_as_m.set(Arr::<i16>::NULL);
    u_ai_bf.set(Arr::<i32>::NULL);
    SEGMENT_CURVE.set(Arr::<i32>::NULL);
    SEGMENT_SLOPE.set(Arr::<i32>::NULL);
    SEGMENT_ROAD_FLAGS.set(Arr::<i8>::NULL);
    k_as_i.set(Arr::<i16>::NULL);
    TRACK_LONG_TABLE_A.set(Arr::<i32>::NULL);
    TRACK_LONG_PAIR_TABLE.set(Arr::<i32>::NULL);
    k_ai_aN.set(Arr::<i32>::NULL);
    k_ai_aO.set(Arr::<i32>::NULL);
    k_ab_k.set(Arr::<i8>::NULL);
    u_ab_u.set(Arr::<i8>::NULL);
    SEGMENT_ROADSIDE_IMAGE.set(Arr::<i8>::NULL);
    k_as_n.set(Arr::<i16>::NULL);
    k_ab_o.set(Arr::<i8>::NULL);
    k_ab_p.set(Arr::<i8>::NULL);
    if !INTRO_CAMERA_PATHS.get().is_null() {
        {
            let mut var13: i32 = 0;
            while var13 < INTRO_CAMERA_PATHS.len() {
                INTRO_CAMERA_PATHS.put(var13, Arr::<i16>::NULL);
                var13 += 1;
            }
        }
        INTRO_CAMERA_PATHS.set(Arr::<Arr<i16>>::NULL);
    }
    u_as_q.set(Arr::<i16>::NULL);
    MAYBE_BRANCH_TABLE_A.set(Arr::<i32>::NULL);
    MAYBE_BRANCH_TABLE_B.set(Arr::<i32>::NULL);
    k_ai_am.set(Arr::<i32>::NULL);
    k_aimage_c.set(Arr::<Image>::NULL);
    u_aai_k.set(Arr::<Arr<i32>>::NULL);
    u_aimage_a.set(Arr::<Image>::NULL);
    u_image_a.set(Image::NULL);
    if !k_aaimage_a.get().is_null() {
        {
            let mut var14: i32 = 0;
            while var14 < k_aaimage_a.len() {
                k_aaimage_a.put(var14, Arr::<Image>::NULL);
                var14 += 1;
            }
        }
        k_aaimage_a.set(Arr::<Arr<Image>>::NULL);
    }
    k_as_p.set(Arr::<i16>::NULL);
    k_i_fS.set(0);
    if !ITEM_PROJECTILES.get().is_null() {
        {
            let mut var15: i32 = 0;
            while var15 < ITEM_PROJECTILES.len() {
                ITEM_PROJECTILES.put(var15, Ref::<race_entity::RaceEntity>::NULL);
                var15 += 1;
            }
        }
        ITEM_PROJECTILES.set(Arr::<Ref<race_entity::RaceEntity>>::NULL);
    }
    if !INTRO_CAMERA_PATHS.get().is_null() {
        {
            let mut var16: i32 = 0;
            while var16 < INTRO_CAMERA_PATHS.len() {
                INTRO_CAMERA_PATHS.put(var16, Arr::<i16>::NULL);
                var16 += 1;
            }
        }
        INTRO_CAMERA_PATHS.set(Arr::<Arr<i16>>::NULL);
    }
    um_ac_219();
}

pub fn load_image_from_pack(var0: i32) -> Image {
    if var0 < 0 {
        return Image::NULL;
    }
    let mut bytes: Arr<i8> = Arr::<i8>::NULL;
    let image: Image = rt::image_create_image_3(
        {
            bytes = game_engine::um_a_74(var0);
            bytes.clone()
        },
        0,
        bytes.len(),
    );
    return image.clone();
}

pub fn get_image_rgb(image: Image, ints: Arr<i32>, var2: i32, mut var3: i32, mut var4: i32, mut var5: i32, var6: i32, var7: i32) {
    image.get_rgb(ints.clone(), 0, var6, 0, 0, var6, var7);
    if ({
        var3 = ({
            var4 = var3 - var6;
            var4
        }) * var7;
        var3
    }) != 0
    {
        {
            let mut var8: i32 = var7 - 1;
            while var8 >= 0 {
                var3 -= var4;
                var5 = var8 * var6;
                for var9 in 0..var6 {
                    ints.put(var5 + var3 + var9, ints.at(var5 + var9));
                    ints.put(var5 + var9, 0);
                }
                var8 -= 1;
            }
        }
    }
}

pub fn um_M_37() {
    match k_i_j.get() {
        0 => {
            um_e_326(true);
            game_engine::map_key(false, 50, 8);
            game_engine::map_key(false, 52, 10);
            game_engine::map_key(false, 54, 12);
            game_engine::map_key(false, 56, 14);
            game_engine::map_key(false, 53, 11);
            um_z_433();
            return;
        }
        1 => {
            hd::add_tracks();
            game_engine::um_a_147(u_str_l.get(), 2);
            game_engine::um_a_144(jstr("/6"));
            game_engine::um_w_425(0);
            let mut var0: i32 = 0;
            u_aas_a.set(Arr::<Arr<i16>>::new({
                var0 = game_engine::read_byte() & 255;
                var0
            }));
            u_as_d.set(Arr::<i16>::new(var0));
            u_as_e.set(Arr::<i16>::new(var0 + 1));
            u_aaab_a.set(Arr::<Arr<Arr<i8>>>::new(var0));
            for var1 in 0..var0 {
                for var2 in 0..1 {
                    u_as_d.get().put(var1 + var2, game_engine::read_short_le() as i16);
                }
            }
            for var3 in 0..var0 {
                let var4: i32 = game_engine::read_byte() & 255;
                u_aas_a.put(var3, Arr::<i16>::new(var4 * 10));
                u_as_e.put(var3, var4 as i16);
                u_aaab_a.put(var3, Arr::<Arr<i8>>::new(var4));
                {
                    let mut var5: i32 = 0;
                    while var5 < u_aas_a.at(var3).len() {
                        if var5 % 10 == 9 {
                            u_aas_a.at(var3).put(var5, game_engine::read_short_le() as i16);
                        } else {
                            u_aas_a.at(var3).put(var5, (game_engine::read_byte() & 255) as i16);
                        }
                        var5 += 1;
                    }
                }
            }
            for var6 in 0..var0 {
                u_as_e.put(var0, (u_as_e.at(var0) as i32 + u_as_e.at(var6) as i32) as i16);
            }
            for var7 in 0..var0 {
                {
                    let mut var8: i32 = 0;
                    while var8 < u_aaab_a.at(var7).len() {
                        let var9: i32 = game_engine::read_byte() & 255;
                        u_aaab_a.at(var7).put(var8, Arr::<i8>::new(var9));
                        for var10 in 0..var9 {
                            u_aaab_a.at(var7).at(var8).put(var10, game_engine::read_byte() as i8);
                        }
                        var8 += 1;
                    }
                }
            }
            u_as_f.set(Arr::<i16>::new((game_engine::read_byte() & 255) << 3));
            {
                let mut var11: i32 = 0;
                while var11 < u_as_f.len() {
                    u_as_f.get().put(var11, read_signed_byte() as i16);
                    var11 += 1;
                }
            }
            let mut var12: i32 = 0;
            u_aas_b.set(Arr::<Arr<i16>>::new({
                var12 = game_engine::read_byte() & 255;
                var12
            }));
            u_as_g.set(Arr::<i16>::new(var12));
            for var13 in 0..var12 {
                for var14 in 0..1 {
                    u_as_g.get().put(var13 + var14, game_engine::read_short_le() as i16);
                }
            }
            for var15 in 0..var12 {
                let var16: i32 = game_engine::read_byte() & 255;
                u_aas_b.put(var15, Arr::<i16>::new(var16 * 3));
                {
                    let mut var17: i32 = 0;
                    while var17 < u_aas_b.at(var15).len() {
                        u_aas_b.at(var15).put(var17, (game_engine::read_byte() & 255) as i16);
                        var17 += 1;
                    }
                }
            }
            let mut var18: i32 = 0;
            u_aab_a.set(Arr::fill(
                {
                    var18 = game_engine::read_byte() & 255;
                    var18
                },
                || Arr::<i8>::new(var12 + 1),
            ));
            u_ab_g.set(Arr::<i8>::new(var18));
            u_ab_h.set(Arr::<i8>::new(var18 * 3));
            u_aab_b.set(Arr::fill(var18, || Arr::<i8>::new(var12 * 3)));
            u_aab_c.set(Arr::<Arr<i8>>::new(var18));
            u_aab_d.set(Arr::<Arr<i8>>::new(var18));
            u_aab_e.set(Arr::<Arr<i8>>::new(var18));
            u_aaai_d.set(Arr::<Arr<Arr<i32>>>::new(var18));
            u_as_h.set(Arr::<i16>::new(var18));
            u_aas_c.set(Arr::<Arr<i16>>::new(var18));
            for var19 in 0..var18 {
                for var20 in 0..1 {
                    u_as_h.get().put(var19 + var20, game_engine::read_short_le() as i16);
                }
            }
            for var21 in 0..var18 {
                for var22 in 0..var12 + 1 {
                    u_aab_a.at(var21).put(var22, game_engine::read_byte() as i8);
                }
            }
            for var23 in 0..var18 {
                u_ab_g.get().put(var23, game_engine::read_byte() as i8);
            }
            for var24 in 0..var18 {
                u_aas_c.put(var24, Arr::<i16>::new(u_ab_g.at(var24) as i32));
                {
                    let mut var25: i32 = 0;
                    while var25 < u_aas_c.at(var24).len() {
                        u_aas_c.at(var24).put(var25, game_engine::read_short_le() as i16);
                        var25 += 1;
                    }
                }
            }
            {
                let mut var26: i32 = 0;
                while var26 < u_ab_h.len() {
                    if var26 == 1 {
                        u_ab_h.get().put(var26, read_signed_byte() as i8);
                    } else {
                        u_ab_h.get().put(var26, game_engine::read_byte() as i8);
                    }
                    var26 += 1;
                }
            }
            for var27 in 0..var18 {
                {
                    let mut var28: i32 = 0;
                    while var28 < u_aab_b.at(var27).len() {
                        if var27 == 1 {
                            u_aab_b.at(var27).put(var28, read_signed_byte() as i8);
                        } else {
                            u_aab_b.at(var27).put(var28, game_engine::read_byte() as i8);
                        }
                        var28 += 1;
                    }
                }
            }
            for var29 in 0..var18 {
                u_aab_c.put(var29, Arr::<i8>::new(u_ab_g.at(var29) as i32 * 3));
                {
                    let mut var30: i32 = 0;
                    while var30 < u_aab_c.at(var29).len() {
                        if var29 == 1 {
                            u_aab_c.at(var29).put(var30, read_signed_byte() as i8);
                        } else {
                            u_aab_c.at(var29).put(var30, game_engine::read_byte() as i8);
                        }
                        var30 += 1;
                    }
                }
            }
            for var31 in 0..var18 {
                u_aab_d.put(var31, Arr::<i8>::new(u_ab_g.at(var31) as i32));
                {
                    let mut var32: i32 = 0;
                    while var32 < u_aab_d.at(var31).len() {
                        u_aab_d.at(var31).put(var32, game_engine::read_byte() as i8);
                        var32 += 1;
                    }
                }
            }
            for var33 in 0..var18 {
                u_aab_e.put(var33, Arr::<i8>::new(u_ab_g.at(var33) as i32));
                {
                    let mut var34: i32 = 0;
                    while var34 < u_aab_e.at(var33).len() {
                        u_aab_e.at(var33).put(var34, game_engine::read_byte() as i8);
                        var34 += 1;
                    }
                }
            }
            for var35 in 0..var18 {
                u_aaai_d.put(var35, Arr::<Arr<i32>>::new(u_ab_g.at(var35) as i32));
                {
                    let mut var36: i32 = 0;
                    while var36 < u_aaai_d.at(var35).len() {
                        let var37: i32 = game_engine::read_byte() & 255;
                        u_aaai_d.at(var35).put(var36, Arr::<i32>::new(var37 * 13));
                        {
                            let mut var38: i32 = 0;
                            while var38 < u_aaai_d.at(var35).at(var36).len() {
                                if var38 % 13 == 11 || var38 % 13 == 12 {
                                    u_aaai_d.at(var35).at(var36).put(var38, game_engine::read_int_le());
                                } else if var38 % 13 == 9 {
                                    u_aaai_d.at(var35).at(var36).put(var38, game_engine::read_short_le());
                                } else {
                                    u_aaai_d.at(var35).at(var36).put(var38, read_signed_byte());
                                }
                                var38 += 1;
                            }
                        }
                        var36 += 1;
                    }
                }
            }
            let mut var39: i32 = 0;
            u_aas_d.set(Arr::<Arr<i16>>::new({
                var39 = game_engine::read_byte() & 255;
                var39
            }));
            u_as_i.set(Arr::<i16>::new(var39));
            for var40 in 0..var39 {
                for var41 in 0..1 {
                    u_as_i.get().put(var40 + var41, game_engine::read_short_le() as i16);
                }
            }
            for var42 in 0..var39 {
                let var43: i32 = game_engine::read_byte() & 255;
                u_aas_d.put(var42, Arr::<i16>::new(var43 * 5));
                {
                    let mut var44: i32 = 0;
                    while var44 < u_aas_d.at(var42).len() {
                        u_aas_d.at(var42).put(var44, (game_engine::read_byte() & 255) as i16);
                        var44 += 1;
                    }
                }
            }
            game_engine::close_pack_stream();
            load_driver_stats();
            EVENT_PARAMS.set(Arr::<Arr<Arr<i32>>>::new(hd::track_count()));
            EVENT_LAP_BONUS.set(Arr::<Arr<Arr<i32>>>::new(hd::track_count()));
            EVENT_LAP_BONUS_COUNT.set(Arr::<Arr<i32>>::new(hd::track_count()));
            EVENT_COLLECTIBLES.set(Arr::<Arr<Arr<i32>>>::new(hd::track_count()));
            EVENT_COLLECTIBLE_COUNT.set(Arr::<Arr<i32>>::new(hd::track_count()));
            EVENT_EXTRA_INTS.set(Arr::<Arr<Arr<i32>>>::new(hd::track_count()));
            EVENT_EXTRA_INT_COUNT.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_NAME_TEXT_IDS.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_B.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_C.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_D.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_E.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_F.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_G.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_H.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_I.set(Arr::<Arr<i32>>::new(hd::track_count()));
            TRACK_INFO_J.set(Arr::<Arr<i32>>::new(hd::track_count()));
            EVENTS_BY_TYPE.set(Arr::<Arr<Arr<i8>>>::new(7));
            let bytes: Arr<i8> = Arr::<i8>::new(u_as_f.len() / 8 * 7);
            let bytes2: Arr<i8> = Arr::<i8>::new(u_as_f.len() / 8 * 7);
            game_engine::um_a_144(jstr("/14"));
            {
                let mut var47: i32 = 0;
                while var47 < u_as_f.len() / 8 {
                    var0 = var47;
                    let mut var48: i32 = 0;
                    if ({
                        var48 = u_as_f.at((var0 << 3) + 1) as i32;
                        var48
                    }) != -1
                    {
                        game_engine::um_w_425(var48);
                        var0 = game_engine::read_byte() & 255;
                        TRACK_NAME_TEXT_IDS.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_B.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_C.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_D.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_E.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_F.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_G.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_H.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_I.put(var48, Arr::<i32>::new(var0));
                        TRACK_INFO_J.put(var48, Arr::<i32>::new(var0));
                        for var49 in 0..var0 {
                            TRACK_NAME_TEXT_IDS.at(var48).put(var49, game_engine::read_short_le());
                            TRACK_INFO_B.at(var48).put(var49, game_engine::read_short_le());
                            TRACK_INFO_C.at(var48).put(var49, game_engine::read_short_le());
                            TRACK_INFO_D.at(var48).put(var49, game_engine::read_byte() & 255);
                            TRACK_INFO_E.at(var48).put(var49, game_engine::read_int_le());
                            TRACK_INFO_F.at(var48).put(var49, read_signed_byte());
                            TRACK_INFO_G.at(var48).put(var49, read_signed_byte());
                            TRACK_INFO_H.at(var48).put(var49, game_engine::read_byte() & 255);
                            TRACK_INFO_I.at(var48).put(var49, game_engine::read_byte() & 255);
                            TRACK_INFO_J.at(var48).put(var49, game_engine::read_byte() & 255);
                        }
                        let var50: i32 = game_engine::read_byte() & 255;
                        EVENT_PARAMS.put(var48, Arr::fill(var50, || Arr::<i32>::new(17)));
                        EVENT_LAP_BONUS.put(var48, Arr::<Arr<i32>>::new(var50));
                        EVENT_LAP_BONUS_COUNT.put(var48, Arr::<i32>::new(var50));
                        EVENT_COLLECTIBLES.put(var48, Arr::<Arr<i32>>::new(var50));
                        EVENT_COLLECTIBLE_COUNT.put(var48, Arr::<i32>::new(var50));
                        EVENT_EXTRA_INTS.put(var48, Arr::<Arr<i32>>::new(var50));
                        EVENT_EXTRA_INT_COUNT.put(var48, Arr::<i32>::new(var50));
                        for var51 in 0..var50 {
                            EVENT_PARAMS.at(var48).at(var51).put(0, game_engine::read_byte() & 255);
                            EVENT_PARAMS.at(var48).at(var51).put(1, read_signed_int());
                            EVENT_PARAMS.at(var48).at(var51).put(2, read_signed_int());
                            EVENT_PARAMS.at(var48).at(var51).put(3, read_signed_int());
                            EVENT_PARAMS.at(var48).at(var51).put(4, game_engine::read_byte() & 255);
                            EVENT_PARAMS.at(var48).at(var51).put(5, game_engine::read_byte() & 255);
                            EVENT_PARAMS.at(var48).at(var51).put(6, read_signed_short());
                            EVENT_PARAMS.at(var48).at(var51).put(7, read_signed_short());
                            EVENT_PARAMS.at(var48).at(var51).put(8, read_signed_byte());
                            EVENT_PARAMS.at(var48).at(var51).put(9, read_signed_byte());
                            EVENT_PARAMS.at(var48).at(var51).put(10, read_signed_byte());
                            EVENT_PARAMS.at(var48).at(var51).put(11, read_signed_byte());
                            EVENT_PARAMS.at(var48).at(var51).put(12, game_engine::read_short_le());
                            EVENT_PARAMS.at(var48).at(var51).put(13, read_signed_byte());
                            EVENT_PARAMS.at(var48).at(var51).put(14, read_signed_byte());
                            EVENT_PARAMS.at(var48).at(var51).put(15, game_engine::read_byte() & 255);
                            EVENT_PARAMS.at(var48).at(var51).put(16, game_engine::read_byte() & 255);
                            var12 = game_engine::read_byte() & 255;
                            EVENT_LAP_BONUS_COUNT.at(var48).put(var51, var12);
                            EVENT_LAP_BONUS.at(var48).put(var51, Arr::<i32>::new(var12 * 3));
                            for var52 in 0..var12 {
                                EVENT_LAP_BONUS.at(var48).at(var51).put(var52 * 3, game_engine::read_short_le());
                                EVENT_LAP_BONUS.at(var48).at(var51).put(var52 * 3 + 1, game_engine::read_byte() & 255);
                                EVENT_LAP_BONUS.at(var48).at(var51).put(var52 * 3 + 2, game_engine::read_short_le());
                            }
                            var18 = game_engine::read_byte() & 255;
                            EVENT_COLLECTIBLE_COUNT.at(var48).put(var51, var18);
                            EVENT_COLLECTIBLES.at(var48).put(var51, Arr::<i32>::new(var18 * 6));
                            for var53 in 0..var18 {
                                EVENT_COLLECTIBLES.at(var48).at(var51).put(var53 * 6, game_engine::read_byte() & 255);
                                EVENT_COLLECTIBLES
                                    .at(var48)
                                    .at(var51)
                                    .put(var53 * 6 + 1, game_engine::read_short_le() as i16 as i32);
                                EVENT_COLLECTIBLES.at(var48).at(var51).put(var53 * 6 + 2, game_engine::read_byte() & 255);
                                EVENT_COLLECTIBLES
                                    .at(var48)
                                    .at(var51)
                                    .put(var53 * 6 + 3, game_engine::read_short_le() as i16 as i32);
                                EVENT_COLLECTIBLES
                                    .at(var48)
                                    .at(var51)
                                    .put(var53 * 6 + 4, game_engine::read_short_le() as i16 as i32);
                                EVENT_COLLECTIBLES.at(var48).at(var51).put(var53 * 6 + 5, 0);
                            }
                            if ({
                                var39 = game_engine::read_byte() & 255;
                                var39
                            }) > 0
                            {
                                for var54 in 0..var39 {
                                    game_engine::read_byte();
                                    game_engine::read_short_le();
                                    game_engine::read_short_le();
                                    game_engine::read_short_le();
                                }
                            }
                            let mut var55: i32 = 0;
                            if ({
                                var55 = game_engine::read_byte() & 255;
                                var55
                            }) > 0
                            {
                                EVENT_EXTRA_INT_COUNT.at(var48).put(var51, var55);
                                EVENT_EXTRA_INTS.at(var48).put(var51, Arr::<i32>::new(var55));
                                for var56 in 0..var55 {
                                    EVENT_EXTRA_INTS.at(var48).at(var51).put(var56, game_engine::read_int_le());
                                }
                            }
                            let var57: i32 = um_E_14(var47);
                            var18 = var51;
                            var12 = var57;
                            var0 = var50;
                            if k_aaas_b.get().is_null() {
                                k_aaas_b.set(Arr::<Arr<Arr<i16>>>::new(hd::track_count()));
                            }
                            if k_aaas_b.at(var12).is_null() {
                                k_aaas_b.put(var12, Arr::<Arr<i16>>::new(var0));
                            }
                            if ({
                                var0 = read_signed_short();
                                var0
                            }) > 0
                            {
                                k_aaas_b.at(var12).put(var18, Arr::<i16>::new(var0));
                                for var58 in 0..var0 {
                                    k_aaas_b.at(var12).at(var18).put(var58, read_signed_short() as i16);
                                }
                            }
                            if EVENT_PARAMS.at(var48).at(var51).at(0) < 7 {
                                bytes.put(var47 * 7 + EVENT_PARAMS.at(var48).at(var51).at(0), 1);
                                bytes2.put(var47 * 7 + EVENT_PARAMS.at(var48).at(var51).at(0), var51 as i8);
                            }
                        }
                    }
                    var47 += 1;
                }
            }
            game_engine::close_pack_stream();
            for var59 in 0..7 {
                let mut var60: i32 = 0;
                {
                    let mut var61: i32 = var59;
                    while var61 < bytes.len() {
                        var60 += bytes.at(var61) as i32;
                        var61 += 7;
                    }
                }
                EVENTS_BY_TYPE.put(var59, Arr::fill(var60, || Arr::<i8>::new(2)));
                let mut var62: i32 = 0;
                {
                    let mut var63: i32 = var59;
                    while var63 < bytes.len() {
                        if bytes.at(var63) as i32 == 1 {
                            EVENTS_BY_TYPE.at(var59).at(var62).put(0, (var63 / 7) as i8);
                            EVENTS_BY_TYPE.at(var59).at(var62).put(1, bytes2.at(var63));
                            var62 += 1;
                        }
                        var63 += 7;
                    }
                }
            }
            init_record_tables();
            if attempt(|| {
                let bytes3: Arr<i8> = game_engine::load_rms(jstr("Sonic_Racing_Time_Attack"));
                if !k_ai_d.get().is_null() {
                    if !bytes3.is_null() && bytes3.at(0) as i32 == k_ai_d.len() {
                        {
                            let mut var65: i32 = 0;
                            while var65 < k_ai_d.len() {
                                k_ai_d.get().put(var65, read_int_le_2(bytes3.clone(), 1 + (var65 << 2)));
                                var65 += 1;
                            }
                        }
                    } else {
                        um_o_397();
                    }
                }
                let bytes4: Arr<i8> = game_engine::load_rms(jstr("Sonic_Racing_Mode_Record"));
                if !k_ai_e.get().is_null() {
                    if !bytes4.is_null() && bytes4.at(0) as i32 == k_ai_e.len() + k_ai_f.len() {
                        {
                            let mut var67: i32 = 0;
                            while var67 < k_ai_e.len() {
                                k_ai_e.get().put(var67, read_int_le_2(bytes4.clone(), 1 + (var67 << 2)));
                                var67 += 1;
                            }
                        }
                        {
                            let mut var68: i32 = 0;
                            while var68 < k_ai_f.len() {
                                k_ai_f.get().put(var68, read_int_le_2(bytes4.clone(), 1 + (var68 << 2) + (k_ai_e.len() << 2)));
                                var68 += 1;
                            }
                        }
                    } else {
                        um_n_391();
                    }
                }
            })
            .is_err()
            {}
            {
                let mut var70: i32 = 0;
                while var70 < u_as_f.len() / 8 {
                    var0 = um_E_14(var70);
                    var39 = game_engine::fixed_divide(u_i_dZ.get(), u_i_dV);
                    game_engine::um_a_144(jstr("/13"));
                    game_engine::um_w_425(var0);
                    if u_aaai_e.get().is_null() {
                        u_aaai_e.set(Arr::fill(hd::track_count(), || Arr::<Arr<i32>>::new(3)));
                    }
                    u_aaai_e.at(var0).put(0, Arr::<i32>::new(36));
                    u_aaai_e.at(var0).put(1, Arr::<i32>::new(36));
                    u_aaai_e.at(var0).put(2, Arr::<i32>::new(36));
                    for var71 in 0..36 {
                        u_aaai_e.at(var0).at(0).put(var71, game_engine::read_short_le());
                        var18 = game_engine::fixed_multiply(read_signed_byte() << device_config::FIXED_POINT_SHIFT, var39);
                        u_aaai_e.at(var0).at(1).put(var71, var18);
                        var18 = game_engine::fixed_multiply(read_signed_byte() << device_config::FIXED_POINT_SHIFT, var39);
                        u_aaai_e.at(var0).at(2).put(var71, var18);
                    }
                    game_engine::close_pack_stream();
                    var70 += 1;
                }
            }
        }
        2 => {
            game_engine::um_a_144(jstr("/10"));
            u_aimage_b.get().put(5, load_image_from_pack(5));
            game_engine::close_pack_stream();
            return;
        }
        3 => {
            if k_i_p.get() == 5 {
                require_menu_sprite_with(1, 1, true, true);
            }
            require_menu_sprite_with(2, 1, true, true);
            require_menu_sprite_with(3, 1, false, false);
            if MENU_SPRITES.at(25).is_null() {
                require_menu_sprite_with(25, 1, false, false);
            }
            require_menu_sprite(10);
            require_menu_sprite(11);
            require_menu_sprite_with(60, 1, true, true);
            require_menu_sprite_with(9, 1, true, true);
            require_menu_sprite(61);
            require_menu_sprite_with(14, 1, false, false);
            require_menu_sprite(30);
            require_menu_sprite(26);
            {
                let mut i: i32 = 0;
                while i < um_h_345() {
                    require_menu_sprite_with(get_driver_sprite_id(i), 1, false, false);
                    require_menu_sprite_with(get_driver_portrait_sprite_id(i), 1, false, false);
                    i += 1;
                }
            }
            MENU_SPRITES.put(8, Ref::<animated_sprite::AnimatedSprite>::NULL);
            require_menu_sprite_with(8, 1, true, true);
            k_i_k.set(0);
            game_engine::um_a_144(jstr("/9"));
            return;
        }
        4 => {
            while k_i_k.get() < hd::menu_sprite_count() && !u_az_a.at(k_i_k.get()) {
                k_i_k.inc();
                k_i_n.inc();
            }
            if k_i_k.get() < hd::menu_sprite_count() {
                um_a_120(k_i_k.get(), false);
                k_i_k.inc();
                k_i_j.dec();
                return;
            }
            k_i_k.set(0);
            return;
        }
        5 => {
            for var73 in 0..=5 {
                let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(61);
                let var75: i32 = var73;
                sprite.um_a_81(0, var75, -1);
            }
            game_engine::close_pack_stream();
            k_i_k.set(0);
            return;
        }
        6 => {
            while k_i_k.get() < hd::menu_sprite_count() && !u_az_a.at(k_i_k.get()) {
                k_i_k.inc();
                k_i_n.inc();
            }
            if k_i_k.get() >= hd::menu_sprite_count() {
                k_i_k.set(0);
                return;
            }
            let var76: i32 = k_i_k.get();
            if k_i_k.get() >= 0 {
                let sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(var76);
                let mut var78: i32 = 0;
                let var79: bool = ({
                    var78 = u_ai_be.at(var76);
                    var78
                }) & 0x10000
                    != 0;
                let var80: bool = var78 & 0x20000 != 0;
                var78 &= 65535;
                {
                    let mut var81: i32 = 0;
                    while var78 >> var81 != 0 {
                        if var78 >> var81 & 1 != 0 && var79 {
                            sprite2.um_a_85(var81, 0, -1, -1);
                        }
                        var81 += 1;
                    }
                }
                if var78 == 0 && var79 {
                    sprite2.um_a_85(0, 0, -1, -1);
                }
                if var79 && var80 {
                    sprite2.um_b_241();
                }
            }
            u_az_a.put(k_i_k.get(), false);
            k_i_k.inc();
            k_i_j.dec();
            return;
        }
        7 => {
            let ints: Arr<i32> = animated_sprite::um_a_127(4, MENU_SPRITES.at(10).um_a_68(0).cast::<Arr<i32>>());
            MENU_SPRITES.at(10).um_a_126(1, ints.clone());
            MENU_SPRITES.at(10).palette_count.inc();
            MENU_SPRITES.at(11).um_a_128(4, MENU_SPRITES.at(11).um_a_68(0).cast::<Arr<i32>>(), 1);
            {
                let mut i2: i32 = 0;
                while i2 < um_h_345() {
                    let mut var84: i32 = 0;
                    if ({
                        var84 = get_driver_portrait_sprite_id(i2);
                        var84
                    }) >= 0
                    {
                        let ints2: Arr<i32> = animated_sprite::um_a_127(4, MENU_SPRITES.at(var84).um_a_68(0).cast::<Arr<i32>>());
                        MENU_SPRITES.at(var84).um_a_126(1, ints2.clone());
                        MENU_SPRITES.at(var84).palette_count.inc();
                    }
                    i2 += 1;
                }
            }
            if !MENU_SPRITES.at(5).is_null() {
                um_b_249(5, 0);
            }
            if !MENU_SPRITES.at(8).is_null() {
                MENU_SPRITES.at(8).um_a_85(0, 0, -1, -1);
                MENU_SPRITES.at(8).um_b_241();
                return;
            }
        }
        8 => {
            let mut i3: i32 = 0;
            while i3 < um_h_345() {
                let mut var87: i32 = 0;
                if ({
                    var87 = get_driver_sprite_id(i3);
                    var87
                }) >= 0
                {
                    unload_menu_sprite(var87);
                }
                i3 += 1;
            }
        }
        9 => {
            return;
        }
        10 => {
            game_engine::um_a_144(jstr("/4"));
            return;
        }
        11 => {
            if u_aol_c.at(2).is_null() {
                u_aol_c.get().put(2, load_sprite_impl(2, 15, 255, true, true));
            }
            if u_aol_c.at(1).is_null() {
                u_aol_c.get().put(1, load_sprite_impl(1, 15, 255, true, true));
                return;
            }
        }
        12 => {
            let mut shorts: Arr<i16> = game_engine::um_a_68(5).cast::<Arr<i16>>();
            u_aol_c.at(2).um_a_215(shorts.clone());
            shorts = game_engine::um_a_68(4).cast::<Arr<i16>>();
            u_aol_c.at(1).um_a_215(shorts.clone());
            return;
        }
        13 => {
            game_engine::close_pack_stream();
            return;
        }
        14 => {
            if u_z_O.get() {
                return;
            }
            game_engine::um_a_144(jstr("/8"));
            return;
        }
        15 => {
            if u_z_O.get() {
                return;
            }
            {
                let mut var89: i32 = 0;
                while var89 < hd::sound_count() {
                    let mut bytes5: Arr<i8> = Arr::<i8>::NULL;
                    if ({
                        bytes5 = game_engine::um_a_74(var89);
                        bytes5.clone()
                    })
                    .len()
                        > 0
                    {
                        u_az_b.put(var89, true);
                        sound_manager::um_a_201(bytes5.clone(), game_engine::u_i_j2.get(), var89, false);
                    } else {
                        u_az_b.put(var89, false);
                    }
                    var89 += 1;
                }
            }
            return;
        }
        16 => {
            if u_z_O.get() {
                return;
            }
            u_z_O.set(true);
            game_engine::close_pack_stream();
        }
        17 => {
            in_game_promotion::um_a_177(
                gloft_sora::INSTANCE.get().into(),
                game_engine::u_oo_a.get().into(),
                device_config::SCREEN_WIDTH.get(),
                device_config::SCREEN_HEIGHT.get(),
            );
            u_ai_bh.assign(Arr::<i32>::new(24)).put(0, 0);
            u_ai_bh.put(1, 21);
            u_ai_bh.put(2, 32);
            u_ai_bh.put(3, 23);
            u_ai_bh.put(4, 24);
            u_ai_bh.put(5, 25);
            u_ai_bh.put(16, 0);
            u_ai_bh.put(18, 25);
            u_ai_bh.put(19, 26);
            u_ai_bh.put(10, 23);
            u_ai_bh.put(12, 24);
            u_ai_bh.put(11, 25);
            return;
        }
        _ => {}
    }
}

pub fn um_h_345() -> i32 {
    return u_as_e.at(u_as_e.len() - 1) as i32;
}

pub fn get_driver_field(mut var0: i32, var1: i32) -> i32 {
    {
        let mut var2: i32 = 0;
        while var2 < u_aas_a.len() {
            let var3: i32 = u_as_e.at(var2) as i32;
            if var0 < var3 {
                return u_aas_a.at(var2).at(var0 * 10 + var1) as i32;
            }
            var0 -= var3;
            var2 += 1;
        }
    }
    return -1;
}

pub fn um_E_14(var0: i32) -> i32 {
    return u_as_f.at(var0 << 3) as i32;
}

pub fn um_F_17(var0: i32) -> i32 {
    return u_as_f.at((var0 << 3) + 2) as i32;
}

pub fn um_G_20(var0: i32) -> i32 {
    return u_as_f.at((var0 << 3) + 3) as i32;
}

pub fn um_H_23(var0: i32) -> i32 {
    return u_as_f.at((var0 << 3) + 7) as i32;
}

pub fn read_rgb_color() -> i32 {
    return -16777216
        | (game_engine::read_byte() & 255) << 16
        | (game_engine::read_byte() & 255 & 255) << 8
        | game_engine::read_byte() & 255 & 255;
}

pub fn read_signed_byte() -> i32 {
    let mut var0: i32 = 0;
    if (({
        var0 = game_engine::read_byte();
        var0
    }) & 128)
        >> 7
        == 1
    {
        var0 = -((!var0 & 127) + 1);
    } else {
        var0 &= 127;
    }
    return var0;
}

pub fn read_signed_short() -> i32 {
    let mut var0: i32 = 0;
    if (({
        var0 = game_engine::read_short_le();
        var0
    }) & 32768)
        >> 15
        == 1
    {
        var0 = -((!var0 & 32767) + 1);
    } else {
        var0 &= 32767;
    }
    return var0;
}

pub fn read_signed_int() -> i32 {
    let mut var0: i32 = 0;
    if (({
        var0 = game_engine::read_int_le();
        var0
    }) & i32::MIN)
        >> 31
        == 1
    {
        var0 = -((!var0 & i32::MAX) + 1);
    } else {
        var0 &= i32::MAX;
    }
    return var0;
}

pub fn um_J_30(mut var0: i32) {
    if u_ai_d.get().is_null() {
        u_ai_d.set(Arr::<i32>::new(10));
    }
    u_i_fG.set(game_engine::FIXED_ONE.get());
    game_engine::um_a_144(jstr("/13"));
    game_engine::um_w_425(var0);
    k_ai_al.set(Arr::<i32>::new(14));
    game_engine::skip_pack_bytes(144);
    k_ai_al.get().put(5, read_rgb_color());
    k_ai_al.get().put(6, read_rgb_color());
    read_rgb_color();
    k_ai_al.get().put(7, read_rgb_color());
    k_ai_al.get().put(8, read_rgb_color());
    k_ai_al.get().put(9, read_rgb_color());
    k_ai_al.get().put(10, read_rgb_color());
    k_i_dI.set(game_engine::read_short_le());
    let mut var1: i32 = 0;
    k_as_j.set(Arr::<i16>::new({
        var1 = game_engine::read_byte() & 255;
        var1
    }));
    for var2 in 0..var1 {
        k_as_j.get().put(var2, game_engine::read_byte() as i16);
    }
    k_ai_al.get().put(2, game_engine::read_short_le());
    k_ai_al.get().put(3, game_engine::read_short_le());
    k_ai_al.get().put(4, game_engine::read_short_le());
    ROAD_HALF_WIDTH.set(game_engine::read_short_le());
    SHOULDER_WIDTH.set(game_engine::read_short_le());
    LANE_DIVISIONS.set(((game_engine::read_byte() as i8 as i32 & 240) >> 4) as i8);
    LANE_WIDTH.set((ROAD_HALF_WIDTH.get() << 1) / LANE_DIVISIONS.get() as i32);
    read_rgb_color();
    MAYBE_OVERLAY_COLOR.set(read_rgb_color());
    k_ai_al.get().put(11, read_rgb_color());
    k_ai_al.get().put(12, read_rgb_color());
    if u_i_fc.assign(game_engine::read_byte() & 255) != 0 {
        {
            let mut var3: i32 = 0;
            while var3 < u_i_fc.get() {
                game_engine::skip_pack_bytes(4);
                var3 += 1;
            }
        }
    }
    u_i_fA.set(game_engine::read_byte() & 255);
    u_i_fB.set(game_engine::read_byte() & 255);
    u_i_fC.set(game_engine::read_byte() & 255);
    u_i_fD.set(game_engine::read_byte() & 255);
    u_i_fE.set(game_engine::read_byte() & 255);
    WEATHER_INTENSITY.set(game_engine::random_range(u_i_fD.get(), u_i_fE.get()));
    u_i_fF.set(u_i_fF.get() + game_engine::random_range(2, 5));
    let mut var4: i32 = 0;
    if ({
        var4 = game_engine::random_range(0, 100);
        var4
    }) < u_i_fA.get()
    {
        u_i_dO.set(2);
    } else if var4 < u_i_fA.get() + u_i_fC.get() {
        u_i_dO.set(3);
    } else if var4 < u_i_fB.get() {
        u_i_dO.set(0);
    } else {
        u_i_dO.set(1);
    }
    u_i_dN.set(game_engine::random_range(50, 150));
    var0 = hd::original(var0);
    if var0 == 7 && u_i_dO.get() == 2 {
        u_i_dO.set(1);
    }
    if var0 == 3 || var0 == 5 {
        u_i_dO.set(0);
    }
    if var0 == 0 {
        u_i_dO.set(1);
    }
    k_ai_al.get().put(13, game_engine::read_byte() & 255);
    if k_i_dR.assign(game_engine::read_short_le()) > 0 {
        k_ai_aK.set(Arr::<i32>::new(k_i_dR.get()));
        k_aaas_a.set(Arr::<Arr<Arr<i16>>>::new(k_i_dR.get()));
        k_aas_f.set(Arr::<Arr<i16>>::new(k_i_dR.get()));
        {
            let mut var5: i32 = 0;
            while var5 < k_i_dR.get() {
                if ({
                    var4 = game_engine::read_byte() & 255;
                    var4
                }) > 0
                {
                    k_aas_f.put(var5, Arr::<i16>::new(var4 << 1));
                    {
                        let mut var6: i32 = 0;
                        while var6 < k_aas_f.at(var5).len() {
                            k_aas_f.at(var5).put(var6, game_engine::read_short_le() as i16);
                            var6 += 1;
                        }
                    }
                }
                k_ai_aK.get().put(var5, game_engine::read_byte() & 255);
                k_aaas_a.put(var5, Arr::<Arr<i16>>::new(k_ai_aK.at(var5)));
                let mut var7: i32 = 0;
                {
                    let mut var8: i32 = 0;
                    while var8 < k_ai_aK.at(var5) {
                        let mut var9: i8 = 0;
                        if ({
                            var9 = game_engine::read_byte() as i8;
                            var9
                        }) as i32
                            == 0
                        {
                            k_aaas_a.at(var5).put(var8, Arr::<i16>::new(4));
                            k_aaas_a.at(var5).at(var8).put(0, var9 as i16);
                            k_aaas_a.at(var5).at(var8).put(1, (game_engine::read_byte() & 255) as i16);
                            k_aaas_a.at(var5).at(var8).put(2, (game_engine::read_byte() & 255) as i16);
                            k_aaas_a.at(var5).at(var8).put(3, (game_engine::read_byte() & 255) as i16);
                            var7 = ((k_aaas_a.at(var5).at(var8).at(1) as i32) << 16)
                                + ((k_aaas_a.at(var5).at(var8).at(2) as i32) << 8)
                                + k_aaas_a.at(var5).at(var8).at(3) as i32;
                        } else if var9 as i32 == 1 {
                            k_aaas_a.at(var5).put(var8, Arr::<i16>::new(9));
                            k_aaas_a.at(var5).at(var8).put(0, var9 as i16);
                            k_aaas_a.at(var5).at(var8).put(2, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(3, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(4, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(5, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(6, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(7, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(8, game_engine::read_short_le() as i16);
                        } else if var9 as i32 == 2 {
                            k_aaas_a.at(var5).put(var8, Arr::<i16>::new(12));
                            k_aaas_a.at(var5).at(var8).put(0, var9 as i16);
                            k_aaas_a.at(var5).at(var8).put(2, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(3, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(4, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(5, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(6, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(7, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(8, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(9, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(10, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(11, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(1, game_engine::read_short_le() as i16);
                            if k_aaas_a.at(var5).at(var8).at(1) as i32 & 4096 != 0 {
                                mark_sprite_for_race_ex(var7 & 255, false, true);
                            }
                        } else if var9 as i32 == 3 {
                            k_aaas_a.at(var5).put(var8, Arr::<i16>::new(9));
                            k_aaas_a.at(var5).at(var8).put(0, var9 as i16);
                            k_aaas_a.at(var5).at(var8).put(2, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(3, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(4, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(5, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(6, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(7, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(8, game_engine::read_short_le() as i16);
                        } else if var9 as i32 == 6 {
                            k_aaas_a.at(var5).put(var8, Arr::<i16>::new(12));
                            k_aaas_a.at(var5).at(var8).put(0, var9 as i16);
                            k_aaas_a.at(var5).at(var8).put(8, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(2, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(3, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(4, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(5, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(6, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(7, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(9, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(1, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(10, game_engine::read_short_le() as i16);
                            k_aaas_a.at(var5).at(var8).put(11, game_engine::read_short_le() as i16);
                            let var10: i32 = k_aaas_a.at(var5).at(var8).at(8) as i32 & 255;
                            let var11: bool = k_aaas_a.at(var5).at(var8).at(10) as i32 > 0;
                            mark_sprite_for_race_ex(var10, var11, false);
                        }
                        var8 += 1;
                    }
                }
                var5 += 1;
            }
        }
    }
    if k_i_dS.assign(game_engine::read_short_le()) > 0 {
        k_ai_aL.set(Arr::<i32>::new(k_i_dS.get()));
        k_ab_j.set(Arr::<i8>::new(k_i_dS.get()));
        k_aai_E.set(Arr::fill(k_i_dS.get(), || Arr::<i32>::new(2)));
        {
            let mut var12: i32 = 0;
            while var12 < k_i_dS.get() {
                k_ai_aL.get().put(var12, game_engine::read_short_le());
                k_ab_j.get().put(var12, game_engine::read_byte() as i8);
                for var13 in 0..2 {
                    k_aai_E.at(var12).put(var13, read_rgb_color());
                }
                var12 += 1;
            }
        }
    }
    if k_i_dT.assign(game_engine::read_byte() & 255) > 0 {
        k_ai_aM.set(Arr::<i32>::new(k_i_dT.get() * 13));
        {
            let mut var14: i32 = 0;
            while var14 < k_i_dT.get() {
                k_ai_aM.get().put(var14 * 13, read_rgb_color());
                k_ai_aM.get().put(var14 * 13 + 1, read_rgb_color());
                k_ai_aM.get().put(var14 * 13 + 2, read_rgb_color());
                k_ai_aM.get().put(var14 * 13 + 5, game_engine::read_byte() & 255);
                k_ai_aM.get().put(var14 * 13 + 6, game_engine::read_byte() & 255);
                k_ai_aM.get().put(var14 * 13 + 7, game_engine::read_short_le());
                k_ai_aM.get().put(var14 * 13 + 8, game_engine::read_byte() & 255);
                k_ai_aM.get().put(var14 * 13 + 9, game_engine::read_byte() & 255);
                k_ai_aM.get().put(var14 * 13 + 10, game_engine::read_byte() & 255);
                k_ai_aM.get().put(var14 * 13 + 11, game_engine::read_byte() & 255);
                k_ai_aM.get().put(var14 * 13 + 12, game_engine::read_byte() & 255);
                var14 += 1;
            }
        }
    }
    if k_i_dV.assign(game_engine::read_short_le()) > 0 {
        k_ab_l.set(Arr::<i8>::new(k_i_dV.get()));
        k_as_m.set(Arr::<i16>::new(k_i_dV.get()));
        {
            let mut var15: i32 = 0;
            while var15 < k_i_dV.get() {
                k_ab_l.get().put(var15, game_engine::read_byte() as i8);
                k_as_m.get().put(var15, game_engine::read_short_le() as i16);
                var15 += 1;
            }
        }
    }
    SEGMENT_COUNT.set(game_engine::read_short_le());
    OBJECT_SLOTS_PER_SEGMENT.set(game_engine::read_byte() & 255);
    k_ai_al.get().put(0, read_signed_byte());
    u_i_eW.set(read_signed_short());
    u_i_eU.set(-1);
    u_ai_bf.set(Arr::<i32>::new(3));
    {
        let mut var16: i32 = 0;
        while var16 < u_ai_bf.len() {
            u_ai_bf.get().put(var16, milli_to_fixed((game_engine::read_byte() & 255) * 1000));
            var16 += 1;
        }
    }
    SEGMENT_CURVE.set(Arr::<i32>::new(SEGMENT_COUNT.get()));
    SEGMENT_SLOPE.set(Arr::<i32>::new(SEGMENT_COUNT.get()));
    SEGMENT_ROAD_FLAGS.set(Arr::<i8>::new(SEGMENT_COUNT.get()));
    {
        let mut var17: i32 = 0;
        while var17 < SEGMENT_COUNT.get() {
            if ({
                var0 = game_engine::read_byte();
                var0
            }) > 127
            {
                var0 -= 256;
            }
            SEGMENT_CURVE.put(var17, var0 * game_engine::ANGLE_FULL_CIRCLE / 360);
            if ({
                var1 = ({
                    var0 = game_engine::read_short_le();
                    var0
                }) >> 7
                    & 31;
                var1
            }) > 15
            {
                var1 -= 32;
            }
            SEGMENT_SLOPE.get().put(var17, game_engine::fixed_to_int(var1 * game_engine::ANGLE_FULL_CIRCLE / 360 * u_i_fG.get()));
            var1 = var0 & 127;
            SEGMENT_ROAD_FLAGS.put(var17, var1 as i8);
            var17 += 1;
        }
    }
    game_engine::read_short_le();
    game_engine::read_short_le();
    game_engine::read_short_le();
    game_engine::read_short_le();
    game_engine::read_short_le();
    game_engine::read_byte();
    if ({
        var0 = read_signed_short();
        var0
    }) > 0
    {
        k_as_i.set(Arr::<i16>::new(var0));
        {
            let mut i: i32 = 0;
            while i < var0 {
                k_as_i.get().put(post_inc(&mut i), read_signed_short() as i16);
                k_as_i.get().put(post_inc(&mut i), read_signed_short() as i16);
                k_as_i.get().put(post_inc(&mut i), read_signed_short() as i16);
                k_as_i.get().put(post_inc(&mut i), read_signed_short() as i16);
                k_as_i.get().put(post_inc(&mut i), read_signed_short() as i16);
                k_as_i.get().put(post_inc(&mut i), read_signed_short() as i16);
            }
        }
    }
    if ({
        var0 = game_engine::read_short_le();
        var0
    }) > 0
    {
        TRACK_LONG_TABLE_A.set(Arr::<i32>::new(var0));
        {
            let mut var19: i32 = 0;
            while var19 < TRACK_LONG_TABLE_A.len() {
                TRACK_LONG_TABLE_A.get().put(var19, game_engine::read_int_le());
                var19 += 1;
            }
        }
    }
    if ({
        var0 = game_engine::read_short_le();
        var0
    }) > 0
    {
        TRACK_LONG_PAIR_TABLE.set(Arr::<i32>::new(var0 << 1));
        {
            let mut var20: i8 = 0;
            while (var20 as i32) < TRACK_LONG_PAIR_TABLE.len() {
                TRACK_LONG_PAIR_TABLE.get().put(var20 as i32, game_engine::read_int_le());
                TRACK_LONG_PAIR_TABLE.get().put(var20 as i32 + 1, game_engine::read_int_le());
                var20 = (var20 as i32 + 2) as i8;
            }
        }
    }
    k_ai_aN.set(Arr::<i32>::new(SEGMENT_COUNT.get()));
    k_ai_aO.set(Arr::<i32>::new(SEGMENT_COUNT.get()));
    {
        let mut var21: i32 = 0;
        while var21 < SEGMENT_COUNT.get() {
            k_ai_aN.get().put(var21, game_engine::read_byte() & 255);
            k_ai_aO.get().put(var21, game_engine::read_byte() & 255);
            var21 += 1;
        }
    }
    k_i_dU.set(game_engine::read_short_le());
    k_ab_k.set(Arr::<i8>::new(SEGMENT_COUNT.get()));
    {
        let mut var22: i32 = 0;
        while var22 < SEGMENT_COUNT.get() {
            k_ab_k.get().put(var22, game_engine::read_byte() as i8);
            var22 += 1;
        }
    }
    if game_engine::read_short_le() == SEGMENT_COUNT.get() {
        if u_ab_u.get().is_null() || u_ab_u.len() != SEGMENT_COUNT.get() {
            u_ab_u.set(Arr::<i8>::NULL);
            u_ab_u.set(Arr::<i8>::new(SEGMENT_COUNT.get()));
        }
        {
            let mut var23: i32 = 0;
            while var23 < SEGMENT_COUNT.get() {
                u_ab_u.get().put(var23, game_engine::read_byte() as i8);
                var23 += 1;
            }
        }
    }
    if ({
        var0 = game_engine::read_short_le();
        var0
    }) > 0
    {
        for var24 in 0..var0 {
            game_engine::read_byte();
        }
    }
    SEGMENT_ROADSIDE_IMAGE.set(Arr::<i8>::new(SEGMENT_COUNT.get() << 1));
    {
        let mut var25: i32 = 0;
        while var25 < SEGMENT_COUNT.get() {
            SEGMENT_ROADSIDE_IMAGE.get().put(var25 << 1, game_engine::read_byte() as i8);
            SEGMENT_ROADSIDE_IMAGE.get().put((var25 << 1) + 1, game_engine::read_byte() as i8);
            var25 += 1;
        }
    }
    k_as_n.set(Arr::<i16>::new({
        var0 = SEGMENT_COUNT.get() * OBJECT_SLOTS_PER_SEGMENT.get();
        var0
    }));
    for var26 in 0..var0 {
        k_as_n.get().put(var26, game_engine::read_short_le() as i16);
    }
    k_ab_m.set(Arr::<i8>::new(SEGMENT_COUNT.get()));
    k_ab_n.set(Arr::<i8>::new(SEGMENT_COUNT.get()));
    k_ai_aP.set(Arr::<i32>::new(SEGMENT_COUNT.get()));
    k_ab_o.set(Arr::<i8>::new(SEGMENT_COUNT.get()));
    {
        let mut var27: i32 = 0;
        while var27 < SEGMENT_COUNT.get() {
            k_ab_o.get().put(var27, game_engine::read_byte() as i8);
            var27 += 1;
        }
    }
    k_ab_p.set(Arr::<i8>::new(SEGMENT_COUNT.get()));
    {
        let mut var28: i32 = 0;
        while var28 < SEGMENT_COUNT.get() {
            k_ab_p.get().put(var28, game_engine::read_byte() as i8);
            var28 += 1;
        }
    }
    if ({
        var1 = game_engine::read_byte() & 255;
        var1
    }) > 0
    {
        INTRO_CAMERA_PATHS.set(Arr::<Arr<i16>>::new(var1));
        for var29 in 0..var1 {
            INTRO_CAMERA_PATHS.get().put(var29, Arr::<i16>::new((game_engine::read_byte() & 255) << 2));
            {
                let mut var30: i32 = 0;
                while var30 < INTRO_CAMERA_PATHS.at(var29).len() {
                    INTRO_CAMERA_PATHS.at(var29).put(var30, read_signed_short() as i16);
                    var30 += 1;
                }
            }
        }
    }
    if ({
        var0 = game_engine::read_short_le();
        var0
    }) > 0
    {
        if IS_TUTORIAL_RACE.get() {
            u_as_q.set(Arr::<i16>::new(var0 * 3));
            for var31 in 0..var0 {
                var1 = var31 * 3;
                u_as_q.get().put(var1, game_engine::read_short_le() as i16);
                u_as_q.get().put(var1 + 1, (game_engine::read_byte() & 255) as i16);
                u_as_q.get().put(var1 + 2, (game_engine::read_byte() & 255) as i16);
            }
        } else {
            game_engine::skip_pack_bytes(var0 << 2);
        }
    } else {
        IS_TUTORIAL_RACE.set(false);
    }
    u_i_eN.set(read_signed_byte());
    u_i_eO.set(game_engine::read_byte() & 255);
    u_i_eR.set(u_i_eP.assign(read_signed_short()));
    if ({
        var0 = read_signed_short();
        var0
    }) > 0
    {
        MAYBE_BRANCH_TABLE_A.set(Arr::<i32>::new(var0 << 2));
        {
            let mut var32: i8 = 0;
            while (var32 as i32) < var0 {
                MAYBE_BRANCH_TABLE_A.get().put(var32 as i32, read_signed_short());
                MAYBE_BRANCH_TABLE_A.get().put(var32 as i32 + 1, read_signed_short());
                MAYBE_BRANCH_TABLE_A.get().put(var32 as i32 + 2, read_signed_short());
                MAYBE_BRANCH_TABLE_A.get().put(var32 as i32 + 3, read_signed_short());
                var32 = (var32 as i32 + 4) as i8;
            }
        }
    }
    if ({
        var0 = read_signed_short();
        var0
    }) > 0
    {
        MAYBE_BRANCH_TABLE_B.set(Arr::<i32>::new(var0 << 2));
        {
            let mut var33: i8 = 0;
            while (var33 as i32) < var0 {
                MAYBE_BRANCH_TABLE_B.get().put(var33 as i32, read_signed_short());
                MAYBE_BRANCH_TABLE_B.get().put(var33 as i32 + 1, read_signed_short());
                MAYBE_BRANCH_TABLE_B.get().put(var33 as i32 + 2, read_signed_short());
                MAYBE_BRANCH_TABLE_B.get().put(var33 as i32 + 3, read_signed_short());
                var33 = (var33 as i32 + 4) as i8;
            }
        }
    }
    game_engine::close_pack_stream();
}

pub fn um_j_365(var0: i32) -> i32 {
    let mut var1: i32 = 0;
    return (({
        var1 = SEGMENT_SLOPE.at(var0);
        var1
    }) << device_config::FIXED_POINT_SHIFT)
        / u_i_fG.get();
}

pub fn um_a_214(
    ints: Arr<i32>,
    images: Arr<Image>,
    var2: i32,
    mut var3: i32,
    var4: i32,
    var5: i32,
    var6: i32,
    var7: i32,
    var8: i32,
) {
    let mut var9: i32 = 50;
    let mut var10: i32 = 0;
    while var9 <= 1600 {
        let mut var11: i32 = 0;
        if var9 >= var5 {
            var11 = -((var9 - var5 << 7) / (1600 - var5));
        } else if var9 <= var4 {
            var11 = (var9 - var4 << 6) / (50 - var4);
        }
        var3 = ({
            var3 = 0x3e800 / var9;
            var3
        }) * (u_i_cv.get() - 1)
            / var6
            % u_i_cv.get();
        let var12: i32 = var11;
        let var13: i32 = var8;
        let var14: i32 = var7;
        let var15: bool = true;
        let var16: i32 = var3;
        let var17: i32 = var9;
        let ints2: Arr<i32> = u_ai_r.get();
        let ints3: Arr<i32> = ints.clone();
        let var20: i32 = (u_i_cu.get() << 8) / var17;
        for var21 in 0..1 {
            let mut var22: i32 = var16 + var21;
            while var22 >= u_i_cv.get() {
                var22 -= u_i_cv.get();
            }
            var22 = u_i_cu.get() * var22 << 8;
            let var23: i32 = var21 * var17;
            for var24 in 0..var17 {
                let mut var25: i32 = ints3.at(var22 >> 8);
                if ((var22 >> 8) + 1) % u_i_cu.get() != 0 {
                    let mut var26: i32 = 0;
                    var25 = blend_colors(
                        {
                            var26 = ints3.at((var22 >> 8) + 1);
                            var26
                        },
                        var25,
                        var22 & 255,
                    );
                }
                let mut var27: i32 = var12;
                var25 = var25;
                let mut var28: i32 = 0;
                var27 = ({
                    var28 = var27 * 255;
                    var28
                }) >> 8;
                let mut var29: i32 = (var25 >> 16 & 255) + var27;
                let mut var30: i32 = (var25 >> 8 & 255) + var27;
                var25 = (var25 & 255) + var27;
                if var29 < 0 {
                    var29 = 0;
                } else if var29 > 255 {
                    var29 = 255;
                }
                if var30 < 0 {
                    var30 = 0;
                } else if var30 > 255 {
                    var30 = 255;
                }
                if var25 < 0 {
                    var25 = 0;
                } else if var25 > 255 {
                    var25 = 255;
                }
                var25 = -16777216 + (var29 << 16) + (var30 << 8) + var25;
                if var13 != 0 {
                    var25 = blend_colors(var14, var25, var13);
                }
                ints2.put(var23 + var24, var25);
                var22 += var20;
            }
        }
        images.put(post_inc(&mut var10), rt::image_create_rgb_image_4(u_ai_r.get(), var9, 1, false));
        var9 += 8;
    }
}

pub fn init_record_tables() {
    k_ai_d.set(Arr::<i32>::new(EVENTS_BY_TYPE.at(1).len() * 3));
    k_ai_e.set(Arr::<i32>::new(EVENTS_BY_TYPE.at(4).len()));
    k_ai_f.set(Arr::<i32>::new(EVENTS_BY_TYPE.at(5).len()));
    {
        let mut var0: i32 = 0;
        while var0 < EVENTS_BY_TYPE.at(1).len() {
            for var1 in 0..3 {
                k_ai_d.put(
                    var0 * 3 + var1,
                    EVENT_PARAMS
                        .at(EVENTS_BY_TYPE.at(1).at(var0).at(0) as i32)
                        .at(EVENTS_BY_TYPE.at(1).at(var0).at(1) as i32)
                        .at(var1 + 1),
                );
            }
            var0 += 1;
        }
    }
    {
        let mut var2: i32 = 0;
        while var2 < EVENTS_BY_TYPE.at(4).len() {
            k_ai_e.put(
                var2,
                EVENT_PARAMS.at(EVENTS_BY_TYPE.at(4).at(var2).at(0) as i32).at(EVENTS_BY_TYPE.at(4).at(var2).at(1) as i32).at(1),
            );
            var2 += 1;
        }
    }
    {
        let mut var3: i32 = 0;
        while var3 < EVENTS_BY_TYPE.at(5).len() {
            k_ai_f.put(
                var3,
                EVENT_PARAMS.at(EVENTS_BY_TYPE.at(5).at(var3).at(0) as i32).at(EVENTS_BY_TYPE.at(5).at(var3).at(1) as i32).at(1),
            );
            var3 += 1;
        }
    }
}

pub fn set_popup_title(var0: i32) {
    um_g_343(var0, -1);
}

pub fn um_g_343(var0: i32, var1: i32) {
    u_i_cw.set(var0);
    u_i_cx.set(var1);
}

pub fn draw_popup_headline(var0: i32, var1: i32) {
    if u_i_cw.get() >= 0 {
        let ints: Arr<i32> = Arr::<i32>::new(4);
        MENU_SPRITES.at(4).um_a_112(u_i_cy.get(), 1, ints.clone(), 0);
        u_aol_c.at(2).um_a_72(1);
        let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
        let graphics: Graphics = game_engine::GRAPHICS.get();
        let text: JStr = game_engine::um_b_244(u_i_cw.get());
        let var6: i32 = var0 + ints.at(0);
        let var7: i32 = var1 + ints.at(1);
        let var8: i32 = var6;
        let text2: JStr = text.clone();
        let g: Graphics = graphics.clone();
        sprite.um_a_166(g.clone(), text2.clone(), var8, var7, 17, true);
    }
}

pub fn um_i_361(var0: i32, var1: i32) {
    let ints: Arr<i32> = Arr::<i32>::new(4);
    MENU_SPRITES.at(4).um_a_112(u_i_cy.get(), 0, ints.clone(), 0);
    if GAME_STATE.get() == 35
        || GAME_STATE.get() == 9
        || GAME_STATE.get() == 33
        || GAME_STATE.get() == 34
        || GAME_STATE.get() == 8
        || GAME_STATE.get() == 7
    {
        game_engine::set_translucent_fill_color(-1156579328);
        game_engine::fill_rect_translucent(
            game_engine::GRAPHICS.get(),
            0,
            0,
            device_config::SCREEN_WIDTH.get(),
            device_config::SCREEN_HEIGHT.get(),
        );
    }
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(4);
    let mut var4: i32 = u_i_cy.get();
    let graphics: Graphics = game_engine::GRAPHICS.get();
    sprite.um_a_163(graphics.clone(), var4, var0, var1, 0, 0, 0);
    if !u_ai_ag.get().is_null() {
        let length: i32 = u_ai_ag.len();
        let var7: i32 = MENU_SPRITES.at(63).um_g_339(3);
        var4 = MENU_SPRITES.at(63).um_f_330(3);
        for var8 in 0..length {
            sprite = MENU_SPRITES.at(63);
            let var9: i32 = var0 - (var4 >> 1);
            let var10: i32 = var1 + ints.at(1) + var7 * var8;
            let var11: i32 = var9;
            let graphics2: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics2.clone(), 3, var11, var10, 0, 0, 0);
        }
    }
}

pub fn km_d_557(var0: i32, mut var1: i32, mut var2: i32) {
    um_i_361(var1, var2);
    draw_popup_headline(var1, var2);
    let ints: Arr<i32> = Arr::<i32>::new(4);
    MENU_SPRITES.at(4).um_a_112(u_i_cy.get(), 0, ints.clone(), 0);
    let length: i32 = u_ai_ag.len();
    let var5: i32 = MENU_SPRITES.at(63).um_g_339(3);
    let var6: i32 = MENU_SPRITES.at(63).um_f_330(3);
    var1 -= var6 >> 1;
    var2 += ints.at(1);
    MENU_SPRITES.at(4).um_a_112(u_i_cy.get(), 1, ints.clone(), 0);
    for var7 in 0..length {
        u_aol_c.at(1).um_a_72(1);
        if var7 == var0 && u_z_z.get() {
            let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(63);
            let var9: i32 = var2 + var7 * var5;
            let var10: i32 = var1;
            let graphics: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_163(graphics.clone(), 2, var10, var9, 0, 0, 0);
            u_aol_c.at(1).um_a_72(2);
        }
        let sprite2: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(1);
        let graphics2: Graphics = game_engine::GRAPHICS.get();
        let text: JStr = game_engine::um_b_244(u_ai_ag.at(var7));
        let var15: i32 = SCREEN_CENTER_X.get() + -4;
        let var16: i32 = var2 + var7 * var5 + (var5 >> 1);
        let var17: i32 = var15;
        let text2: JStr = text.clone();
        let g: Graphics = graphics2.clone();
        sprite2.um_a_166(g.clone(), text2.clone(), var17, var16, 3, true);
    }
}

pub fn um_O_41() {
    u_z_P.set(false);
    um_p_404(0);
    let var0: i32 = if u_z_ao.get() { 6 } else { 7 };
    let var1: bool = false;
    let var2: i32 = var0;
    let var3: bool = false;
    um_a_109(0, var2, var1, 0);
    um_c_285(-1, -1);
    um_v_421();
    u_ox_a
        .assign({
            let o_ = sound_manager::SoundManager::alloc();
            o_.init_3(MENU_SPRITES.at(15), race_hud_layout::k_i_j.get(), race_hud_layout::k_i_k.get());
            o_
        })
        .um_a_78(0, 1);
    u_i_cA.set(0);
}

pub fn get_curve_run_sum(var0: i32) -> i32 {
    let mut var1: i32 = 0;
    let mut var2: i32 = var0;
    if SEGMENT_CURVE.at(var0) == 0 {
        return 0;
    }
    while SEGMENT_CURVE.at(var0) * SEGMENT_CURVE.at(var2) > 0 {
        var1 += SEGMENT_CURVE.at(var2);
        if ({
            var2 = (var2 + 1) % SEGMENT_COUNT.get();
            var2
        }) == var0
        {
            break;
        }
    }
    return var1;
}

pub fn get_road_palette_value(mut var0: i32, var1: i32, var2: i32) -> i32 {
    var0 = if var0 == 2 { k_ai_aN.at(var1) } else { k_ai_aO.at(var1) };
    return k_ai_aM.at(var0 * 13 + var2);
}

pub fn um_b_245(var0: i32) -> Ref<race_entity::RaceEntity> {
    {
        let mut var1: i32 = 0;
        while var1 < RACERS.len() {
            if var0 == RACERS.at(var1).racer_id.get() {
                return RACERS.at(var1);
            }
            var1 += 1;
        }
    }
    return Ref::<race_entity::RaceEntity>::NULL;
}

pub fn um_d_302(var0: i32) -> Ref<race_entity::RaceEntity> {
    {
        let mut var1: i32 = 0;
        while var1 < RACERS.len() {
            if var0 == RACERS.at(var1).character_type.get() {
                return RACERS.at(var1);
            }
            var1 += 1;
        }
    }
    return Ref::<race_entity::RaceEntity>::NULL;
}

pub fn um_L_36(mut var0: i32) {
    let mut var1: i32 = milli_to_fixed(100);
    if var0 > var1 {
        var0 = var1;
    }
    var1 = PLAYER_RACER.get().segment_index.get();
    IS_SHARP_CURVE_AHEAD.set(false);
    if SEGMENT_CURVE.at(var1) != 0 {
        let mut var2: i32 = 0;
        if ({
            var2 = get_curve_run_sum(var1);
            var2
        }) < 0
        {
            var2 = -var2;
        }
        if var2 > SHARP_CURVE_ANGLE {
            IS_SHARP_CURVE_AHEAD.set(true);
        }
    }
    var1 = var0;
    PLAYER_RACER.get().um_c_282(var1);
    let mut var3: i32 = if PLAYER_RACER.get().lap.get() - 1 < 0 {
        0
    } else {
        (PLAYER_RACER.get().lap.get() - 1) * SEGMENT_COUNT.get() + PLAYER_RACER.get().segment_index.get()
    };
    let mut var4: i32 = u_i_fg.get();
    if var3 <= 20 {
        u_i_fg.set(0);
    } else if var3 <= TOTAL_SEGMENTS.get() / 3 {
        u_i_fg.set(1);
    } else if var3 <= (TOTAL_SEGMENTS.get() << 1) / 3 {
        u_i_fg.set(2);
    } else {
        u_i_fg.set(3);
    }
    if u_i_fg.get() != var4 {
        u_j_d.set(-1);
    }
    if u_i_fg.get() != 0 {
        {
            let mut var5: i32 = 0;
            while var5 < RACERS.len() - 1 {
                let mut racer: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
                if !({
                    racer = RACERS.at(var5);
                    racer.clone()
                })
                .same(&PLAYER_RACER.get())
                {
                    if racer.ai_pace_mode.get() == 2 && racer.race_position.get() > PLAYER_RACER.get().race_position.get() {
                        racer.um_e_320(4);
                    }
                    if racer.ai_pace_mode.get() == 3 && racer.race_position.get() < PLAYER_RACER.get().race_position.get() {
                        racer.um_e_320(4);
                    }
                }
                var5 += 1;
            }
        }
    }
    'label289: {
        'sw3: {
            'case3_4: {
                'case3_3: {
                    'case3_2: {
                        'case3_1: {
                            'case3_0: {
                                match u_i_fg.get() {
                                    0 => break 'case3_0,
                                    1 => break 'case3_1,
                                    2 => break 'case3_2,
                                    3 => break 'case3_3,
                                    _ => break 'case3_4,
                                }
                            }
                            if u_j_d.get() < 0 {
                                u_j_d.set(game_engine::u_i_c2.get() as i64);
                                u_i_fh.set(PLAYER_RACER.get().race_position.get());
                                km_aE_322(1);
                            } else if game_engine::u_i_c2.get() as i64 - u_j_d.get() > 3500 {
                                u_i_fh.set(PLAYER_RACER.get().race_position.get());
                                u_j_d.set(game_engine::u_i_c2.get() as i64);
                            }
                            break 'label289;
                        }
                        if u_j_d.get() >= 0 {
                            if game_engine::u_i_c2.get() as i64 - u_j_d.get() > 3500 {
                                if PLAYER_RACER.get().race_position.get() >= u_i_fh.get()
                                    && PLAYER_RACER.get().race_position.get() != 0
                                {
                                    if PLAYER_RACER.get().race_position.get() > u_i_fh.get()
                                        || PLAYER_RACER.get().race_position.get() == RACERS.len() - 1
                                    {
                                        assign_slow_down_to_racer_ahead();
                                    }
                                } else {
                                    assign_catch_up_to_racer_behind();
                                }
                                u_i_fh.set(PLAYER_RACER.get().race_position.get());
                                u_j_d.set(game_engine::u_i_c2.get() as i64);
                            }
                            break 'label289;
                        }
                        u_i_fh.set(PLAYER_RACER.get().race_position.get());
                        u_j_d.set(game_engine::u_i_c2.get() as i64);
                        break 'sw3;
                    }
                    if u_j_d.get() < 0 {
                        u_j_d.set(game_engine::u_i_c2.get() as i64);
                        u_i_fh.set(PLAYER_RACER.get().race_position.get());
                    } else if game_engine::u_i_c2.get() as i64 - u_j_d.get() > 2500 {
                        if PLAYER_RACER.get().race_position.get() >= u_i_fh.get() && PLAYER_RACER.get().race_position.get() != 0 {
                            assign_slow_down_to_racer_ahead();
                        } else {
                            assign_catch_up_to_racer_behind();
                        }
                        u_i_fh.set(PLAYER_RACER.get().race_position.get());
                        u_j_d.set(game_engine::u_i_c2.get() as i64);
                    }
                    break 'label289;
                }
                if u_j_d.get() >= 0 {
                    if game_engine::u_i_c2.get() as i64 - u_j_d.get() > 1500 {
                        if PLAYER_RACER.get().race_position.get() == RACERS.len() - 1 {
                            assign_slow_down_to_racer_ahead();
                            break 'label289;
                        }
                        break 'sw3;
                    }
                } else {
                    u_j_d.set(game_engine::u_i_c2.get() as i64);
                    u_i_fh.set(PLAYER_RACER.get().race_position.get());
                }
            }
            break 'label289;
        }
        km_aE_322(4);
    }
    {
        let mut var7: i32 = 0;
        while var7 < RACERS.len() {
            if !RACERS.at(var7).same(&PLAYER_RACER.get()) {
                RACERS.at(var7).um_c_282(var1);
            }
            var7 += 1;
        }
    }
    race_effects::maybe_spawn_timed_event();
    let mut item_projectiles2: Arr<Ref<race_entity::RaceEntity>> = ITEM_PROJECTILES.get();
    for var9 in 0..item_projectiles2.len() {
        if item_projectiles2.at(var9).is_active.get() {
            item_projectiles2.at(var9).um_d_303(var1);
            if item_projectiles2.at(var9).u_i_L.get() != 11 {
                item_projectiles2.at(var9).update_timers(var1);
            }
        }
    }
    item_projectiles2 = ITEM_PROJECTILES.get();
    for var10 in 0..item_projectiles2.len() {
        if item_projectiles2.at(var10).is_active.get() && item_projectiles2.at(var10).k_i_T.get() == 0 {
            if item_projectiles2.at(var10).u_i_L.get() != 11 {
                item_projectiles2.at(var10).um_a_188(false);
            }
            {
                let mut var11: i32 = 0;
                while var11 < RACERS.len() {
                    let racer2: Ref<race_entity::RaceEntity> = item_projectiles2.at(var10);
                    let racer3: Ref<race_entity::RaceEntity> = RACERS.at(var11);
                    if i32::wrapping_abs(racer2.segment_index.get() - racer3.segment_index.get()) <= 1
                        && item_projectiles2.at(var10).k_i_aL.get() != RACERS.at(var11).racer_id.get()
                    {
                        var3 = RACERS.at(var11).hitbox_widths.at(5) + item_projectiles2.at(var10).hitbox_widths.at(5);
                        var4 = i32::wrapping_abs({
                            var4 = item_projectiles2.at(var10).lateral_position.get() - RACERS.at(var11).lateral_position.get();
                            var4
                        });
                        if item_projectiles2.at(var10).u_i_L.get() == 3
                            && item_projectiles2.at(var10).projectile_target_id.get() == RACERS.at(var11).racer_id.get()
                            && (var4 < var3 || item_projectiles2.at(var10).projectile_direction.get() != 0)
                        {
                            if item_projectiles2.at(var10).projectile_direction.get() != 0 {
                                PLAYER_RACER.get().u_i_J.set(0x64000);
                            }
                            if item_projectiles2.at(var10).k_i_aL.get() == PLAYER_RACER.get().racer_id.get() {
                                k_z_i.set(true);
                                um_a_109(0, 11, false, 0);
                            }
                            if SELECTED_EVENT_CATEGORY.get() == 6 {
                                if TUTORIAL_STEP.get() == 5 || TUTORIAL_STEP.get() == 6 {
                                    RACERS.at(var11).apply_hit(16384, 0, Ref::<race_entity::RaceEntity>::NULL);
                                    if !RACERS.at(var11).u_z_k.get() {
                                        RACERS.at(var11).u_z_k.set(true);
                                        RACERS.at(var11).height_above_ground.set(0);
                                        RACERS.at(var11).u_i_at.set(6);
                                    }
                                    if TUTORIAL_STEP.get() == 5 && item_projectiles2.at(var10).projectile_direction.get() == 0
                                        || TUTORIAL_STEP.get() == 6 && item_projectiles2.at(var10).projectile_direction.get() != 0
                                    {
                                        IS_FIRE_HELD_AT_START.set(TUTORIAL_STEP_DONE_TIME);
                                    }
                                }
                            } else if RACERS.at(var11).power_state.get() != 1
                                && RACERS.at(var11).power_state.get() != 32
                                && RACERS.at(var11).power_state.get() != 4
                            {
                                RACERS.at(var11).apply_hit(16384, 0, Ref::<race_entity::RaceEntity>::NULL);
                                RACERS.at(var11).u_op_e.get().um_a_85(34, 0, 4200, 1);
                                if !RACERS.at(var11).u_z_k.get() {
                                    RACERS.at(var11).u_z_k.set(true);
                                    RACERS.at(var11).height_above_ground.set(0);
                                    RACERS.at(var11).u_i_at.set(6);
                                }
                            }
                            item_projectiles2.at(var10).deactivate();
                            break;
                        }
                        if (item_projectiles2.at(var10).u_i_L.get() == 6 || item_projectiles2.at(var10).u_i_L.get() == 0)
                            && var4 < var3
                        {
                            if RACERS.at(var11).power_state.get() != 1
                                && RACERS.at(var11).power_state.get() != 32
                                && RACERS.at(var11).power_state.get() != 4
                            {
                                if RACERS.at(var11).u_i_N.get() != -1 {
                                    RACERS.at(var11).um_b_274(true);
                                } else {
                                    RACERS.at(var11).apply_hit(16384, 0, Ref::<race_entity::RaceEntity>::NULL);
                                    if !RACERS.at(var11).u_z_k.get() {
                                        RACERS.at(var11).u_z_k.set(true);
                                        RACERS.at(var11).height_above_ground.set(0);
                                        RACERS.at(var11).u_i_at.set(6);
                                    }
                                }
                                if item_projectiles2.at(var10).k_i_aL.get() == PLAYER_RACER.get().racer_id.get() {
                                    um_a_109(0, 11, false, 0);
                                }
                            }
                            item_projectiles2.at(var10).deactivate();
                            break;
                        }
                    }
                    var11 += 1;
                }
            }
        }
    }
    race_effects::update_effects(var0);
    race_effects::toggle_popup_height();
    if !IS_RACE_FINISHED.get() {
        let mut var14: i32 = 0;
        if RACE_EVENT_TYPE.at(var14) as i32 != 10 {
            var14 = race_entity::LAST_KNOWN_SEGMENT.get();
            let last_known_lateral: i32 = race_entity::LAST_KNOWN_LATERAL.get();
            let last_known_progress: i32 = race_entity::LAST_KNOWN_PROGRESS.get();
            if last_known_lateral != PLAYER_RACER.get().lateral_position.get()
                || last_known_progress != PLAYER_RACER.get().segment_progress.get()
            {
                var3 = PLAYER_RACER.get().lateral_position.get() - last_known_lateral;
                var4 = PLAYER_RACER.get().segment_progress.get() - last_known_progress
                    + (PLAYER_RACER.get().segment_index.get() - var14 << 10);
                PLAYER_RACER.get().correct_position(var14, last_known_lateral, last_known_progress, var3, var4);
            }
            um_a_72(var0);
            PLAYER_RACER.get().update_steer_lean();
        }
    }
    if !IS_RACE_FINISHED.get() {
        sort_race_positions();
    }
    let racer_at_position: Ref<race_entity::RaceEntity> =
        race_entity::get_racer_at_position(PLAYER_RACER.get().race_position.get() - 1);
    let is_slipstreaming: bool = PLAYER_RACER.get().is_slipstreaming.get();
    PLAYER_RACER.get().is_slipstreaming.set(false);
    if !racer_at_position.is_null() {
        let mut var19: i32 = 0;
        var19 = i32::wrapping_abs({
            var19 = PLAYER_RACER.get().lateral_position.get() - racer_at_position.lateral_position.get();
            var19
        });
        var3 = race_entity::get_segment_distance(
            racer_at_position.segment_index.get(),
            racer_at_position.segment_progress.get(),
            PLAYER_RACER.get().segment_index.get(),
            PLAYER_RACER.get().segment_progress.get(),
        );
        var4 = PLAYER_RACER.get().hitbox_widths.at(5);
        if var3 > 0 && var3 < race_entity::k_i_aR && var19 < var4 {
            PLAYER_RACER.get().is_slipstreaming.set(true);
            if is_slipstreaming != PLAYER_RACER.get().is_slipstreaming.get() {
                race_entity::u_op_a.get().um_a_85(58, 0, 1000, -1);
            }
            race_entity::u_op_a.get().um_a_72(FRAME_DELTA_FIXED.get());
        }
    }
    um_P_43();
    um_R_48(var0);
}

pub fn um_P_43() {
    u_i_eQ.set(
        u_i_eQ.assign(game_engine::fixed_to_int(
            (BACKGROUND_YAW_ACCUM.assign(BACKGROUND_YAW_ACCUM.get() + (PREVIOUS_CAMERA_YAW.get() - CAMERA_YAW.get())) * 360
                >> device_config::ANGLE_SHIFT)
                % 360
                * u_i_eT.get(),
        )) % u_i_eS.get(),
    );
    u_i_eV.set(game_engine::fixed_to_int(game_engine::fixed_multiply(BACKGROUND_YAW_ACCUM.get(), u_i_fa.get())));
    u_i_eV.set(i32::max(0, i32::min(device_config::SCREEN_WIDTH.get() - u_i_eZ.get(), u_i_eV.get())));
    if u_i_D.get() % 5 == 0 {
        u_i_eY.inc();
    }
    if u_i_eY.get() == u_i_eZ.get() {
        u_i_eY.set(0);
    }
    u_i_eX.set(u_i_eV.get() + u_i_eY.get());
    let var0: i32 = 0;
    u_i_eR.set(u_i_eP.get() + (var0 >> 1));
    if u_i_eV.get() > 0 {
        while u_i_eV.get() > 0 {
            u_i_eV.set(u_i_eV.get() - u_i_eZ.get());
        }
    } else if u_i_eV.get() < -u_i_eZ.get() {
        while u_i_eV.get() < -u_i_eZ.get() {
            u_i_eV.set(u_i_eV.get() + u_i_eZ.get());
        }
    }
    if u_i_eX.get() > 0 {
        while u_i_eX.get() > 0 {
            u_i_eX.set(u_i_eX.get() - u_i_eZ.get());
        }
    } else if u_i_eX.get() < -u_i_eZ.get() {
        while u_i_eX.get() < -u_i_eZ.get() {
            u_i_eX.set(u_i_eX.get() + u_i_eZ.get());
        }
    }
}

pub fn sort_race_positions() {
    let mut racer: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
    {
        let mut i: i32 = RACERS.len() - 1;
        while i > 0
            && ({
                racer = RACERS.at(i - 1);
                racer.clone()
            })
            .lap
            .get()
                <= LAP_COUNT.get()
        {
            if RACERS.at(i).race_position.get() > racer.race_position.get() && RACERS.at(i).um_a_180(racer.clone()) > 0 {
                RACERS.at(i).race_position.set(i - 1);
                RACERS.at(i - 1).race_position.set(i);
                racer = RACERS.at(i);
                RACERS.put(i, RACERS.at(i - 1));
                RACERS.put(i - 1, racer.clone());
            }
            i -= 1;
        }
    }
}

pub fn milli_to_fixed(var0: i32) -> i32 {
    return (var0 << device_config::FIXED_POINT_SHIFT) / 1000;
}

pub fn kmh_to_fixed_meters_per_second(var0: i32) -> i32 {
    return (var0 << device_config::FIXED_POINT_SHIFT) * 10 / 36;
}

pub fn um_b_251(var0: i32, var1: i32, var2: i32) -> i32 {
    let var3: i32 = game_engine::FIXED_ONE.get();
    let var4: bool = false;
    return var0 + game_engine::fixed_multiply(i32::min(i32::max(var2, 0), var3), var1 - var0);
}

pub fn convert_fixed_point_bits(var0: i32, var1: i32, var2: i32) -> i32 {
    if var2 > var1 {
        return var0 << var2 - var1;
    } else {
        return if var2 < var1 { var0 >> var1 - var2 } else { var0 };
    }
    unreachable!()
}

pub fn insert_time_attack_record(var0: i32, var1: i32) {
    if k_ai_d.at(k_as_b.at(12) as i32 * 3) == 0 {
        for var2 in 0..3 {
            k_ai_d.put(k_as_b.at(12) as i32 * 3 + var2, var1);
        }
    } else {
        let mut var3: i32 = 2;
        for var4 in 0..2 - var0 {
            k_ai_d.put(k_as_b.at(12) as i32 * 3 + var3, k_ai_d.at(k_as_b.at(12) as i32 * 3 + var3 - 1));
            var3 -= 1;
        }
        k_ai_d.put(k_as_b.at(12) as i32 * 3 + var3, var1);
    }
}

pub fn um_k_377(var0: i32, var1: i32) {
    STOP_AND_GO_LIGHT_FRAME.set(var0);
    STOP_AND_GO_PHASE_TIMER.set(var1);
}

pub fn um_R_47() {
    SELECTED_EVENT_CATEGORY.set(6);
    um_Y_60();
    RACE_TRACK_SLOT.put(0, 0);
    RACE_TRACK_INDEX.put(0, 0);
    RACE_VARIANT_INDEX.put(0, SELECTED_EVENT_CATEGORY.get() as i8);
    RACE_MODE_NAMES.get().put(0, game_engine::um_b_244(157));
    let mut var0: i32 = 0;
    RACE_MODE_HINTS.get().put(0, game_engine::um_b_244(177 + RACE_EVENT_TYPE.at(var0) as i32));
    IS_TUTORIAL_RACE.set(true);
    RACE_THUMBNAIL_FRAME.get().put(0, um_F_17(0) as i8);
    RACE_SECONDARY_IMAGE_FRAME.get().put(0, um_G_20(0) as i8);
    var0 = 0;
    let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var0) as i32);
    var0 = 0;
    RACE_EVENT_TYPE.put(0, ints.at(RACE_VARIANT_INDEX.at(var0) as i32).at(0) as i8);
    RACE_TRACK_NAMES.get().put(0, game_engine::um_b_244(59));
    u_i_bO.set(0);
    u_i_bw.set(0);
    u_str_g.set(game_engine::um_b_244(get_driver_name_text_id(u_i_bO.get())));
    game_engine::um_b_244(174);
    TUTORIAL_STEP.set(0);
    IS_FIRE_HELD_AT_START.set(0);
    TUTORIAL_RING_BASE.set(0);
    u_str_h.set(game_engine::um_b_244(263 + game_engine::random_range(0, 7)));
}

pub fn km_aH_327() {
    if TUTORIAL_STEP.get() <= 9 {
        if GAME_STATE.get() == 42 || GAME_STATE.get() == 41 {
            if GAME_STATE.get() != 41 || IS_FIRE_HELD_AT_START.get() == -1 {
                game_engine::set_translucent_fill_color(-1157627904);
                game_engine::fill_rect_translucent(game_engine::GRAPHICS.get(), 0, 0, kifc_u::k_i_a.get(), 180);
                if IS_FIRE_HELD_AT_START.get() > 0 && TUTORIAL_STEP.get() < 9 {
                    u_aol_c.at(2).um_a_72(2);
                    if IS_FIRE_HELD_AT_START.get() % 3 >= 1 {
                        let sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                        let graphics: Graphics = game_engine::GRAPHICS.get();
                        let text: JStr = game_engine::um_b_244(80);
                        let var3: i32 = kifc_u::k_i_b.get();
                        let text2: JStr = text.clone();
                        let g: Graphics = graphics.clone();
                        sprite.um_a_166(g.clone(), text2.clone(), var3, 177, 33, true);
                    }
                } else if GAME_STATE.get() == 41 && IS_FIRE_HELD_AT_START.get() == -1 {
                    u_aol_c.at(2).um_a_72(1);
                    let shorts: Arr<i16> = u_aol_c.at(2).um_a_149(game_engine::um_b_244(79), hd::fit_text(620, 60));
                    let mut sprite2: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                    let mut graphics2: Graphics = game_engine::GRAPHICS.get();
                    let mut text3: JStr = game_engine::um_b_244(79);
                    let var10: i32 = kifc_u::k_i_c.get();
                    let shorts2: Arr<i16> = shorts.clone();
                    let mut text4: JStr = text3.clone();
                    let mut g2: Graphics = graphics2.clone();
                    sprite2.um_a_167(g2.clone(), text4.clone(), shorts2.clone(), var10, 15, 0, -1, 17, -1);
                    sprite2 = u_aol_c.at(2);
                    graphics2 = game_engine::GRAPHICS.get();
                    text3 = game_engine::um_b_244(50);
                    let var14: i32 = kifc_u::k_i_b.get();
                    text4 = text3.clone();
                    g2 = graphics2.clone();
                    sprite2.um_a_166(g2.clone(), text4.clone(), var14, 177, 33, true);
                    if game_engine::get_just_pressed_key() == 17 || um_n_392() {
                        um_a_78(4, 17);
                        push_or_rewind_to_state(4);
                    }
                }
                if GAME_STATE.get() == 42 {
                    if TUTORIAL_STEP.get() >= 0 && TUTORIAL_STEP.get() <= 3
                        || TUTORIAL_STEP.get() == 5
                        || TUTORIAL_STEP.get() == 6
                    {
                        um_g_341(3000);
                        let mut var15: i32 = 0;
                        let var16: i32 = ({
                            var15 = MENU_SPRITES.at(64).um_f_330(1);
                            var15
                        }) >> 2;
                        var15 = device_config::SCREEN_WIDTH.get() - var15 - (var15 >> 2);
                        let mut var17: i32 = MENU_SPRITES.at(64).um_g_339(1);
                        var17 = hd::steer_y() - var17 / 2;
                        let mut var18: i32 = MENU_SPRITES.at(64).um_g_339(4);
                        var18 = device_config::SCREEN_HEIGHT.get() - var18 - MENU_SPRITES.at(63).um_g_339(3);
                        'sw1: {
                            'case1_3: {
                                'case1_2: {
                                    'case1_1: {
                                        'case1_0: {
                                            match TUTORIAL_STEP.get() {
                                                0 => break 'case1_0,
                                                1 => break 'case1_1,
                                                3 => break 'case1_3,
                                                _ => break 'case1_2,
                                            }
                                        }
                                        if um_i_356() && !km_b_408() {
                                            let sprite3: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
                                            var18 = var17;
                                            var17 = var16;
                                            let graphics3: Graphics = game_engine::GRAPHICS.get();
                                            sprite3.um_a_163(graphics3.clone(), 1, var17, var18, 0, 0, 0);
                                            break 'sw1;
                                        }
                                        let sprite4: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
                                        var18 = var17;
                                        var17 = var16;
                                        let graphics4: Graphics = game_engine::GRAPHICS.get();
                                        sprite4.um_a_163(graphics4.clone(), 0, var17, var18, 0, 0, 0);
                                        break 'sw1;
                                    }
                                    if um_i_356() && !km_e_570() {
                                        let sprite5: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
                                        var18 = var17;
                                        var17 = var15;
                                        let graphics5: Graphics = game_engine::GRAPHICS.get();
                                        sprite5.um_a_163(graphics5.clone(), 3, var17, var18, 0, 0, 0);
                                    } else {
                                        let sprite6: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
                                        var18 = var17;
                                        var17 = var15;
                                        let graphics6: Graphics = game_engine::GRAPHICS.get();
                                        sprite6.um_a_163(graphics6.clone(), 2, var17, var18, 0, 0, 0);
                                    }
                                }
                                break 'sw1;
                            }
                            if um_i_356() && !um_a_64() {
                                let sprite7: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
                                var17 = var18;
                                let graphics7: Graphics = game_engine::GRAPHICS.get();
                                sprite7.um_a_163(graphics7.clone(), 5, 15, var17, 0, 0, 0);
                            } else {
                                let sprite8: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(64);
                                var17 = var18;
                                let graphics8: Graphics = game_engine::GRAPHICS.get();
                                sprite8.um_a_163(graphics8.clone(), 4, 15, var17, 0, 0, 0);
                            }
                        }
                    }
                    if TUTORIAL_STEP.get() == 4 {
                        race_effects::k_ob_a.get().um_b_254(50, 85, 2048, 0);
                    } else if TUTORIAL_STEP.get() == 7 {
                        km_bl_497();
                        race_effects::SHARED_ANIMATOR_B.get().um_b_254(50, 70, 2048, 0);
                        u_aol_c.at(2).um_a_72(2);
                        if PLAYER_RACER.get().ring_count.get() < 10 {
                            let sprite9: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                            let text5: JStr = JStr::concat(&[&jstr("X"), &PLAYER_RACER.get().ring_count.get()]);
                            let graphics9: Graphics = game_engine::GRAPHICS.get();
                            sprite9.um_a_166(graphics9.clone(), text5.clone(), 750, 177, 33, true);
                        }
                    } else if TUTORIAL_STEP.get() == 5 || TUTORIAL_STEP.get() == 6 {
                        let mut sprite10: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(26);
                        let mut graphics10: Graphics = game_engine::GRAPHICS.get();
                        sprite10.um_a_163(graphics10.clone(), 18, 10, 15, 0, 0, 0);
                        sprite10 = MENU_SPRITES.at(26);
                        graphics10 = game_engine::GRAPHICS.get();
                        sprite10.um_a_163(graphics10.clone(), 3, 10, 15, 0, 0, 0);
                    } else if TUTORIAL_STEP.get() == 8 {
                        let sprite11: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(12);
                        let graphics11: Graphics = game_engine::GRAPHICS.get();
                        sprite11.um_a_163(graphics11.clone(), 8, 50, 85, 0, 0, 0);
                    }
                    u_aol_c.at(2).um_a_72(1);
                    let shorts3: Arr<i16> =
                        u_aol_c.at(2).um_a_149(game_engine::um_b_244(69 + TUTORIAL_STEP.get()), hd::fit_text(620, 60));
                    let sprite12: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                    let graphics12: Graphics = game_engine::GRAPHICS.get();
                    let text6: JStr = game_engine::um_b_244(69 + TUTORIAL_STEP.get());
                    let var42: i32 = kifc_u::k_i_c.get();
                    let shorts4: Arr<i16> = shorts3.clone();
                    let text7: JStr = text6.clone();
                    let g3: Graphics = graphics12.clone();
                    sprite12.um_a_167(g3.clone(), text7.clone(), shorts4.clone(), var42, 15, 0, -1, 17, -1);
                }
            }
        }
    }
}

pub fn um_T_51() {
    UNLOCKED_DRIVER_FLAGS.set(7);
    UNLOCKED_TRACK_FLAGS.set(7);
    UNLOCKED_CLASS_FLAGS.set(3);
    UNLOCKED_CUP_FLAGS.set(17);
    COMPLETED_CUP_FLAGS.set(0);
    NEW_CUP_FLAGS.set(0);
    {
        let mut var0: i32 = 0;
        while var0 < UNUSED_SAVED_INTS.len() {
            UNUSED_SAVED_INTS.put(var0, 0);
            var0 += 1;
        }
    }
    {
        let mut var1: i32 = 0;
        while var1 < CUP_MEDAL_FLAGS.len() {
            CUP_MEDAL_FLAGS.put(var1, 0);
            var1 += 1;
        }
    }
    um_M_38(0);
    um_N_40(0);
}

pub fn is_cup_completed(var0: i32, var1: i32) -> bool {
    return COMPLETED_CUP_FLAGS.get() & 1 << var1 * u_ai_O.len() + var0 != 0;
}

pub fn um_l_384(var0: i32, var1: i32) {
    NEW_CUP_FLAGS.set(NEW_CUP_FLAGS.get() | 1 << var0 + var1 * u_ai_O.len());
}

pub fn um_m_390(var0: i32, var1: i32) {
    UNLOCKED_CUP_FLAGS.set(UNLOCKED_CUP_FLAGS.get() | 1 << var0 + var1 * u_ai_O.len());
}

pub fn um_U_53() {
    UNLOCKED_CUP_FLAGS.set(-1);
}

pub fn um_d_307(var0: i32, var1: i32) -> bool {
    return UNLOCKED_CUP_FLAGS.get() & 1 << var0 + var1 * u_ai_O.len() != 0;
}

pub fn um_M_38(var0: i32) {
    UNLOCKED_DRIVER_FLAGS.set(UNLOCKED_DRIVER_FLAGS.get() | 1 << var0);
}

pub fn um_V_55() {
    {
        let mut i: i32 = 0;
        while i < um_h_345() {
            um_M_38(i);
            i += 1;
        }
    }
}

pub fn um_h_350(var0: i32) -> bool {
    {
        let mut var1: i32 = 0;
        while var1 < CUP_MEDAL_FLAGS.len() {
            let mut var2: i32 = 0;
            let var3: i32 = var0;
            var2 = var1;
            if CUP_MEDAL_FLAGS.at(var2) & 1 << var3 * 3 == 0 {
                return false;
            }
            var1 += 1;
        }
    }
    return true;
}

pub fn um_i_359(var0: i32) -> bool {
    return UNLOCKED_DRIVER_FLAGS.get() & 1 << var0 != 0;
}

pub fn um_N_40(var0: i32) {
    UNLOCKED_TRACK_FLAGS.set(UNLOCKED_TRACK_FLAGS.get() | 1 << var0);
}

pub fn um_W_57() {
    {
        let mut var0: i32 = 0;
        while var0 < u_as_f.len() / 8 {
            um_N_40(var0);
            var0 += 1;
        }
    }
}

pub fn um_j_367(var0: i32) -> bool {
    return UNLOCKED_TRACK_FLAGS.get() & 1 << var0 != 0;
}

pub fn um_O_42(var0: i32) {
    UNLOCKED_CLASS_FLAGS.set(UNLOCKED_CLASS_FLAGS.get() | 1 << var0);
}

pub fn um_X_59() {
    {
        let mut var0: i32 = 0;
        while var0 < u_aas_b.len() {
            um_O_42(var0);
            var0 += 1;
        }
    }
}

pub fn um_k_375(var0: i32) -> bool {
    return UNLOCKED_CLASS_FLAGS.get() & 1 << var0 != 0;
}

pub fn um_Y_60() {
    CURRENT_RACE_INDEX.set(0);
    RACE_COUNT.set(1);
    if RACE_TRACK_SLOT.get().is_null() {
        RACE_TRACK_SLOT.set(Arr::<i8>::new(4));
    }
    if RACE_TRACK_INDEX.get().is_null() {
        RACE_TRACK_INDEX.set(Arr::<i8>::new(4));
    }
    if RACE_TRACK_NAMES.get().is_null() {
        RACE_TRACK_NAMES.set(Arr::<JStr>::new(4));
    }
    if RACE_THUMBNAIL_FRAME.get().is_null() {
        RACE_THUMBNAIL_FRAME.set(Arr::<i8>::new(4));
    }
    if RACE_SECONDARY_IMAGE_FRAME.get().is_null() {
        RACE_SECONDARY_IMAGE_FRAME.set(Arr::<i8>::new(4));
    }
    if RACE_VARIANT_INDEX.get().is_null() {
        RACE_VARIANT_INDEX.set(Arr::<i8>::new(4));
    }
    if RACE_MODE_NAMES.get().is_null() {
        RACE_MODE_NAMES.set(Arr::<JStr>::new(4));
    }
    if RACE_MODE_HINTS.get().is_null() {
        RACE_MODE_HINTS.set(Arr::<JStr>::new(4));
    }
    if RACE_EVENT_TYPE.get().is_null() {
        RACE_EVENT_TYPE.set(Arr::<i8>::new(4));
    }
}

pub fn um_n_393(var0: i32) -> i32 {
    return RACE_TRACK_INDEX.at(var0) as i32;
}

pub fn get_race_track_name(var0: i32) -> JStr {
    return RACE_TRACK_NAMES.at(var0);
}

pub fn um_o_399(var0: i32) -> i32 {
    return RACE_VARIANT_INDEX.at(var0) as i32;
}

pub fn um_p_403(var0: i32) -> i32 {
    return RACE_EVENT_TYPE.at(var0) as i32;
}

pub fn km_aE_322(var0: i32) {
    {
        let mut var1: i32 = 0;
        while var1 < RACERS.len() {
            RACERS.at(var1).um_e_320(var0);
            var1 += 1;
        }
    }
}

pub fn assign_catch_up_to_racer_behind() {
    {
        let mut racer: Ref<race_entity::RaceEntity> = race_entity::get_racer_at_position(PLAYER_RACER.get().get_rank_behind());
        while !racer.is_null() {
            if racer.ai_pace_mode.get() != 3 && racer.um_a_180(PLAYER_RACER.get()) <= -8192 {
                racer.um_e_320(3);
                return;
            }
            racer = race_entity::get_racer_at_position(racer.get_rank_behind());
        }
    }
}

pub fn assign_slow_down_to_racer_ahead() {
    {
        let mut racer: Ref<race_entity::RaceEntity> = race_entity::get_racer_at_position(PLAYER_RACER.get().get_rank_ahead());
        while !racer.is_null() {
            if racer.ai_pace_mode.get() != 2 && racer.um_a_180(PLAYER_RACER.get()) >= 8192 {
                racer.um_e_320(2);
                return;
            }
            racer = race_entity::get_racer_at_position(racer.get_rank_ahead());
        }
    }
}

pub fn um_ab_218() {
    if game_engine::is_key_just_released(DEBUG_CODE_KEYS.at(DEBUG_CODE_PROGRESS.get())) {
        DEBUG_CODE_PROGRESS.inc();
    } else if game_engine::get_just_released_key() != -1 {
        DEBUG_CODE_PROGRESS.set(0);
    }
    if game_engine::is_key_just_released(17) && DEBUG_TOGGLE.get() {
        um_u_418();
    }
    if DEBUG_CODE_PROGRESS.get() == DEBUG_CODE_KEYS.len() {
        DEBUG_TOGGLE.set(!DEBUG_TOGGLE.get());
        DEBUG_CODE_PROGRESS.set(0);
        ARE_DEBUG_KEYS_ENABLED.set(!ARE_DEBUG_KEYS_ENABLED.get());
        IS_INSTANT_FINISH_ARMED.set(false);
        IS_INSTANT_FINISH_LOCKED.set(false);
    }
}

pub fn um_a_181(racer: Ref<race_entity::RaceEntity>) {
    if ARE_CHEATS_ENABLED.get() {
        if racer.same(&PLAYER_RACER.get()) {
            if DEBUG_CODE_PROGRESS.get() == ITEM_CHEAT_PREFIX_KEYS.len() {
                let mut var1: i32 = 0;
                if ({
                    var1 = game_engine::get_just_released_key();
                    var1
                }) >= 7
                    && var1 <= 15
                {
                    racer.u_i_M.set(var1 - 7);
                    DEBUG_CODE_PROGRESS.set(0);
                    return;
                }
            } else {
                if game_engine::is_key_just_released(ITEM_CHEAT_PREFIX_KEYS.at(DEBUG_CODE_PROGRESS.get())) {
                    DEBUG_CODE_PROGRESS.inc();
                    return;
                }
                if game_engine::get_just_released_key() != -1 {
                    DEBUG_CODE_PROGRESS.set(0);
                }
            }
        }
    }
}

pub fn um_j_364() -> bool {
    if um_a_86(0, 0, 60, 60) {
        u_i_eu.inc();
    }
    if um_a_86(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get()) && !um_b_255(0, 0, 60, 60) {
        u_i_eu.set(0);
    }
    if u_i_eu.get() >= 5 {
        u_z_ak.set(true);
        u_z_v.set(!u_z_v.get());
        u_i_eu.set(0);
    }
    if game_engine::is_key_just_released(CHEAT_CODE_KEYS.at(CHEAT_CODE_PROGRESS.get())) {
        CHEAT_CODE_PROGRESS.inc();
    } else if game_engine::get_just_released_key() != -1 {
        CHEAT_CODE_PROGRESS.set(0);
    }
    if game_engine::is_key_just_released(17) {
        um_u_418();
    }
    if u_z_ak.get() {
        CHEAT_CODE_PROGRESS.set(0);
        IS_INSTANT_FINISH_ARMED.set(false);
        IS_INSTANT_FINISH_LOCKED.set(false);
        ARE_CHEATS_ENABLED.set(!ARE_CHEATS_ENABLED.get());
        u_z_ak.set(!u_z_ak.get());
        u_z_u.set(true);
        um_V_55();
        um_X_59();
        um_W_57();
        um_U_53();
        return true;
    }
    if CHEAT_CODE_PROGRESS.get() == CHEAT_CODE_KEYS.len() {
        CHEAT_CODE_PROGRESS.set(0);
        ARE_CHEATS_ENABLED.set(!ARE_CHEATS_ENABLED.get());
        IS_INSTANT_FINISH_ARMED.set(false);
        IS_INSTANT_FINISH_LOCKED.set(false);
        if ARE_CHEATS_ENABLED.get() {
            um_V_55();
            um_X_59();
            um_W_57();
            um_U_53();
        }
        return true;
    } else {
        return false;
    }
    unreachable!()
}

pub fn um_I_26(var0: i32) -> i32 {
    return INTRO_CAMERA_PATHS.at(INTRO_PATH_INDEX.get()).at(var0 << 2) as i32;
}

pub fn um_J_29(var0: i32) -> i32 {
    return INTRO_CAMERA_PATHS.at(INTRO_PATH_INDEX.get()).at((var0 << 2) + 1) as i32;
}

pub fn um_K_32(var0: i32) -> i32 {
    return INTRO_CAMERA_PATHS.at(INTRO_PATH_INDEX.get()).at((var0 << 2) + 2) as i32 * game_engine::ANGLE_FULL_CIRCLE / 360;
}

pub fn um_L_35(var0: i32) -> i32 {
    return INTRO_CAMERA_PATHS.at(INTRO_PATH_INDEX.get()).at((var0 << 2) + 3) as i32 * game_engine::ANGLE_FULL_CIRCLE / 360;
}

pub fn um_Q_46(var0: i32) {
    if !INTRO_CAMERA_PATHS.get().is_null() {
        um_ah_224();
        INTRO_PATH_INDEX.set(var0);
        INTRO_KEYFRAME.set(0);
        CAMERA_SEGMENT.set(um_I_26(0));
        PREVIOUS_CAMERA_YAW.set(CAMERA_YAW.assign(um_K_32(INTRO_KEYFRAME.get())));
        CAMERA_LATERAL.set(0);
        APPLIED_CAMERA_HEIGHT.set(CAMERA_HEIGHT.assign(um_J_29(INTRO_KEYFRAME.get())));
    }
}

pub fn um_a_85(var0: i32, var1: i32, var2: i32, var3: i32) {
    if !IS_RACE_FINISHED.get() {
        if u_i_aG.get() <= 0 || u_i_fm.get() <= var3 {
            u_i_fi.set(var0);
            u_i_fj.set(var1);
            u_i_fk.set(var2);
            u_i_fm.set(var3);
            u_i_fl.set(1);
            u_i_aG.set(var0);
        }
    }
}

pub fn um_ac_219() {
    u_i_aG.set(0);
    um_f_334(0, 0);
}

pub fn um_R_48(var0: i32) {
    if IS_RACE_FINISHED.get() {
        um_ac_219();
    } else {
        if u_i_aG.get() > 0 {
            let mut var1: i32 = 0;
            var1 = (({
                var1 = u_i_aG.get() * u_i_fm.get();
                var1
            }) << device_config::FIXED_POINT_SHIFT)
                / u_i_fi.get();
            let var2: i32 = game_engine::fixed_to_int(u_i_fj.get() * var1) * u_i_fl.get();
            var1 = game_engine::fixed_to_int(u_i_fk.get() * var1) * u_i_fl.get();
            um_f_334(var2, var1);
            u_i_fl.set(-u_i_fl.get());
            if u_i_aG.assign(u_i_aG.get() - var0) <= 0 {
                um_f_334(0, 0);
                return;
            }
        }
    }
}

pub fn format_time(mut var0: i32, param1: bool, param2: bool, var3: bool) {
    let mut var2: i32 = if param2 { 1 } else { 0 };
    let mut var1: i32 = if param1 { 1 } else { 0 };
    var2 = var0;
    var1 = i32::wrapping_abs(var0) & game_engine::FIXED_ONE.get() - 1;
    var2 = i32::wrapping_abs(var2) >> device_config::FIXED_POINT_SHIFT;
    NUMBER_BUFFER.get().delete(0, NUMBER_BUFFER.get().length());
    let var4: i32 = var2 / 60;
    if var3 {
        if var0 > 0 {
            NUMBER_BUFFER.get().append_char(43);
        } else {
            NUMBER_BUFFER.get().append_char(45);
        }
    }
    if var4 < 10 {
        NUMBER_BUFFER.get().append_char(48);
    }
    NUMBER_BUFFER.get().append(&var4);
    NUMBER_BUFFER.get().append_char(58);
    if ({
        var0 = var2 % 60;
        var0
    }) < 10
    {
        NUMBER_BUFFER.get().append_char(48);
    }
    NUMBER_BUFFER.get().append(&var0);
    NUMBER_BUFFER.get().append_char(46);
    if ({
        var1 = var1 * 100 / game_engine::FIXED_ONE.get();
        var1
    }) < 10
    {
        NUMBER_BUFFER.get().append_char(48);
    }
    NUMBER_BUFFER.get().append(&var1);
    NUMBER_BUFFER.get().append_char(48);
}

pub fn um_S_50(var0: i32) {
    match var0 {
        2 => {
            START_COUNTDOWN_REMAINING_MS.set(4000);
            COUNTDOWN_TIMER_MS.set(1000);
            COUNTDOWN_SOUND_TIMER_MS.set(1000);
        }
        3 => {
            START_COUNTDOWN_REMAINING_MS.set(3000);
            COUNTDOWN_TIMER_MS.set(1000);
            COUNTDOWN_SOUND_TIMER_MS.set(1000);
        }
        4 => {
            START_COUNTDOWN_REMAINING_MS.set(2000);
            COUNTDOWN_TIMER_MS.set(1000);
            COUNTDOWN_SOUND_TIMER_MS.set(1000);
        }
        5 => {
            START_COUNTDOWN_REMAINING_MS.set(1000);
            COUNTDOWN_TIMER_MS.set(1000);
            COUNTDOWN_SOUND_TIMER_MS.set(1000);
        }
        6 => {
            START_COUNTDOWN_REMAINING_MS.set(0);
            COUNTDOWN_TIMER_MS.set(1000);
            COUNTDOWN_SOUND_TIMER_MS.set(1000);
        }
        _ => {}
    }
    RACE_START_PHASE.set(var0);
}

pub fn um_ad_220() {
    let race_start_phase2: i32 = RACE_START_PHASE.get();
    um_R_48(FRAME_DELTA_FIXED.get());
    if k_z_L.get() {
        START_BOOST_CHARGE.set(START_BOOST_CHARGE.get() + milli_to_fixed(game_engine::k_i_fe.get()));
        PLAYER_RACER.get().boost_timer.set(START_BOOST_CHARGE.get() << 1);
        if START_BOOST_CHARGE.get() > START_BOOST_MAX_CHARGE.get() {
            START_BOOST_CHARGE.set(START_BOOST_MAX_CHARGE.get());
            k_z_L.set(false);
        }
    }
    'sw1: {
        match RACE_START_PHASE.get() {
            0 => {
                k_z_L.set(false);
                um_S_50(1);
                if !um_l_383(2) {
                    um_U_54(1);
                }
            }
            1 => {
                if um_l_383(2) {
                    let var1: i32 = 0;
                    if RACE_EVENT_TYPE.at(var1) as i32 == 11 {
                        um_S_50(2);
                    } else {
                        um_S_50(3);
                    }
                }
            }
            2 | 3 | 4 | 5 => {
                if COUNTDOWN_TIMER_MS.assign(COUNTDOWN_TIMER_MS.get() - game_engine::k_i_fe.get()) <= 0 {
                    COUNTDOWN_SOUND_TIMER_MS.set(COUNTDOWN_SOUND_TIMER_MS.get() - game_engine::k_i_fe.get());
                    COUNTDOWN_TIMER_MS.set(0);
                    if !is_sound_playing(0) || COUNTDOWN_SOUND_TIMER_MS.get() < 0 {
                        um_S_50(RACE_START_PHASE.get() + 1);
                    }
                }
            }
            6 => {
                if COUNTDOWN_TIMER_MS.assign(COUNTDOWN_TIMER_MS.get() - game_engine::k_i_fe.get()) <= 0 {
                    COUNTDOWN_SOUND_TIMER_MS.set(COUNTDOWN_SOUND_TIMER_MS.get() - game_engine::k_i_fe.get());
                    COUNTDOWN_TIMER_MS.set(0);
                    if !is_sound_playing(0) || COUNTDOWN_SOUND_TIMER_MS.get() < 0 {
                        um_S_50(RACE_START_PHASE.get() + 1);
                    }
                } else if !k_z_L.get() {
                    if !game_engine::is_key_held(5) && !game_engine::is_key_held(11) {
                        let var2: i32 = race_entity::k_ok_a.get().um_f_330(5);
                        let var3: i32 = race_entity::k_ok_a.get().um_g_339(5);
                        let var4: i32 = device_config::SCREEN_WIDTH.get() - var2 >> 1;
                        let var5: i32 = device_config::SCREEN_HEIGHT.get() - var3;
                        if !um_b_255(var4, var5, var2, var3) {
                            break 'sw1;
                        }
                    }
                    if !k_z_L.get() {
                        um_a_85(5000, 0, 1, 1);
                    }
                    PLAYER_RACER.get().boost_timer.set(4096);
                    k_z_L.set(true);
                }
            }
            7 => {
                k_z_L.set(false);
                um_g_340(42);
            }
            _ => {}
        }
    }
    if RACE_START_PHASE.get() != race_start_phase2 && RACE_START_PHASE.get() >= 2 && RACE_START_PHASE.get() <= 6 {
        if RACE_START_PHASE.get() < 6 {
            um_a_109(0, 9, false, 15);
        } else {
            um_a_109(0, 8, false, 15);
        }
    }
    PLAYER_RACER.get().update_dust_emission(game_engine::k_i_fe.get());
}

pub fn um_ae_221() {
    um_b_274(false);
    let var0: i32 = COUNTDOWN_TIMER_MS.get() / 100;
    if RACE_START_PHASE.get() >= 3 && RACE_START_PHASE.get() <= 6 {
        let mut var1: i32 = 0;
        if RACE_EVENT_TYPE.at(var1) as i32 != 11 {
            var1 = RACE_START_PHASE.get() - 3;
            let mut var2: i32 = MENU_SPRITES.at(62).um_a_67(var1);
            var2 = i32::min(10 - var0, var2 - 1);
            let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(62);
            let screen_center_x2: i32 = SCREEN_CENTER_X.get();
            let graphics: Graphics = game_engine::GRAPHICS.get();
            sprite.um_a_164(graphics.clone(), var1, var2, screen_center_x2, 220, 0, 0, 0);
        }
    }
    if RACE_START_PHASE.get() == 6 && var0 < 7 {
        ucls_c::um_a_98(
            62,
            22,
            game_engine::FIXED_ONE.get() * (var0 + 1),
            SCREEN_CENTER_X.get(),
            220,
            0,
            false,
            255 - 51 * (var0 >> 1),
            true,
        );
    }
    draw_weather_type1();
    um_V_56(game_engine::k_i_fe.get());
    um_ai_225();
}

pub fn format_thousands(mut var0: i32, var1: u16, var2: bool) {
    NUMBER_BUFFER.get().delete(0, NUMBER_BUFFER.get().length());
    NUMBER_BUFFER.get().append(&var0);
    let mut var3: i32 = 0;
    if ({
        var3 = ({
            var0 = NUMBER_BUFFER.get().length();
            var0
        }) % 3;
        var3
    }) == 1
        && var2
        && var0 <= 4
        || var3 == 0
    {
        var3 += 3;
    }
    let chars: Arr<u16> = Arr::<u16>::new(var0);
    NUMBER_BUFFER.get().get_chars(0, var0, chars.clone(), 0);
    NUMBER_BUFFER.get().delete(0, NUMBER_BUFFER.get().length());
    for var5 in 0..var0 {
        if var5 == var3 {
            NUMBER_BUFFER.get().append_char(var1);
            var3 += 3;
        }
        NUMBER_BUFFER.get().append_char(chars.at(var5));
    }
}

pub fn fit() {
    u_i_fr.set(device_config::SCREEN_WIDTH.get());
    u_i_fs.set(device_config::SCREEN_HEIGHT.get());
    u_i_ft.set(0 + u_i_fs.get());
    if u_i_eN.get() < 0 {
        u_i_eS.set(device_config::SCREEN_WIDTH.get() << 1);
        u_i_eT.set((u_i_eS.get() << device_config::FIXED_POINT_SHIFT) / 360);
    }
    u_i_fa.set(u_i_eZ.assign(device_config::SCREEN_WIDTH.get() << 1) << device_config::FIXED_POINT_SHIFT);
    u_ai_aE.set(Arr::<i32>::NULL);
    u_ai_aF.set(Arr::<i32>::NULL);
    u_aai_l.set(Arr::<Arr<i32>>::NULL);
    MAYBE_CAMERA_PRESET.set(MAYBE_CAMERA_PRESET.get() + (camera_horizon_presets::MODE0_VALUE.get() - u_i_fw.get()));
    u_i_fw.set(camera_horizon_presets::MODE0_VALUE.get());
}

pub fn um_af_222() {
    k_i_ci.set(0);
    um_T_52(0);
}

pub fn um_T_52(var0: i32) {
    k_i_ci.set(var0);
    if var0 == 0 {
        MAYBE_CAMERA_PRESET_PARAM.set(200);
        CAMERA_HEIGHT.set(329);
        CAMERA_DISTANCE_BEHIND.set(450);
        u_i_fw.set(camera_horizon_presets::MODE0_VALUE.get());
        CAMERA_PITCH_OFFSET.set(0);
    } else if var0 == 0 {
        MAYBE_CAMERA_PRESET_PARAM.set(200);
        CAMERA_HEIGHT.set(271);
        CAMERA_DISTANCE_BEHIND.set(200);
        u_i_fw.set(camera_horizon_presets::MODE1_VALUE.get());
        CAMERA_PITCH_OFFSET.set(0);
    } else if var0 == 0 {
        MAYBE_CAMERA_PRESET_PARAM.set(200);
        CAMERA_HEIGHT.set(227);
        CAMERA_DISTANCE_BEHIND.set(76);
        u_i_fw.set(camera_horizon_presets::MODE2_VALUE.get());
        CAMERA_PITCH_OFFSET.set(0);
    } else if var0 == 0 {
        MAYBE_CAMERA_PRESET_PARAM.set(200);
        CAMERA_HEIGHT.set(1280);
        CAMERA_DISTANCE_BEHIND.set(450);
        u_i_fw.set(camera_horizon_presets::MODE3_VALUE.get());
        CAMERA_PITCH_OFFSET.set(0);
    }
    APPLIED_CAMERA_HEIGHT.set(CAMERA_HEIGHT.get());
    MAYBE_SMOOTHED_PLAYER_VALUE.set(0);
    MAYBE_BOOST_CAMERA_LAG.set(0);
    MAYBE_CAMERA_PRESET.set(u_i_fw.get());
}

pub fn um_b_240() -> i32 {
    return k_i_ci.get();
}

pub fn um_ag_223() {
    CAMERA_SEGMENT.set(PLAYER_RACER.get().segment_index.get());
    if CAMERA_PROGRESS.assign(PLAYER_RACER.get().segment_progress.get() - CAMERA_DISTANCE_BEHIND.get()) < 0 {
        CAMERA_PROGRESS.set(CAMERA_PROGRESS.get() + 1024);
        if CAMERA_SEGMENT.pre_dec() < 0 {
            CAMERA_SEGMENT.set(CAMERA_SEGMENT.get() + SEGMENT_COUNT.get());
        }
    }
    CAMERA_YAW.set(0);
    PREVIOUS_CAMERA_YAW.set(0);
    BACKGROUND_YAW_ACCUM.set(0);
    CAMERA_YAW_EXTRA.set(0);
    CAMERA_LATERAL.set(PLAYER_RACER.get().lateral_position.get());
    race_entity::k_i_Y.set(0);
    race_entity::k_i_Z.set(0);
    CAMERA_PITCH.set(SEGMENT_SLOPE.at(CAMERA_SEGMENT.get()));
    let var0: i32 = 0;
    if RACE_EVENT_TYPE.at(var0) as i32 == 10 {
        CAMERA_YAW.set(
            CAMERA_YAW.assign(170)
                + (SEGMENT_CURVE.at(PLAYER_RACER.get().segment_index.get()) * (1024 - PLAYER_RACER.get().segment_progress.get())
                    >> 10),
        );
        CAMERA_LATERAL.set(
            PLAYER_RACER.get().lateral_position.get()
                - game_engine::fixed_to_int(game_engine::tan(CAMERA_YAW.get()) * CAMERA_DISTANCE_BEHIND.get()),
        );
        race_entity::k_i_Y.set(-4);
        PREVIOUS_CAMERA_YAW.set(CAMERA_YAW.get());
    }
    um_af_222();
}

pub fn um_a_72(var0: i32) {
    if IS_RACE_FINISHED.get() {
        um_T_52(0);
    }
    'label260: {
        'label278: {
            MAYBE_CAMERA_PRESET.set(u_i_fw.get());
            PREVIOUS_CAMERA_YAW.set(CAMERA_YAW.get());
            let maybe_smoothed_player_value2: i32 = MAYBE_SMOOTHED_PLAYER_VALUE.get();
            let mut var2: i32 = 0;
            let var3: i32 = i32::max(
                {
                    var2 = var0 * 5;
                    var2
                },
                0,
            );
            let mut var4: i32 = game_engine::FIXED_ONE.get();
            MAYBE_SMOOTHED_PLAYER_VALUE.set(
                maybe_smoothed_player_value2
                    + (i32::min(var3, var4) * (PLAYER_RACER.get().height_above_ground.get() - MAYBE_SMOOTHED_PLAYER_VALUE.get())
                        >> device_config::FIXED_POINT_SHIFT)
                    >> 1,
            );
            if IS_RACE_FINISHED.get() {
                let mut var5: i32 = 0;
                if RACE_EVENT_TYPE.at(var5) as i32 == 0 {
                    break 'label278;
                }
                var5 = 0;
                if RACE_EVENT_TYPE.at(var5) as i32 == 2 {
                    break 'label278;
                }
            }
            if PLAYER_RACER.get().speed.get() <= 0 && !PLAYER_RACER.get().u_z_d.get() && !PLAYER_RACER.get().k_z_q.get() {
                break 'label260;
            }
            var2 = var0;
            convert_to_segment_frame(
                PLAYER_RACER.get().lateral_position.get(),
                PLAYER_RACER.get().segment_progress.get(),
                PLAYER_RACER.get().segment_index.get(),
                CAMERA_SEGMENT.get(),
            );
            if PLAYER_RACER.get().drift_direction.get() == 0 {
                TARGET_CAMERA_YAW.set(PLAYER_RACER.get().body_angle.get());
                var4 = MAX_HEADING_ANGLE;
            } else {
                TARGET_CAMERA_YAW.set(
                    (i32::wrapping_abs(PLAYER_RACER.get().heading_angle.get()) + DRIFT_CAMERA_YAW.get())
                        * PLAYER_RACER.get().drift_direction.get(),
                );
                var4 = SHARP_CURVE_ANGLE;
            }
            if PLAYER_RACER.get().segment_index.get() != CAMERA_SEGMENT.get()
                && (PLAYER_RACER.get().segment_index.get() > CAMERA_SEGMENT.get()
                    || PLAYER_RACER.get().lap.get() != PLAYER_RACER.get().previous_lap.get())
            {
                let mut segment_index: i32 = PLAYER_RACER.get().segment_index.get();
                while segment_index != CAMERA_SEGMENT.get() {
                    TARGET_CAMERA_YAW.set(TARGET_CAMERA_YAW.get() - SEGMENT_CURVE.at(segment_index));
                    if pre_dec(&mut segment_index) < 0 {
                        segment_index += SEGMENT_COUNT.get();
                    }
                }
            }
            let mut var7: i32 = 0;
            if ({
                var7 = TARGET_CAMERA_YAW.get() - CAMERA_YAW.get();
                var7
            }) != 0
            {
                let var8: i32 = k_ai_ae.at(k_i_ci.get());
                let var9: i32 = k_ai_af.at(k_i_ci.get());
                if var7 * var2 / var8 == 0 {
                    CAMERA_YAW.set(TARGET_CAMERA_YAW.get());
                } else {
                    if var2 < var8 {
                        var7 = var7 * var2 / var8;
                    }
                    if i32::wrapping_abs(var7) > var9 {
                        var7 = if var7 > 0 { var9 } else { -var9 };
                    }
                    CAMERA_YAW.set(CAMERA_YAW.get() + var7);
                }
            }
            if i32::wrapping_abs(CAMERA_YAW.get()) > var4 {
                CAMERA_YAW.set(if CAMERA_YAW.get() > 0 { var4 } else { -var4 });
            }
            var2 = CAMERA_DISTANCE_BEHIND.get();
            if MAYBE_BOOST_CAMERA_LAG.get() == 0 {
                k_i_fN.set(0);
            }
            if k_i_ci.get() == 0 {
                k_i_fN.set(k_i_fN.get() + var0);
                if PLAYER_RACER.get().u_z_e.get() {
                    k_i_fN.set(k_i_fN.get() + (var0 << 1));
                }
                var4 = PLAYER_RACER.get().speed.get() - PLAYER_RACER.get().previous_speed.get();
                if PLAYER_RACER.get().u_i_J.get() > 0
                    || MAYBE_BOOST_CAMERA_LAG.get() > 0 && PLAYER_RACER.get().boost_timer.get() <= 0
                {
                    var4 = -720;
                }
                if PLAYER_RACER.get().u_i_J.get() > 0 {
                    PLAYER_RACER.get().u_i_J.set(PLAYER_RACER.get().u_i_J.get() - (var0 << 5));
                    if PLAYER_RACER.get().u_i_J.get() < 0 {
                        PLAYER_RACER.get().u_i_J.set(0);
                        PLAYER_RACER.get().u_z_e.set(false);
                        PLAYER_RACER.get().u_i_K.set(-1);
                        MAYBE_BOOST_CAMERA_LAG.set(0);
                        k_i_fN.set(0);
                    }
                }
                if (var4 >= 0 || PLAYER_RACER.get().u_z_e.get()) && PLAYER_RACER.get().u_i_J.get() <= 0 {
                    if race_entity::PREVIOUS_GEAR.get() >= PLAYER_RACER.get().gear_top_speeds.len() - 1
                        || PLAYER_RACER.get().boost_timer.get() > 0
                        || PLAYER_RACER.get().u_z_e.get() && PLAYER_RACER.get().u_i_J.get() == 0
                    {
                        var7 = if PLAYER_RACER.get().u_z_e.get() { 3200 } else { 300 };
                        if PLAYER_RACER.get().drift_direction.get() != 0 {
                            var7 = 100;
                        }
                        let mut var10: bool = false;
                        if MAYBE_BOOST_CAMERA_LAG.get() < var7 {
                            let mut var11: i32 = PLAYER_RACER.get().gear_accel_resistance.at(race_entity::PREVIOUS_GEAR.get());
                            if ({
                                var11 = var7 * k_i_fN.get() / var11;
                                var11
                            }) >= var7
                            {
                                if MAYBE_BOOST_CAMERA_LAG.get() < var7 {
                                    if MAYBE_BOOST_CAMERA_LAG.get() >> 10 == var7 >> 10 {
                                        var10 = true;
                                    }
                                    if ({
                                        var11 = um_b_251(0, var7 - MAYBE_BOOST_CAMERA_LAG.get(), CAMERA_LAG_GROW_RATE.get());
                                        var11
                                    }) == 0
                                    {
                                        MAYBE_BOOST_CAMERA_LAG.set(var7);
                                    } else {
                                        MAYBE_BOOST_CAMERA_LAG.set(MAYBE_BOOST_CAMERA_LAG.get() + var11);
                                    }
                                }
                            } else if var11 > MAYBE_BOOST_CAMERA_LAG.get() {
                                MAYBE_BOOST_CAMERA_LAG.set(var11);
                            }
                        }
                        if PLAYER_RACER.get().u_z_e.get() && var10 {
                            if !PLAYER_RACER.get().u_z_f.get() {
                                race_entity::spawn_projectile(3, PLAYER_RACER.get(), 1, false);
                            }
                            PLAYER_RACER.get().u_z_f.set(true);
                            PLAYER_RACER.get().um_b_274(false);
                        }
                    } else {
                        k_i_fN.set(0);
                        if MAYBE_BOOST_CAMERA_LAG.get() != 0 {
                            if ({
                                var7 = um_b_251(0, 0 - MAYBE_BOOST_CAMERA_LAG.get(), CAMERA_LAG_RELEASE_RATE.get());
                                var7
                            }) == 0
                            {
                                MAYBE_BOOST_CAMERA_LAG.set(0);
                            } else {
                                MAYBE_BOOST_CAMERA_LAG.set(MAYBE_BOOST_CAMERA_LAG.get() + var7);
                            }
                        }
                    }
                } else {
                    k_i_fN.set(0);
                    if ({
                        var7 = -CAMERA_LAG_PULL_SCALE.get() * var4 / CAMERA_LAG_ACCEL_DIVISOR.get();
                        var7
                    }) > CAMERA_LAG_PULL_SCALE.get() << 2
                    {
                        var7 = CAMERA_LAG_PULL_SCALE.get() << 1;
                    }
                    MAYBE_BOOST_CAMERA_LAG.set(um_b_251(MAYBE_BOOST_CAMERA_LAG.get(), CAMERA_LAG_MIN.get(), var7));
                }
                var2 += MAYBE_BOOST_CAMERA_LAG.get();
            }
            var4 = game_engine::ANGLE_180 + CAMERA_YAW.get();
            if PLAYER_RACER.get().segment_index.get() != CAMERA_SEGMENT.get() {
                var7 = PLAYER_RACER.get().segment_index.get();
                while var7 != CAMERA_SEGMENT.get() {
                    var4 += SEGMENT_CURVE.at(var7);
                    if pre_dec(&mut var7) < 0 {
                        var7 += SEGMENT_COUNT.get();
                    }
                }
            }
            move_by_heading(
                PLAYER_RACER.get().segment_index.get(),
                PLAYER_RACER.get().lateral_position.get(),
                PLAYER_RACER.get().segment_progress.get(),
                var2,
                var4,
                true,
                false,
            );
            CAMERA_LATERAL.set(RESULT_LATERAL.get());
            CAMERA_PROGRESS.set(RESULT_PROGRESS.get());
            if CAMERA_SEGMENT.get() != RESULT_SEGMENT.get() {
                let mut var12: bool = false;
                if RESULT_SEGMENT.get() > CAMERA_SEGMENT.get()
                    || CAMERA_SEGMENT.get() - RESULT_SEGMENT.get() > SEGMENT_COUNT.get() >> 1
                {
                    var12 = true;
                }
                {
                    let mut var13: i32 = CAMERA_SEGMENT.get();
                    while var13 != RESULT_SEGMENT.get() {
                        if var12 {
                            var13 = next_segment(var13);
                        } else {
                            var13 = previous_segment(var13);
                        }
                        CAMERA_YAW.set(CAMERA_YAW.get() + SEGMENT_CURVE.at(var13));
                        PREVIOUS_CAMERA_YAW.set(PREVIOUS_CAMERA_YAW.get() + SEGMENT_CURVE.at(var13));
                    }
                }
                CAMERA_SEGMENT.set(RESULT_SEGMENT.get());
            }
            if PLAYER_RACER.get().k_i_Q.get() == 2 {
                if CAMERA_SEGMENT.get() == PLAYER_RACER.get().segment_index.get() {
                    if PLAYER_RACER.get().k_i_R.get() == 2 {
                        if CAMERA_LATERAL.get() > PLAYER_RACER.get().lateral_position.get() {
                            CAMERA_LATERAL.set(PLAYER_RACER.get().lateral_position.get());
                            if CAMERA_PROGRESS.assign(PLAYER_RACER.get().segment_progress.get() - var2) < 0 {
                                CAMERA_PROGRESS.set(0);
                            }
                            CAMERA_YAW.set(0);
                        }
                    } else if CAMERA_LATERAL.get() < PLAYER_RACER.get().lateral_position.get() {
                        CAMERA_LATERAL.set(PLAYER_RACER.get().lateral_position.get());
                        if CAMERA_PROGRESS.assign(PLAYER_RACER.get().segment_progress.get() - var2) < 0 {
                            CAMERA_PROGRESS.set(0);
                        }
                        CAMERA_YAW.set(0);
                    }
                } else {
                    convert_to_segment_frame(
                        PLAYER_RACER.get().lateral_position.get(),
                        PLAYER_RACER.get().segment_progress.get(),
                        PLAYER_RACER.get().segment_index.get(),
                        CAMERA_SEGMENT.get(),
                    );
                    var7 = CONVERTED_LATERAL.get();
                    var4 = CONVERTED_PROGRESS.get();
                    if PLAYER_RACER.get().k_i_R.get() == 2 {
                        if CAMERA_LATERAL.get() > var7 {
                            CAMERA_LATERAL.set(var7);
                            CAMERA_PROGRESS.set(var4 - var2);
                            convert_to_segment_frame(
                                PLAYER_RACER.get().lateral_position.get(),
                                0,
                                PLAYER_RACER.get().segment_index.get(),
                                CAMERA_SEGMENT.get(),
                            );
                            let converted_progress2: i32 = CONVERTED_PROGRESS.get();
                            if CAMERA_PROGRESS.get() > converted_progress2 {
                                CAMERA_PROGRESS.set(converted_progress2 - 1);
                            }
                            CAMERA_YAW.set(0);
                        }
                    } else if CAMERA_LATERAL.get() < var7 {
                        CAMERA_LATERAL.set(var7);
                        CAMERA_PROGRESS.set(var4 - var2);
                        convert_to_segment_frame(
                            PLAYER_RACER.get().lateral_position.get(),
                            0,
                            PLAYER_RACER.get().segment_index.get(),
                            CAMERA_SEGMENT.get(),
                        );
                        let converted_progress3: i32 = CONVERTED_PROGRESS.get();
                        if CAMERA_PROGRESS.get() > converted_progress3 {
                            CAMERA_PROGRESS.set(converted_progress3 - 1);
                        }
                        CAMERA_YAW.set(0);
                    }
                }
            }
            break 'label260;
        }
        let mut var16: i32 = 45;
        let road_center_lateral: i32 = race_entity::get_road_center_lateral() - CAMERA_LATERAL.get();
        var16 = var16 * road_center_lateral / ROAD_HALF_WIDTH.get();
        um_c_290(race_entity::distance_in_track_units(PLAYER_RACER.get().speed.get() * 7 >> 3, var0), var16, true);
    }
    CAMERA_PITCH.set(um_b_251(CAMERA_PITCH.get(), SEGMENT_SLOPE.at(CAMERA_SEGMENT.get()), var0 * 6));
}

pub fn um_ah_224() {
    CAMERA_SEGMENT.set(SEGMENT_COUNT.get() - 1);
    CAMERA_PROGRESS.set(0);
    if CAMERA_SEGMENT.get() < 0 {
        CAMERA_SEGMENT.set(CAMERA_SEGMENT.get() + SEGMENT_COUNT.get());
    }
    CAMERA_YAW.set(0);
    PREVIOUS_CAMERA_YAW.set(0);
    BACKGROUND_YAW_ACCUM.set(0);
    CAMERA_YAW_EXTRA.set(0);
    CAMERA_LATERAL.set(-i32::wrapping_abs(PLAYER_RACER.get().lateral_position.get()));
    race_entity::k_i_Y.set(0);
    race_entity::k_i_Z.set(0);
    CAMERA_PITCH.set(SEGMENT_SLOPE.at(CAMERA_SEGMENT.get()));
    u_i_bX.set(0);
    u_i_bY.set(0);
    u_i_bZ.set(1);
    um_af_222();
}

pub fn um_c_290(mut var0: i32, mut var1: i32, var2: bool) {
    move_by_heading(CAMERA_SEGMENT.get(), CAMERA_LATERAL.get(), CAMERA_PROGRESS.get(), var0, var1, true, false);
    if var2 {
        CAMERA_LATERAL.set(RESULT_LATERAL.get());
    }
    CAMERA_PROGRESS.set(RESULT_PROGRESS.get());
    if CAMERA_SEGMENT.get() != RESULT_SEGMENT.get() {
        let mut var3: bool = false;
        if RESULT_SEGMENT.get() > CAMERA_SEGMENT.get() || CAMERA_SEGMENT.get() - RESULT_SEGMENT.get() > SEGMENT_COUNT.get() >> 1 {
            var3 = true;
        }
        {
            let mut var4: i32 = CAMERA_SEGMENT.get();
            while var4 != RESULT_SEGMENT.get() {
                if var3 {
                    var4 = next_segment(var4);
                } else {
                    var4 = previous_segment(var4);
                }
                PREVIOUS_CAMERA_YAW.set(PREVIOUS_CAMERA_YAW.get() + SEGMENT_CURVE.at(var4));
            }
        }
        CAMERA_SEGMENT.set(RESULT_SEGMENT.get());
    }
    var1 = next_segment(CAMERA_SEGMENT.get());
    if SEGMENT_CURVE.at(var1) != 0 {
        if SEGMENT_CURVE.at(var1) > 0 {
            var0 = 1024
                + game_engine::fixed_to_int(
                    (ROAD_HALF_WIDTH.get() + CAMERA_LATERAL.get()) * game_engine::tan(SEGMENT_CURVE.at(var1)),
                );
        } else {
            var0 = 1024
                + game_engine::fixed_to_int(
                    (ROAD_HALF_WIDTH.get() - CAMERA_LATERAL.get()) * game_engine::tan(-SEGMENT_CURVE.at(var1)),
                );
        }
        var0 = (CAMERA_PROGRESS.get() << 10) / var0;
    } else {
        var0 = CAMERA_PROGRESS.get();
    }
    CAMERA_YAW.set(SEGMENT_CURVE.at(CAMERA_SEGMENT.get()) * (1024 - var0) / 1024);
}

pub fn um_ai_225() {
    um_f_334(0, 0);
    if k_i_cq.get() != 0 {
        if k_i_cm.get() & 1 != 0 && SELECTED_EVENT_CATEGORY.get() != 6 {
            {
                let mut var0: i32 = 0;
                while var0 < RACERS.len() {
                    let mut racer: Ref<race_entity::RaceEntity> = Ref::<race_entity::RaceEntity>::NULL;
                    let mut var2: i32 = ({
                        racer = RACERS.at(var0);
                        racer.clone()
                    })
                    .k_i_aq
                    .get();
                    let var3: i32 = 10 + var0 * hd::portrait_step();
                    if racer.entity_kind.get() == 0 {
                        var2 = racer.character_type.get();
                    }
                    let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(61);
                    let var5: i32 = var3;
                    let var6: i32 = var2;
                    let graphics: Graphics = game_engine::GRAPHICS.get();
                    sprite.um_a_163(graphics.clone(), var6, var5, 1, 0, 0, 0);
                    var0 += 1;
                }
            }
            let mut var8: i32 = 0;
            if GAME_STATE.get() != 42 && GAME_STATE.get() != 41 {
                var8 = kifc_r::u_i_aN.get();
            } else {
                var8 = kifc_r::u_i_aN.get();
            }
            let var9: i32 = var8;
            let mut var10: i32 = 540;
            let mut sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(12);
            let var12: i32 = var9;
            var10 = PLAYER_RACER.get().race_position.get();
            let graphics2: Graphics = game_engine::GRAPHICS.get();
            sprite2.um_a_163(graphics2.clone(), var10, hd::middle(540), var9, 0, 0, 0);
            sprite2 = MENU_SPRITES.at(15);
            let var14: i32 = PLAYER_RACER.get().race_position.get() + 17;
            let graphics3: Graphics = game_engine::GRAPHICS.get();
            sprite2.um_a_163(graphics3.clone(), var14, hd::middle(540), var12, 0, 0, 0);
        }
        if k_i_cm.get() & 512 != 0 {
            u_aol_c.at(2).um_a_72(0);
            let mut sprite3: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let text: JStr = game_engine::um_b_244(45);
            sprite3.um_a_158(text.clone(), Arr::<u16>::NULL);
            sprite3 = u_aol_c.at(2);
            let mut graphics4: Graphics = game_engine::GRAPHICS.get();
            let text2: JStr = game_engine::um_b_244(45);
            let var20: i32 = 275 - animated_sprite::TEXT_WIDTH.get();
            let text3: JStr = text2.clone();
            let g: Graphics = graphics4.clone();
            sprite3.um_a_166(g.clone(), text3.clone(), var20, 6, 20, true);
            game_engine::GRAPHICS.get().set_color(0xffffff);
            game_engine::GRAPHICS.get().fill_rect(175, 35, 100, 36);
            game_engine::GRAPHICS.get().set_color(0);
            game_engine::GRAPHICS.get().fill_rect(177, 37, 96, 32);
            NUMBER_BUFFER.get().delete(0, NUMBER_BUFFER.get().length());
            NUMBER_BUFFER.get().append(&PLAYER_RACER.get().ring_count.get());
            NUMBER_BUFFER.get().append(&jstr("/"));
            let mut var23: i32 = 0;
            let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var23) as i32);
            var23 = 0;
            NUMBER_BUFFER.get().append(&ints.at(RACE_VARIANT_INDEX.at(var23) as i32).at(1));
            u_aol_c.at(2).um_a_72(0);
            sprite3 = u_aol_c.at(2);
            graphics4 = game_engine::GRAPHICS.get();
            let text4: JStr = NUMBER_BUFFER.get().to_string();
            let g2: Graphics = graphics4.clone();
            sprite3.um_a_166(g2.clone(), text4.clone(), 225, 53, 3, true);
        }
        if k_i_cm.get() & 8 != 0 && SELECTED_EVENT_CATEGORY.get() != 6 {
            let mut var27: i32 = kifc_r::u_i_aO.get();
            let mut var28: i32 = 440;
            let mut lap: i32 = PLAYER_RACER.get().lap.get();
            if PLAYER_RACER.get().lap.get() == 0 {
                lap = 1;
            } else if PLAYER_RACER.get().lap.get() > LAP_COUNT.get() {
                lap = LAP_COUNT.get();
            }
            let mut sprite4: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(12);
            let mut var31: i32 = lap - 1;
            let mut graphics5: Graphics = game_engine::GRAPHICS.get();
            sprite4.um_a_163(graphics5.clone(), var31, hd::middle(440), var27, 0, 0, 0);
            let var33: i32 = 0xffffff;
            game_engine::GRAPHICS.get().set_color(var33);
            u_aol_c.at(2).um_a_72(1);
            sprite4 = u_aol_c.at(2);
            let text5: JStr = game_engine::um_b_244(30);
            sprite4.um_a_158(text5.clone(), Arr::<u16>::NULL);
            let var35: i32 = animated_sprite::TEXT_WIDTH.get() + 6;
            var28 = animated_sprite::u_i_b.get() + 4;
            var31 = MENU_SPRITES.at(12).um_f_330(lap - 1);
            let mut var36: i32 = MENU_SPRITES.at(12).um_g_339(lap - 1);
            var27 -= var36 >> 1;
            sprite4 = u_aol_c.at(2);
            let text6: JStr = JStr::concat(&[&jstr("/"), &LAP_COUNT.get()]);
            sprite4.um_a_158(text6.clone(), Arr::<u16>::NULL);
            let mut var38: i32 = animated_sprite::TEXT_WIDTH.get() + 4;
            game_engine::um_c_295(
                game_engine::GRAPHICS.get(),
                hd::middle(440) - var35 - var31,
                var27 - (var28 >> 1),
                var35,
                var28,
            );
            game_engine::um_c_295(game_engine::GRAPHICS.get(), var31 + hd::middle(440), var27 - (var28 >> 1), var38, var28);
            lap = 0x6088c8;
            game_engine::GRAPHICS.get().set_color(lap);
            let var39: i32 = hd::middle(440) - var35 - var31 + 1;
            let mut var40: i32 = var27 - (var28 >> 1) + 2;
            let mut var41: i32 = var35 - 4;
            let var42: i32 = var28 - 4;
            let mut var43: i32 = var41;
            lap = var40;
            var36 = var39;
            game_engine::um_c_295(game_engine::GRAPHICS.get(), var36, lap, var43, var42);
            let var44: i32 = var31 + hd::middle(440) + 1;
            var40 = var27 - (var28 >> 1) + 2;
            var41 = var38 - 4;
            var43 = var28 - 4;
            var38 = var41;
            var36 = var40;
            lap = var44;
            game_engine::um_c_295(game_engine::GRAPHICS.get(), lap, var36, var38, var43);
            var43 = 0xffffff;
            game_engine::GRAPHICS.get().set_color(var43);
            u_aol_c.at(2).um_a_72(1);
            sprite4 = u_aol_c.at(2);
            let graphics6: Graphics = game_engine::GRAPHICS.get();
            let text7: JStr = game_engine::um_b_244(30);
            let mut var47: i32 = hd::middle(440) - var35 - var31 + 2;
            var43 = var27 - (var28 >> 1) + 2;
            var38 = var47;
            let text8: JStr = text7.clone();
            graphics5 = graphics6.clone();
            sprite4.um_a_166(graphics5.clone(), text8.clone(), var38, var43, 20, true);
            sprite4 = u_aol_c.at(2);
            let text9: JStr = JStr::concat(&[&jstr("/"), &LAP_COUNT.get()]);
            var47 = var31 + hd::middle(440) + 1;
            var31 = var27 - (var28 >> 1) + 2;
            let var50: i32 = var47;
            let text10: JStr = text9.clone();
            let graphics7: Graphics = game_engine::GRAPHICS.get();
            sprite4.um_a_166(graphics7.clone(), text10.clone(), var50, var31, 20, true);
        }
        if k_i_cm.get() & 0x80000 != 0 && SELECTED_EVENT_CATEGORY.get() != 6 {
            km_bl_497();
        }
        if k_i_cm.get() & 64 != 0 {
            um_ak_227();
        }
        if k_i_cm.get() & 128 != 0 {
            um_al_228();
        }
        if k_i_cm.get() & 256 != 0 && GAME_STATE.get() == 42 {
            let mut sprite5: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(14);
            let graphics8: Graphics = game_engine::GRAPHICS.get();
            sprite5.um_a_163(graphics8.clone(), 9, 0, 130, 0, 0, 0);
            format_time(u_i_cD.get(), true, true, false);
            let mut text11: JStr = JStr::NULL;
            let var56: i32 = ({
                text11 = NUMBER_BUFFER.get().to_string();
                text11.clone()
            })
            .index_of_1(46);
            u_aol_c.at(2).um_a_72(1);
            sprite5 = u_aol_c.at(2);
            let mut graphics9: Graphics = game_engine::GRAPHICS.get();
            let text12: JStr = text11.substring_2(0, var56);
            let mut g3: Graphics = graphics9.clone();
            sprite5.um_a_166(g3.clone(), text12.clone(), 25, 135, 20, true);
            u_aol_c.at(2).um_a_72(1);
            sprite5 = u_aol_c.at(2);
            graphics9 = game_engine::GRAPHICS.get();
            let text13: JStr = text11.substring_1(var56);
            g3 = graphics9.clone();
            sprite5.um_a_166(g3.clone(), text13.clone(), 63, 135, 20, true);
        }
        if k_i_cm.get() & 1024 != 0 && GAME_STATE.get() == 42 {
            let mut sprite6: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(14);
            let graphics10: Graphics = game_engine::GRAPHICS.get();
            sprite6.um_a_163(graphics10.clone(), 9, 0, 130, 0, 0, 0);
            format_time(u_i_cG.get(), true, true, false);
            let mut text14: JStr = JStr::NULL;
            let var64: i32 = ({
                text14 = NUMBER_BUFFER.get().to_string();
                text14.clone()
            })
            .index_of_1(46);
            u_aol_c.at(2).um_a_72(1);
            sprite6 = u_aol_c.at(2);
            let mut graphics11: Graphics = game_engine::GRAPHICS.get();
            let text15: JStr = text14.substring_2(0, var64 + 1);
            let mut g4: Graphics = graphics11.clone();
            sprite6.um_a_166(g4.clone(), text15.clone(), 25, 135, 20, true);
            u_aol_c.at(2).um_a_72(1);
            sprite6 = u_aol_c.at(2);
            graphics11 = game_engine::GRAPHICS.get();
            let text16: JStr = text14.substring_1(var64 + 1);
            g4 = graphics11.clone();
            sprite6.um_a_166(g4.clone(), text16.clone(), 63, 135, 20, true);
        }
        if k_i_cm.get() & 2048 != 0 {
            km_v_726(u_i_ca.get(), TIME_ATTACK_TIME.get());
        }
        if k_i_cm.get() & 4096 != 0 && GAME_STATE.get() == 42 {
            let mut var69: i32 = game_engine::um_b_244(81).to_char_array().at(0) as i32;
            format_thousands(DRIFT_SCORE.get(), var69 as u16, false);
            u_aol_c.at(2).um_a_72(1);
            let sprite7: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let graphics12: Graphics = game_engine::GRAPHICS.get();
            let text17: JStr = JStr::concat(&[&game_engine::um_b_244(48), &NUMBER_BUFFER.get().to_string()]);
            let var73: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var74: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
            var69 = var73;
            let text18: JStr = text17.clone();
            let g5: Graphics = graphics12.clone();
            sprite7.um_a_166(g5.clone(), text18.clone(), var69, var74, 17, true);
        }
        if k_i_cm.get() & 0x20000 != 0 {
            if GAME_STATE.get() == 42 {
                if IS_STOP_AND_GO_PENALTY_ACTIVE.get() {
                    game_engine::set_translucent_fill_color(i32::MIN);
                    game_engine::fill_rect_translucent(
                        game_engine::GRAPHICS.get(),
                        0,
                        0,
                        device_config::SCREEN_WIDTH.get(),
                        device_config::SCREEN_HEIGHT.get(),
                    );
                }
                let sprite8: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(39);
                let stop_and_go_light_frame2: i32 = STOP_AND_GO_LIGHT_FRAME.get();
                let graphics13: Graphics = game_engine::GRAPHICS.get();
                sprite8.um_a_163(graphics13.clone(), stop_and_go_light_frame2, 120, 100, 0, 0, 0);
            }
            km_v_726(u_i_ca.get(), STOP_AND_GO_TIME.get());
        }
        if k_i_cm.get() & 0x40000 != 0 && GAME_STATE.get() == 42 {
            let var80: u16 = game_engine::um_b_244(81).to_char_array().at(0);
            format_thousands(LAST_BUT_NOT_LEAST_SCORE.get(), var80, false);
            let text19: JStr = JStr::concat(&[&game_engine::um_b_244(48), &NUMBER_BUFFER.get().to_string()]);
            u_aol_c.at(2).um_a_72(1);
            let sprite9: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
            let var83: i32 = device_config::SCREEN_WIDTH.get() >> 1;
            let var84: i32 = device_config::SCREEN_HEIGHT.get() >> 1;
            let var85: i32 = var83;
            let text20: JStr = text19.clone();
            let graphics14: Graphics = game_engine::GRAPHICS.get();
            sprite9.um_a_166(graphics14.clone(), text20.clone(), var85, var84, 17, true);
        }
        if k_i_cm.get() & 8192 != 0 && GAME_STATE.get() == 42 {
            let mut sprite10: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(14);
            let graphics15: Graphics = game_engine::GRAPHICS.get();
            sprite10.um_a_163(graphics15.clone(), 9, 0, 130, 0, 0, 0);
            format_time(MAYBE_EVENT_TIMER_EVENT9.get(), true, true, false);
            let mut text21: JStr = JStr::NULL;
            let var91: i32 = ({
                text21 = NUMBER_BUFFER.get().to_string();
                text21.clone()
            })
            .index_of_1(46);
            u_aol_c.at(2).um_a_72(1);
            sprite10 = u_aol_c.at(2);
            let mut graphics16: Graphics = game_engine::GRAPHICS.get();
            let text22: JStr = text21.substring_2(0, var91 + 1);
            let mut g6: Graphics = graphics16.clone();
            sprite10.um_a_166(g6.clone(), text22.clone(), 25, 135, 20, true);
            u_aol_c.at(2).um_a_72(1);
            sprite10 = u_aol_c.at(2);
            graphics16 = game_engine::GRAPHICS.get();
            let text23: JStr = text21.substring_1(var91 + 1);
            g6 = graphics16.clone();
            sprite10.um_a_166(g6.clone(), text23.clone(), 63, 135, 20, true);
        }
        if k_i_cm.get() & 0x10000 != 0 {
            if k_i_fO.get() >= 0 {
                let mut var96: i32 = 0;
                format_time(
                    {
                        var96 = k_ai_ba.at(k_i_fO.get());
                        var96
                    },
                    true,
                    true,
                    false,
                );
                u_aol_c.at(2).um_a_72(1);
                let sprite11: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                let graphics17: Graphics = game_engine::GRAPHICS.get();
                let text24: JStr = NUMBER_BUFFER.get().to_string();
                let g7: Graphics = graphics17.clone();
                sprite11.um_a_166(g7.clone(), text24.clone(), 145, 110, 24, true);
                if k_i_fP.pre_inc() > 50 {
                    k_i_fP.set(0);
                    k_i_fO.set(-1);
                }
            }
            if k_i_fQ.get() >= 0 {
                let mut var101: i32 = k_ai_ba.at(k_i_fQ.get() + 1) - k_ai_ba.at(k_i_fQ.get());
                if k_ai_ba.at(k_i_fQ.get() + 2) > 0 {
                    var101 = -var101;
                    u_aol_c.at(2).um_a_72(2);
                } else {
                    u_aol_c.at(2).um_a_72(0);
                }
                format_time(var101, true, true, true);
                let sprite12: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
                let graphics18: Graphics = game_engine::GRAPHICS.get();
                let text25: JStr = NUMBER_BUFFER.get().to_string();
                let g8: Graphics = graphics18.clone();
                sprite12.um_a_166(g8.clone(), text25.clone(), 145, 130, 24, true);
                if k_i_fR.pre_inc() > 50 {
                    k_i_fR.set(0);
                    k_i_fQ.set(-1);
                }
            }
        }
        if k_i_cm.get() & 0x100000 != 0 {
            let mut var106: i32 = PLAYER_RACER.get().u_i_L.get();
            let mut var107: i32 = PLAYER_RACER.get().u_i_L.get();
            let last_used_item: i32 = PLAYER_RACER.get().last_used_item.get();
            let var109: bool = SELECTED_EVENT_CATEGORY.get() != 6;
            if TUTORIAL_STEP.get() == 6 {
                var107 = 3;
                var106 = 3;
            }
            match PLAYER_RACER.get().u_i_L.get() {
                0 | 3 | 6 => {
                    if PLAYER_RACER.get().u_i_N.get() == -1 && PLAYER_RACER.get().item_roulette_timer.get() <= 0 {
                        PLAYER_RACER.get().u_i_L.set(-1);
                    }
                }
                _ => {}
            }
            if var106 != -1 {
                let mut sprite13: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(26);
                let graphics19: Graphics = game_engine::GRAPHICS.get();
                sprite13.um_a_163(graphics19.clone(), 18, hd::right(683), hd::below(363), 0, 0, 0);
                if var107 == 8 {
                    var107 = item_tables::ALL_STAR_ICON_FRAMES.at(PLAYER_RACER.get().character_type.get());
                }
                sprite13 = MENU_SPRITES.at(26);
                let mut var112: i32 = var107;
                let graphics20: Graphics = game_engine::GRAPHICS.get();
                sprite13.um_a_163(graphics20.clone(), var112, hd::right(683), hd::below(363), 0, 0, 0);
                if PLAYER_RACER.get().item_roulette_timer.get() <= 0 && var109 {
                    u_aol_c.at(2).um_a_72(0);
                    sprite13 = u_aol_c.at(2);
                    let graphics21: Graphics = game_engine::GRAPHICS.get();
                    let text26: JStr = game_engine::um_b_244(var106 + 82);
                    var112 = kifc_r::u_i_aO.get() + 6;
                    let text27: JStr = text26.clone();
                    let g9: Graphics = graphics21.clone();
                    sprite13.um_a_166(g9.clone(), text27.clone(), hd::middle(440), var112, 17, true);
                }
                if PLAYER_RACER.get().u_z_e.get() || u_z_ai.get() {
                    game_engine::set_translucent_fill_color(-1156579328);
                    game_engine::fill_rect_translucent(
                        game_engine::GRAPHICS.get(),
                        hd::right(683) + MENU_SPRITES.at(26).um_b_248(18, 0),
                        hd::below(363) + MENU_SPRITES.at(26).um_c_284(18, 0),
                        MENU_SPRITES.at(26).um_f_330(18),
                        MENU_SPRITES.at(26).um_g_339(18),
                    );
                    return;
                }
            } else if last_used_item != -1 && PLAYER_RACER.get().last_used_item_timer.get() > 0 {
                var107 = last_used_item;
                let mut sprite14: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(26);
                let graphics22: Graphics = game_engine::GRAPHICS.get();
                sprite14.um_a_163(graphics22.clone(), 18, hd::right(683), hd::below(363), 0, 0, 0);
                if u_i_D.get() & 1 == 1 {
                    if var107 == 8 {
                        var107 = item_tables::ALL_STAR_ICON_FRAMES.at(PLAYER_RACER.get().character_type.get());
                    }
                    sprite14 = MENU_SPRITES.at(26);
                    let mut var120: i32 = var107;
                    let graphics23: Graphics = game_engine::GRAPHICS.get();
                    sprite14.um_a_163(graphics23.clone(), var120, hd::right(683), hd::below(363), 0, 0, 0);
                    if var109 {
                        u_aol_c.at(2).um_a_72(0);
                        sprite14 = u_aol_c.at(2);
                        let graphics24: Graphics = game_engine::GRAPHICS.get();
                        let text28: JStr = game_engine::um_b_244(last_used_item + 82);
                        var120 = kifc_r::u_i_aO.get() + 6;
                        let text29: JStr = text28.clone();
                        let g10: Graphics = graphics24.clone();
                        sprite14.um_a_166(g10.clone(), text29.clone(), hd::middle(440), var120, 17, true);
                    }
                    if u_ai_aF.get().is_null() {
                        um_au_237();
                    }
                    if um_b_275(u_ai_aF.get()) {
                        game_engine::set_translucent_fill_color(0xff0000);
                        game_engine::fill_rect_translucent(
                            game_engine::GRAPHICS.get(),
                            u_ai_aF.at(0) - 1,
                            u_ai_aF.at(1) - 1,
                            u_ai_aF.at(2) + 2,
                            u_ai_aF.at(3) + 2,
                        );
                    }
                }
                PLAYER_RACER
                    .get()
                    .last_used_item_timer
                    .set(PLAYER_RACER.get().last_used_item_timer.get() - FRAME_DELTA_FIXED.get());
            }
        }
    }
}

pub fn draw_sprite_frame_and_measure(
    sprite: Ref<animated_sprite::AnimatedSprite>,
    mut var1: i32,
    var2: i32,
    var3: i32,
    var4: i32,
) -> i32 {
    var1 = var2 + 0;
    let graphics: Graphics = game_engine::GRAPHICS.get();
    sprite.um_a_163(graphics.clone(), var1, var3, var4, 0, 0, 0);
    sprite.um_a_211(u_ai_bc.get(), var1, 0, 0, 0);
    let mut var6: i32 = 0;
    let mut var7: i32 = 0;
    return i32::wrapping_abs({
        var6 = u_ai_bc.at(0);
        var6
    }) + i32::wrapping_abs({
        var7 = u_ai_bc.at(2);
        var7
    });
}

pub fn um_l_383(var0: i32) -> bool {
    return 2 == k_i_cq.get();
}

pub fn um_U_54(var0: i32) {
    match var0 {
        0 | 1 => {
            k_i_cp.set(100);
            k_i_co.set(800);
        }
        2 => {
            k_i_cp.set(0);
            k_i_co.set(0);
        }
        _ => {}
    }
    k_i_cq.set(var0);
}

pub fn um_V_56(mut var0: i32) {
    if PLAYER_RACER.get().segment_index.get() != k_i_cn.get() {
        k_i_cn.set(PLAYER_RACER.get().segment_index.get());
    }
    match k_i_cq.get() {
        1 => {
            k_i_co.set(k_i_co.get() - var0);
            k_i_cp.set(100 * k_i_co.get() / 800);
            if k_i_co.get() <= 0 {
                k_i_co.set(0);
                um_U_54(2);
                return;
            }
        }
        2 => {
            if k_i_cm.get() & 4 != 0 {
                var0 = var0;
                if u_i_fx.get() > 0 {
                    u_i_fx.set(u_i_fx.get() - var0);
                    if u_i_fy.get() > 0 {
                        u_i_fy.set(u_i_fy.get() - var0);
                        return;
                    }
                    u_z_ap.set(!u_z_ap.get());
                    u_i_fy.set(race_hud_layout::u_i_e.get());
                }
            }
        }
        _ => {}
    }
}

pub fn um_a_77_2(mut var0: i32, mut var1: i32) -> i32 {
    if !k_aaas_b.get().is_null() {
        let mut var2: i32 = 0;
        let mut shorts: Arr<Arr<i16>> = k_aaas_b.at(RACE_TRACK_INDEX.at(var2) as i32);
        var2 = 0;
        if !shorts.at(RACE_VARIANT_INDEX.at(var2) as i32).is_null() {
            if var1 >= 1 && var1 <= LAP_COUNT.get() {
                var0 += (var1 - 1) * SEGMENT_COUNT.get();
                var2 = 0;
                shorts = k_aaas_b.at(RACE_TRACK_INDEX.at(var2) as i32);
                var2 = 0;
                var1 = shorts.at(RACE_VARIANT_INDEX.at(var2) as i32).len() - 1;
                let mut var4: i32 = 0;
                var1 = var1;
                let mut var5: i32 = -1;
                while var4 <= var1 {
                    let var6: i32 = var4 + (var1 - var4 >> 1);
                    var2 = 0;
                    shorts = k_aaas_b.at(RACE_TRACK_INDEX.at(var2) as i32);
                    var2 = 0;
                    if ({
                        var2 = shorts.at(RACE_VARIANT_INDEX.at(var2) as i32).at(var6) as i32;
                        var2
                    }) == var0
                    {
                        var5 = var6;
                        break;
                    }
                    if var0 > var2 {
                        var4 = var6 + 1;
                    } else {
                        var1 = var6 - 1;
                    }
                }
                return var5;
            }
            return -1;
        }
    }
    return -1;
}

pub fn record_checkpoint_time(mut var0: i32, var1: i32, var2: bool) {
    if !k_ai_ba.get().is_null() {
        var0 *= 3;
        if k_ai_ba.at(var0) == 0 {
            k_ai_ba.put(var0, var1);
            if var2 {
                k_ai_ba.put(var0 + 2, 1);
                k_i_fO.set(var0);
                k_i_fP.set(0);
            } else {
                k_ai_ba.put(var0 + 2, -1);
            }
        } else {
            if !var2 && k_ai_ba.at(var0 + 2) == 1 && k_ai_ba.at(var0 + 1) == 0 || var2 && k_ai_ba.at(var0 + 2) != 1 {
                k_ai_ba.put(var0 + 1, var1);
                if var2 {
                    k_i_fO.set(var0 + 1);
                    k_i_fP.set(0);
                }
                k_i_fQ.set(var0);
                k_i_fR.set(0);
            }
        }
    }
}

pub fn find_mini_map_point(var0: i32, mut var1: i32) -> i32 {
    if var0 >= k_as_p.at((k_i_fS.get() - 1) * 3) as i32 {
        return k_i_fS.get() - 1;
    }
    if k_as_p.at(var1 * 3) as i32 > var0 {
        var1 = 0;
    }
    let mut var2: i32 = 0;
    loop {
        if pre_inc(&mut var1) >= k_i_fS.get() {
            var1 = 0;
        }
        if !(({
            var2 = k_as_p.at(var1 * 3) as i32;
            var2
        }) <= var0)
        {
            break;
        }
    }
    return if var1 == 0 { k_i_fS.get() - 1 } else { var1 - 1 };
}

pub fn km_bl_497() {
    let mut var0: i32 = 90;
    if GAME_STATE.get() == 42 || GAME_STATE.get() == 41 || GAME_STATE.get() == 33 {
        if SELECTED_EVENT_CATEGORY.get() == 6 {
            var0 = 130;
        } else {
            var0 = 90;
        }
    }
    if k_i_cs.get() != PLAYER_RACER.get().ring_count.get() {
        k_i_cs.set(k_i_cs.get() + (if PLAYER_RACER.get().ring_count.get() - k_i_cs.get() > 0 { 1 } else { -1 }));
    }
    let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(12);
    let mut graphics: Graphics = game_engine::GRAPHICS.get();
    let mut var3: i32 = var0 + MENU_SPRITES.at(30).um_g_339(17) + 4;
    let mut g: Graphics = graphics.clone();
    sprite.um_a_163(g.clone(), 6, 10, var3, 0, 0, 0);
    let var5: i32 = var0 + MENU_SPRITES.at(30).um_g_339(17) + 4;
    let var6: i32 = k_i_cs.get() * 99 / 10;
    let mut var7: i32 = var5;
    game_engine::um_b_271(game_engine::GRAPHICS.get(), 10, var7, var6, 10);
    sprite = MENU_SPRITES.at(12);
    graphics = game_engine::GRAPHICS.get();
    var3 = var0 + MENU_SPRITES.at(30).um_g_339(17) + 4;
    g = graphics.clone();
    sprite.um_a_163(g.clone(), 7, 10, var3, 0, 0, 0);
    let screen_height2: i32 = device_config::SCREEN_HEIGHT.get();
    var7 = device_config::SCREEN_WIDTH.get();
    game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, var7, screen_height2);
    sprite = MENU_SPRITES.at(30);
    let mut var9: i32 = var0;
    g = game_engine::GRAPHICS.get();
    sprite.um_a_163(g.clone(), 17, 10, var9, 0, 0, 0);
    u_aol_c.at(2).um_a_72(0);
    sprite = u_aol_c.at(2);
    graphics = game_engine::GRAPHICS.get();
    let text: JStr = JStr::concat(&[&jstr("X "), &PLAYER_RACER.get().ring_count.get()]);
    let var11: i32 = 10 + MENU_SPRITES.at(30).um_f_330(17) + 4;
    let var12: i32 = var0 + 6;
    var9 = var11;
    let text2: JStr = text.clone();
    let g2: Graphics = graphics.clone();
    sprite.um_a_166(g2.clone(), text2.clone(), var9, var12, 20, true);
}

pub fn um_c_281(var0: i32) -> Ref<race_entity::RaceEntity> {
    {
        let mut var1: i32 = 0;
        while var1 < RACERS.len() {
            if RACERS.at(var1).race_position.get() == var0 {
                return RACERS.at(var1);
            }
            var1 += 1;
        }
    }
    return Ref::<race_entity::RaceEntity>::NULL;
}

pub fn um_ak_227() {
    for var0 in 0..3 {
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(14);
        let var2: i32 = var0 + 6;
        let mut var3: i32 = 10 + var0 * 25;
        let var4: i32 = var2;
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), var4, 200, var3, 0, 0, 0);
        let mut var6: i32 = 0;
        let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var6) as i32);
        var6 = 0;
        format_time(milli_to_fixed(ints.at(RACE_VARIANT_INDEX.at(var6) as i32).at(var0 + 1)), true, true, false);
        u_aol_c.at(2).um_a_72(1);
        sprite = u_aol_c.at(2);
        let graphics2: Graphics = game_engine::GRAPHICS.get();
        let text: JStr = NUMBER_BUFFER.get().to_string();
        var3 = 10 + var0 * 25 + 2;
        let text2: JStr = text.clone();
        graphics = graphics2.clone();
        sprite.um_a_166(graphics.clone(), text2.clone(), 320, var3, 24, true);
    }
}

pub fn um_al_228() {
    for var0 in 0..3 {
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(14);
        let var2: i32 = var0 + 6;
        let mut var3: i32 = 10 + var0 * 25;
        let var4: i32 = var2;
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        sprite.um_a_163(graphics.clone(), var4, 200, var3, 0, 0, 0);
        let var6: u16 = game_engine::um_b_244(81).to_char_array().at(0);
        u_aol_c.at(2).um_a_72(1);
        let var7: i32 = 0;
        let ints: Arr<Arr<i32>> = EVENT_PARAMS.at(RACE_TRACK_INDEX.at(var7) as i32);
        let var9: i32 = 0;
        format_thousands(ints.at(RACE_VARIANT_INDEX.at(var9) as i32).at(var0 + 1), var6, false);
        sprite = u_aol_c.at(2);
        let graphics2: Graphics = game_engine::GRAPHICS.get();
        let text: JStr = NUMBER_BUFFER.get().to_string();
        var3 = 10 + var0 * 25 + 2;
        let text2: JStr = text.clone();
        graphics = graphics2.clone();
        sprite.um_a_166(graphics.clone(), text2.clone(), 300, var3, 24, true);
    }
}

pub fn km_v_726(var0: i32, var1: i32) {
    if GAME_STATE.get() == 42 {
        let mut sprite: Ref<animated_sprite::AnimatedSprite> = u_aol_c.at(2);
        let mut graphics: Graphics = game_engine::GRAPHICS.get();
        let text: JStr = game_engine::um_b_244(46);
        let g: Graphics = graphics.clone();
        sprite.um_a_166(g.clone(), text.clone(), 245, 10, 24, true);
        format_time(var0, true, true, false);
        u_aol_c.at(2).um_a_72(1);
        sprite = u_aol_c.at(2);
        graphics = game_engine::GRAPHICS.get();
        let text2: JStr = NUMBER_BUFFER.get().to_string();
        let var7: i32 = device_config::SCREEN_WIDTH.get() - 5 - MENU_SPRITES.at(63).um_f_330(u_i_eo.get());
        let text3: JStr = text2.clone();
        let mut g2: Graphics = graphics.clone();
        sprite.um_a_166(g2.clone(), text3.clone(), var7, 10, 24, true);
        sprite = u_aol_c.at(2);
        graphics = game_engine::GRAPHICS.get();
        let text4: JStr = game_engine::um_b_244(47);
        g2 = graphics.clone();
        sprite.um_a_166(g2.clone(), text4.clone(), 245, 35, 24, true);
        format_time(var1, true, true, false);
        let text5: JStr = NUMBER_BUFFER.get().to_string();
        u_aol_c.at(2).um_a_72(1);
        sprite = u_aol_c.at(2);
        graphics = game_engine::GRAPHICS.get();
        let var12: i32 = device_config::SCREEN_WIDTH.get() - 5 - MENU_SPRITES.at(63).um_f_330(u_i_eo.get());
        let text6: JStr = text5.clone();
        let g3: Graphics = graphics.clone();
        sprite.um_a_166(g3.clone(), text6.clone(), var12, 35, 24, true);
    }
}

pub fn um_W_58(var0: i32) {
    u_i_V.set(-1);
    u_i_dL.set(20);
    u_i_dM.set(-20);
    let mut var1: i32 = 1000;
    match hd::original(var0) {
        0 => {
            u_i_V.set(2);
            u_i_U.set(6);
        }
        1 => {
            u_i_V.set(5);
            u_i_U.set(6);
        }
        2 => {
            u_i_V.set(4);
            u_i_U.set(6);
        }
        3 => {
            u_i_V.set(3);
            u_i_U.set(6);
            u_aop_a.set(Arr::<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>::new(5));
            for var2 in 0..5 {
                ucls_c::um_b_252(25, var2 + 8, 1);
                u_aop_a.get().put(var2, {
                    let o_ = alpha_sprite_animator::AlphaSpriteAnimator::alloc();
                    o_.init(false);
                    o_
                });
                u_aop_a.at(var2).um_a_85(25, var2 + 8, 1000, 0);
            }
            u_i_dL.set(u_i_dL.get() >> 1);
            u_i_dM.set(u_i_dM.get() >> 1);
        }
        4 => {
            u_i_V.set(6);
            u_i_U.set(6);
        }
        5 => {
            u_i_V.set(13);
            u_i_U.set(6);
            var1 = 7000;
        }
        _ => {
            u_i_V.set(-1);
            u_i_U.set(6);
        }
    }
    u_i_T.set(ROAD_HALF_WIDTH.get());
    u_i_S.set(-ROAD_HALF_WIDTH.get());
    if u_i_V.get() >= 0 {
        kcls_v::um_b_252(25, u_i_V.get(), 6);
        MOVING_HAZARD_ANIMATOR
            .assign({
                let o_ = sprite_animator::SpriteAnimator::alloc();
                o_.init(false);
                o_
            })
            .um_a_85(25, u_i_V.get(), var1, -1);
    }
}

pub fn release_track_hazard() {
    kcls_v::um_c_285(25, u_i_V.get());
    MOVING_HAZARD_ANIMATOR.set(Ref::<sprite_animator::SpriteAnimator>::NULL);
    for var0 in 0..5 {
        ucls_c::um_c_285(25, var0 + 8);
    }
    u_aop_a.set(Arr::<Ref<alpha_sprite_animator::AlphaSpriteAnimator>>::NULL);
}

pub fn convert_boost_pad_images() {
    for var0 in 0..3 {
        if u_aimage_a.at(var0).is_null() {
            return;
        }
        let var1: i32 = u_aimage_a.at(var0).get_width();
        let var2: i32 = u_aimage_a.at(var0).get_height();
        u_aai_k.put(var0, Arr::<i32>::new(var1 * var2));
        get_image_rgb(u_aimage_a.at(var0), u_aai_k.at(var0), 0, var1, 0, 0, var1, var2);
        {
            let mut var3: i32 = 0;
            while var3 < u_aai_k.at(var0).len() {
                if u_aai_k.at(var0).at(var3) & 0xffffff == 0xff00ff {
                    u_aai_k.at(var0).put(var3, u_aai_k.at(var0).at(var3) & 0xffffff);
                }
                var3 += 1;
            }
        }
        u_aimage_a.put(var0, Image::NULL);
    }
}

pub fn draw_boost_pad(mut var0: i32, mut var1: i32, param2: bool) {
    let mut var2: i32 = if param2 { 1 } else { 0 };
    let mut lane_width2: i32 = LANE_WIDTH.get();
    let mut var4: i32 = 1024;
    if var2 != 0 {
        lane_width2 <<= 1;
        var4 = 2048;
    }
    let mut var5: i32 = SLOT_CAMERA_X.at(var1);
    let mut var6: i32 = SLOT_CAMERA_X.at(var1 + 1);
    let mut var7: i32 = SLOT_CAMERA_DEPTH.at(var1);
    let mut var8: i32 = SLOT_CAMERA_DEPTH.at(var1 + 1);
    let mut var9: i32 = MAYBE_SLOT_CAMERA_Y.at(var1);
    var1 = MAYBE_SLOT_CAMERA_Y.at(var1 + 1);
    let mut var10: i32 = var5 - var6 << device_config::FIXED_POINT_SHIFT >> device_config::FIXED_POINT_SHIFT;
    let var11: i32 = var7 - var8 << device_config::FIXED_POINT_SHIFT >> device_config::FIXED_POINT_SHIFT;
    var1 = var9 - var1 << device_config::FIXED_POINT_SHIFT >> device_config::FIXED_POINT_SHIFT;
    var6 = var5;
    var8 = var7;
    let var12: i32 = var9;
    let var13: i32 = var7 - (var11 * 80 >> device_config::FIXED_POINT_SHIFT);
    var10 = var5 - (var10 * (var4 - 80) >> device_config::FIXED_POINT_SHIFT);
    let var14: i32 = var7 - (var11 * (var4 - 80) >> device_config::FIXED_POINT_SHIFT);
    var9 -= var1 * (var4 - 80) >> device_config::FIXED_POINT_SHIFT;
    var5 = var7 - (var11 * var4 >> device_config::FIXED_POINT_SHIFT);
    var7 = lane_width2 >> 1;
    var1 = var0 - var7 + var10;
    lane_width2 = var0 + var7 + var10;
    var4 = var0 - var7 + var6;
    var0 = var0 + var7 + var6;
    if var5 > 200 && var8 != 0 && var14 != 0 && var13 != 0 {
        var6 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var8;
        var8 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var14;
        var1 = SCREEN_CENTER_X.get() + (var1 * var8 >> device_config::FIXED_POINT_SHIFT);
        lane_width2 = SCREEN_CENTER_X.get() + (lane_width2 * var8 >> device_config::FIXED_POINT_SHIFT);
        var4 = SCREEN_CENTER_X.get() + (var4 * var6 >> device_config::FIXED_POINT_SHIFT);
        var0 = SCREEN_CENTER_X.get() + (var0 * var6 >> device_config::FIXED_POINT_SHIFT);
        var6 = camera_horizon_presets::MODE0_VALUE.get() - (var12 * var6 >> device_config::FIXED_POINT_SHIFT);
        var8 = camera_horizon_presets::MODE0_VALUE.get() - (var9 * var8 >> device_config::FIXED_POINT_SHIFT);
        if var2 != 0 {
            um_a_212(u_aai_k.at(2), var8, var6, var1, lane_width2, var4, var0, 0, 0, 0);
            return;
        }
        var2 = RACE_FRAME_COUNT.get() >> 4 & 1;
        var2 = i32::max(0, i32::min(var2, 1));
        um_a_212(u_aai_k.at(var2), var8, var6, var1, lane_width2, var4, var0, 0, 0, 0);
    }
}

pub fn create_haze_gradient_image(var0: i32, mut var1: i32, var2: i32) {
    'label40: {
        u_image_a.set(Image::NULL);
        var1 = var0;
        if RACE_TRACK_INDEX.at(var1) as i32 != 3 {
            var1 = var0;
            if hd::original(RACE_TRACK_INDEX.at(var1) as i32) != 5 {
                break 'label40;
            }
        }
        let ints: Arr<i32> = Arr::<i32>::new(800);
        for var4 in 0..40 {
            for var5 in 0..20 {
                let var6: i32 = um_b_251(0, 170, game_engine::FIXED_ONE.get() * var5 / 20);
                let var7: i32 = var5 * 40 + var4;
                ints.put(var7, 0xffffff);
                ints.put(var7, ints.at(var7) | var6 << 24);
            }
        }
        u_image_a.set(rt::image_create_rgb_image_4(ints.clone(), 40, 20, true));
    }
}

pub fn draw_weather_type1() {
    if u_z_aa.get() {
        match attempt(|| {
            'sw1: {
                'case1_2: {
                    'case1_1: {
                        'case1_0: {
                            match u_i_dO.get() {
                                0 => break 'case1_0,
                                1 => break 'case1_1,
                                2 | 3 => break 'case1_2,
                                _ => break 'sw1,
                            }
                        }
                        return Some(());
                    }
                    if u_z_ac.get() {
                        let var0: i32 = u_i_ed.get();
                        let var1: i32 = u_i_ec.get();
                        let mut var2: i32 = 0;
                        let length: i32 = rain_constants::SUN_GLARE_OFFSETS.len();
                        for var4 in 0..length {
                            let var5: i32 = rain_constants::SUN_GLARE_OFFSETS.at(var4) + var1;
                            if var4 > 0 {
                                var2 += u_i_eb.get()
                                    * (rain_constants::SUN_GLARE_OFFSETS.at(var4)
                                        - rain_constants::SUN_GLARE_OFFSETS.at(var4 - 1))
                                    / (rain_constants::SUN_GLARE_OFFSETS.at(1) - rain_constants::SUN_GLARE_OFFSETS.at(0));
                            }
                            let var6: i32 = var0 - var2;
                            let sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(59);
                            let var8: i32 = var4 + 0;
                            let var9: i32 = var5;
                            let var10: i32 = var6;
                            let var11: i32 = var8;
                            let graphics: Graphics = game_engine::GRAPHICS.get();
                            sprite.um_a_163(graphics.clone(), var11, var10, var9, 0, 0, 0);
                        }
                    }
                }
            }
            None
        }) {
            Ok(Some(v_)) => return,
            Ok(None) => {}
            Err(_) => {}
        }
    }
}

pub fn um_j_368(var0: i32, var1: i32) -> i32 {
    return u_ab_p.at((var0 << 2) + var1) as i32;
}

pub fn um_ao_231() {
    let mut image: Image = Image::NULL;
    u_i_dU.set(
        ({
            image = load_image_from_pack(k_ai_al.at(13));
            image.clone()
        })
        .get_width(),
    );
    u_i_dT.set(image.get_height());
    u_ai_aC.set(Arr::<i32>::new(u_i_dU.get() * u_i_dT.get()));
    image.get_rgb(u_ai_aC.get(), 0, u_i_dU.get(), 0, 0, u_i_dU.get(), u_i_dT.get());
    {
        let mut var1: i32 = u_ai_aC.len() - 1;
        while var1 >= 0 {
            u_ai_aC.put(var1, u_ai_aC.at(var1) & 0x70ffffff);
            var1 -= 1;
        }
    }
}

pub fn get_left_road_edge(var0: i32) -> i32 {
    let mut var1: i32 = -ROAD_HALF_WIDTH.get();
    if SEGMENT_ROAD_FLAGS.at(var0) as i32 & 1 != 0 {
        var1 += LANE_WIDTH.get();
    }
    if (SEGMENT_ROAD_FLAGS.at(var0) as i32 as u32 >> 2) as i32 & 3 != 0 {
        var1 -= SHOULDER_WIDTH.get();
    }
    return var1;
}

pub fn get_right_road_edge(var0: i32) -> i32 {
    let mut road_half_width2: i32 = ROAD_HALF_WIDTH.get();
    if (SEGMENT_ROAD_FLAGS.at(var0) as i32 as u32 >> 1) as i32 & 1 != 0 {
        road_half_width2 -= LANE_WIDTH.get();
    }
    if (SEGMENT_ROAD_FLAGS.at(var0) as i32 as u32 >> 4) as i32 & 3 != 0 {
        road_half_width2 += SHOULDER_WIDTH.get();
    }
    return road_half_width2;
}

pub fn maybe_move_laterally_with_walls(
    mut var0: i32,
    mut var1: i32,
    mut var2: i32,
    mut var3: i32,
    mut var4: i32,
    var5: bool,
) -> bool {
    let mut var6: i32 = 0;
    let mut var7: i32 = 0;
    let mut var8: i32 = 0;
    let mut var9: bool = false;
    let var10: i32 = -ROAD_HALF_WIDTH.get() - SHOULDER_WIDTH.get() - CAMERA_DISTANCE_BEHIND.get();
    let var11: i32 = ROAD_HALF_WIDTH.get() + SHOULDER_WIDTH.get() + CAMERA_DISTANCE_BEHIND.get();
    loop {
        let mut var12: i32 = var1 + var3;
        if !var5 {
            var6 = get_left_road_edge(var0);
            var7 = get_right_road_edge(var0);
            if var12 > var7 {
                var9 = true;
                if var3 > 0 {
                    var4 = var4 * (var7 - var1) / var3;
                    var3 = var7 - var1;
                } else {
                    var3 = var7 - var1;
                    var4 = 0;
                }
            } else if var12 < var6 {
                var9 = true;
                if var3 < 0 {
                    var4 = var4 * (var6 - var1) / var3;
                    var3 = var6 - var1;
                } else {
                    var3 = var6 - var1;
                    var4 = 0;
                }
            }
            if var9 {
                var12 = var1 + var3;
            }
        }
        if var3 == 0 && var4 == 0 {
            RESULT_PROGRESS.set(var2);
            RESULT_LATERAL.set(var1);
            RESULT_SEGMENT.set(var0);
            return var9;
        }
        let mut var13: i32 = 0;
        if ({
            var13 = var2 + var4;
            var13
        }) < 0
        {
            if var8 > 0 {
                RESULT_PROGRESS.set(var2);
                RESULT_LATERAL.set(var1);
                RESULT_SEGMENT.set(var0);
                return var9;
            }
            var8 = -1;
            if var4 < 0 {
                let var14: i32 = var3 * (var2 + 1) / var4;
                var3 += var14;
                var1 -= var14;
                var4 += var2 + 1;
                var2 = 0;
            }
            let var15: i32 = previous_segment(var0);
            let mut var16: i32 = 0;
            if ({
                var16 = SEGMENT_CURVE.at(var0);
                var16
            }) == 0
            {
                var2 += 1023;
            } else {
                convert_to_segment_frame(var1, var2, var0, var15);
                var1 = CONVERTED_LATERAL.get();
                var2 = CONVERTED_PROGRESS.get();
                var0 = game_engine::cos(var16);
                var12 = game_engine::cos(var16 - game_engine::ANGLE_90);
                var4 = game_engine::fixed_to_int(
                    ({
                        var3 = game_engine::fixed_to_int(var3 * var0 - var4 * var12);
                        var3
                    }) * var12
                        + var4 * var0,
                );
            }
            var0 = var15;
        } else {
            if var8 < 0 {
                RESULT_PROGRESS.set(var13);
                RESULT_LATERAL.set(var12);
                RESULT_SEGMENT.set(var0);
                return var9;
            }
            var8 = 1;
            let var17: i32 = next_segment(var0);
            let var18: i32 = SEGMENT_CURVE.at(var17);
            let mut var19: i32 = 1024;
            let mut var20: i32 = 0;
            if var18 != 0 {
                var6 = var10;
                var7 = var11;
                var20 = game_engine::cos(var18 - game_engine::ANGLE_90);
                if var18 > 0 {
                    var19 = 1024 - game_engine::fixed_to_int((-ROAD_HALF_WIDTH.get() - var6) * var20);
                } else {
                    var19 = 1024 - game_engine::fixed_to_int((var7 - ROAD_HALF_WIDTH.get()) * -var20);
                }
            }
            if var13 < var19 {
                RESULT_PROGRESS.set(var13);
                RESULT_LATERAL.set(var12);
                RESULT_SEGMENT.set(var0);
                return var9;
            }
            if var18 != 0 {
                let mut var21: i32 = 0;
                let mut var22: i32 = {
                    var21 = var19;
                    var21
                };
                if var18 > 0 {
                    var22 = 1024 + game_engine::fixed_to_int((ROAD_HALF_WIDTH.get() + var7) * var20);
                } else {
                    var21 = 1024 + game_engine::fixed_to_int((ROAD_HALF_WIDTH.get() - var6) * -var20);
                }
                match game_engine::intersect_segments(var1, var2, var12, var13, var6, var21, var7, var22) {
                    -1 | 1 => {
                        let var23: i32 = var12 - game_engine::INTERSECTION_X.get();
                        var4 = var13 - game_engine::INTERSECTION_Y.get();
                        var0 = game_engine::cos(-var18);
                        var12 = -var20;
                        var4 = game_engine::fixed_to_int(
                            ({
                                var3 = game_engine::fixed_to_int(var23 * var0 - var4 * var12);
                                var3
                            }) * var12
                                + var4 * var0,
                        );
                        var1 = game_engine::INTERSECTION_X.get();
                        var2 = 0;
                        var0 = var17;
                    }
                    0 => {
                        RESULT_PROGRESS.set(var13);
                        RESULT_LATERAL.set(var12);
                        RESULT_SEGMENT.set(var0);
                        return var9;
                    }
                    _ => {}
                }
            } else {
                if var4 > 0 {
                    var19 = (1024 - var2) * var3 / var4;
                    var1 += var19;
                    var3 -= var19;
                    var4 -= 1024 - var2;
                    var2 = 0;
                } else {
                    var2 -= 1024;
                }
                var0 = var17;
            }
        }
    }
    unreachable!()
}

pub fn move_by_heading(var0: i32, var1: i32, var2: i32, mut var3: i32, var4: i32, var5: bool, var6: bool) -> bool {
    let mut var7: i32 = game_engine::fixed_multiply(game_engine::cos(var4 - game_engine::ANGLE_90), var3);
    var3 =
        game_engine::fixed_to_int(game_engine::cos(if var4 < 0 { var4 + game_engine::ANGLE_FULL_CIRCLE } else { var4 }) * var3);
    if !var5 && var6 && (var1 > 1024 && var7 > 0 || var1 < -1024 && var7 < 0) {
        var7 = 0;
    }
    return maybe_move_laterally_with_walls(var0, var1, var2, var7, var3, var5);
}

pub fn convert_to_segment_frame(mut var0: i32, mut var1: i32, mut var2: i32, var3: i32) {
    let mut var4: i32 = var2;
    while var4 != var3 {
        if ({
            var2 = var4 - 1;
            var2
        }) < 0
        {
            var2 += SEGMENT_COUNT.get();
        }
        if SEGMENT_CURVE.at(var4) != 0 {
            let var5: i32 = game_engine::cos(SEGMENT_CURVE.at(var4));
            let var6: i32 = game_engine::tan(SEGMENT_CURVE.at(var4));
            let mut var7: i32 = 0;
            if var5 != 0 {
                var7 = game_engine::fixed_divide(var1, var5);
            }
            var0 += game_engine::fixed_to_int(-var6 * var1);
            if SEGMENT_CURVE.at(var4) > 0 {
                var1 = game_engine::fixed_to_int((ROAD_HALF_WIDTH.get() + var0) * var6) + 1024 + var7;
            } else {
                var1 = game_engine::fixed_to_int((var0 - ROAD_HALF_WIDTH.get()) * var6) + 1024 + var7;
            }
        } else {
            var1 += 1024;
        }
        var4 = var2;
    }
    CONVERTED_LATERAL.set(var0);
    CONVERTED_PROGRESS.set(var1);
}

pub fn um_g_344(mut var0: i32, mut var1: i32, mut var2: i32, mut var3: i32) {
    let var4: i32 = u_i_dX.get() >> 1;
    let var5: i32 = u_i_dX.get() >> 1;
    let var6: bool = false;
    let var7: i32 = var3;
    let var8: i32 = var5;
    let var9: i32 = var4;
    var3 = u_i_dW.get();
    var2 = var2;
    var1 = var1;
    var0 = var0;
    let mut var10: i32 = 0;
    let mut var11: i32 = 0;
    let ints: Arr<Arr<i32>> = u_aaai_e.at(var0);
    for var13 in 0..=36 {
        let mut var14: i32 = var13 % 36;
        let mut var15: i32 = (game_engine::u_i_c2.get() >> 4) + ints.at(0).at(var14);
        let var16: i32 = ints.at(1).at(var14);
        let mut var17: i32 = ints.at(2).at(var14);
        var14 = game_engine::fixed_multiply(var16, game_engine::cos(var15 - game_engine::ANGLE_90));
        var17 = var17;
        var15 = game_engine::fixed_multiply(var16, game_engine::cos(var15));
        let mut var18: i32 = game_engine::fixed_multiply(var17, game_engine::cos(u_i_dY));
        var17 = u_i_dY;
        var18 = game_engine::subtract_int(var18, game_engine::fixed_multiply(var15, game_engine::cos(-131)));
        var17 = u_i_dY;
        var17 = game_engine::add_int(
            game_engine::fixed_multiply(var18, game_engine::cos(-131)),
            game_engine::fixed_multiply(var15, game_engine::cos(u_i_dY)),
        );
        var15 = game_engine::add_int(var3, var15);
        var14 = game_engine::fixed_divide(game_engine::fixed_multiply(var14, var9), var15);
        var17 = game_engine::fixed_divide(game_engine::fixed_multiply(var17, var8), var15);
        var14 = var1 + game_engine::fixed_to_int(var14);
        var17 = var2 - game_engine::fixed_to_int(var17);
        if var13 > 0 {
            game_engine::GRAPHICS.get().set_color(var7);
            game_engine::GRAPHICS.get().draw_line(var10, var11 - 1, var14, var17 - 1);
            game_engine::GRAPHICS.get().draw_line(var10, var11, var14, var17);
            game_engine::GRAPHICS.get().draw_line(var10, var11 + 1, var14, var17 + 1);
            game_engine::GRAPHICS.get().draw_line(var10 + 1, var11, var14 + 1, var17);
        }
        var10 = var14;
        var11 = var17;
    }
}

pub fn um_ap_232() {
    while k_i_k.get() < hd::race_sprite_count() && !u_az_c.at(k_i_k.get() << 2) {
        k_i_k.inc();
        k_i_n.inc();
    }
    if k_i_k.get() < hd::race_sprite_count() {
        let mut var0: i32 = 0;
        var0 = k_i_k.get();
        u_aol_b.get().put(var0, load_sprite_simple(var0, false, 0, -1));
        k_i_k.inc();
        k_i_j.dec();
    } else {
        k_i_k.set(0);
        game_engine::close_pack_stream();
    }
}

pub fn prepare_race_sprites() {
    {
        let mut var0: i32 = 0;
        while var0 < hd::race_sprite_count() {
            if u_az_c.at(var0 << 2) {
                if u_az_c.at((var0 << 2) + 1) {
                    ucls_c::um_a_113(var0, 0, Arr::<i32>::NULL, 6, true, true);
                } else if u_az_c.at((var0 << 2) + 2) {
                    let mut sprite: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
                    let var2: i32 = ({
                        sprite = u_aol_b.at(var0);
                        sprite.clone()
                    })
                    .um_a_62();
                    for var3 in 0..var2 {
                        ucls_c::um_a_114(var0, var3, Arr::<i32>::NULL, true, false);
                    }
                } else {
                    let mut sprite2: Ref<animated_sprite::AnimatedSprite> = Ref::<animated_sprite::AnimatedSprite>::NULL;
                    let var5: i32 = ({
                        sprite2 = u_aol_b.at(var0);
                        sprite2.clone()
                    })
                    .um_a_62();
                    for var6 in 0..var5 {
                        ucls_c::um_a_114(var0, var6, Arr::<i32>::NULL, true, true);
                    }
                }
            }
            var0 += 1;
        }
    }
}

pub fn get_scenery_collision_range(var0: i32, var1: i32) -> bool {
    let var2: i32 = var0 & 255;
    if var0 & -16777216 != -16777216 && !k_aas_f.at(var2).is_null() {
        let mut var3: i32 = 0;
        if ({
            var3 = var0 & 2048;
            var3
        }) != 0
        {
            var3 = get_left_lane_block_edge(var1);
            u_i_ae.set(-(k_aas_f.at(var2).at(1) as i32) + var3);
            u_i_af.set(-(k_aas_f.at(var2).at(0) as i32) + var3);
        } else {
            var3 = get_right_lane_block_edge(var1);
            u_i_ae.set(k_aas_f.at(var2).at(0) as i32 + var3);
            u_i_af.set(k_aas_f.at(var2).at(1) as i32 + var3);
        }
        return true;
    } else {
        return false;
    }
    unreachable!()
}

pub fn draw_scenery_object_if_visible(var0: i32, var1: i32, var2: i32) {
    if SEGMENT_ROADSIDE_IMAGE.at((SLOT_SEGMENT_INDEX.at(var1) << 1) + 1) as i32 != 6 {
        um_h_353(var0, var1, var2, var0 & 3072);
    }
}

pub fn is_event_object_for_current_variant(mut var0: i32) -> bool {
    var0 = (var0 & 3840) >> 8;
    let var1: i32 = 0;
    return RACE_VARIANT_INDEX.at(var1) as i32 == var0;
}

pub fn um_s_413(mut var0: i32) -> i32 {
    var0 &= 255;
    let mut var1: i32 = 0;
    let ints: Arr<Arr<i32>> = EVENT_EXTRA_INTS.at(RACE_TRACK_INDEX.at(var1) as i32);
    var1 = 0;
    let mut var3: i32 = 0;
    return if ({
        var3 = ints.at(RACE_VARIANT_INDEX.at(var1) as i32).at(var0);
        var3
    }) & 32768
        != 0
    {
        PLAYER_RACER.get().lap.get()
    } else {
        (var3 & 28672) >> 12
    };
}

pub fn um_h_353(mut var0: i32, var1: i32, var2: i32, var3: i32) {
    let var4: i32 = var0 & 255;
    let mut var5: i32 = 0;
    let var6: bool = var3 & 2048 != 0;
    let var7: bool = var3 & 1024 != 0;
    let var8: i32 = SLOT_CAMERA_X.at(var1);
    let var9: i32 = SLOT_CAMERA_DEPTH.at(var1);
    let mut var10: i32 = MAYBE_SLOT_CAMERA_Y.at(var1);
    let var11: i32 = SLOT_CAMERA_X.at(var1 + 1);
    let var12: i32 = SLOT_CAMERA_DEPTH.at(var1 + 1);
    let mut var13: i32 = MAYBE_SLOT_CAMERA_Y.at(var1 + 1);
    if var0 & 768 != 0 {
        var10 -= ROAD_HALF_WIDTH.get() * 3 / 4;
        var13 -= ROAD_HALF_WIDTH.get() * 5 / 4;
    }
    let var14: i32 = k_ai_aK.at(var4);
    for var15 in 0..var14 {
        let mut shorts: Arr<i16> = Arr::<i16>::NULL;
        if ({
            shorts = k_aaas_a.at(var4).at(var15);
            shorts.clone()
        })
        .at(0) as i32
            == 0
        {
            var5 = shorts.at(3) as i32 + ((shorts.at(2) as i32) << 8) + ((shorts.at(1) as i32) << 16);
        } else if shorts.at(0) as i32 == 2 {
            let mut var17: i32 = 0;
            if (({
                var17 = shorts.at(11) as i32;
                var17
            }) != 2
                || var1 < 11)
                && (var17 != 3 || var1 < 7)
                && (var17 != 4 || var1 >= 11)
            {
                let var18: i32 = shorts.at(3) as i32 + SLOT_CAMERA_DEPTH.at(var1);
                let var19: i32 = i32::max(i32::max(shorts.at(2) as i32, shorts.at(5) as i32), shorts.at(8) as i32)
                    - i32::min(i32::min(shorts.at(2) as i32, shorts.at(5) as i32), shorts.at(8) as i32);
                let var20: i32 = shorts.at(3) as i32;
                let var21: i32 = shorts.at(6) as i32;
                let var22: i32 = shorts.at(9) as i32;
                let mut var23: i32 = 1024 - var20;
                let mut var24: i32 = 1024 - var21;
                let var25: i32 = 1024 - var22;
                let var26: i32 = (var12 * var20 >> 10) + (var9 * var23 >> 10);
                let var27: i32 = (var12 * var21 >> 10) + (var9 * var24 >> 10);
                let var28: i32 = (var12 * var22 >> 10) + (var9 * var25 >> 10);
                let mut var29: i32 = 0;
                if (if ({
                    var29 = if var26 > var27 { var26 } else { var27 };
                    var29
                }) > var28
                {
                    var29
                } else {
                    var28
                }) >= 10
                {
                    let mut var30: i32 = 0;
                    let mut var31: i32 = 0;
                    if shorts.at(1) as i32 & 16384 != 0 {
                        var31 = {
                            var30 = if var2 != 0 {
                                ROAD_HALF_WIDTH.get() + var2
                            } else {
                                if var6 {
                                    k_ai_aF.at(var1)
                                } else {
                                    k_ai_aG.at(var1)
                                }
                            };
                            var30
                        };
                        var17 = var30;
                    } else {
                        var30 = var2;
                        var31 = var2;
                        var17 = var2;
                    }
                    var29 = shorts.at(2) as i32;
                    let var32: i32 = shorts.at(5) as i32;
                    let mut var33: i32 = shorts.at(8) as i32;
                    let mut var34: i32 = shorts.at(4) as i32;
                    let var35: i32 = shorts.at(7) as i32;
                    let var36: i32 = shorts.at(10) as i32;
                    if var6 {
                        var30 += -var29 + (var11 * var20 >> 10) + (var8 * var23 >> 10);
                        var31 += -var32 + (var11 * var21 >> 10) + (var8 * var24 >> 10);
                        var17 += -var33 + (var11 * var22 >> 10) + (var8 * var25 >> 10);
                    } else {
                        var30 += var29 + (var11 * var20 >> 10) + (var8 * var23 >> 10);
                        var31 += var32 + (var11 * var21 >> 10) + (var8 * var24 >> 10);
                        var17 += var33 + (var11 * var22 >> 10) + (var8 * var25 >> 10);
                    }
                    var33 = var34 + (var13 * var20 >> 10) + (var10 * var23 >> 10);
                    var34 = var35 + (var13 * var21 >> 10) + (var10 * var24 >> 10);
                    var24 = var36 + (var13 * var22 >> 10) + (var10 * var25 >> 10);
                    var23 = var36 + (var13 * var20 >> 10) + (var10 * var23 >> 10);
                    let var37: i32 = shorts.at(1) as i32;
                    let var38: i32 = var19;
                    let var39: i32 = var18;
                    let var40: i32 = var3;
                    let var41: i32 = var37;
                    let mut var42: i32 = var5;
                    let var43: i32 = var23;
                    let mut var44: i32 = var24;
                    let mut var45: i32 = var28;
                    let mut var46: i32 = var17;
                    let mut var47: i32 = var34;
                    let mut var48: i32 = var27;
                    let mut var49: i32 = var31;
                    let mut var50: i32 = var33;
                    let mut var51: i32 = var26;
                    let mut var52: i32 = var30;
                    if (var51 <= 15360 || var48 <= 15360 || var45 <= 15360)
                        && (var51 > 10 || var48 > 10 || var45 > 10)
                        && (var41 & 256 == 0 || var51 <= 11520 || var48 <= 11520 || var45 <= 11520)
                    {
                        if var41 & 4096 != 0 {
                            if var51 < 10 {
                                var51 = 10;
                            }
                            if var45 < 10 {
                                let var53: i32 = var49 - var52;
                                let var54: i32 = var48 - var51;
                                let var55: i32 = 10 - var51;
                                var49 = var52
                                    + ((var53 << device_config::FIXED_POINT_SHIFT) / var54 * var55
                                        >> device_config::FIXED_POINT_SHIFT);
                                var48 = 10;
                                var45 = 10;
                            }
                            if var48 >= 10 {
                                let mut var56: i32 = SCREEN_CENTER_X.get() + var52 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                                let mut var57: i32 = MAYBE_CAMERA_PRESET.get() - var50 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                                let mut var58: i32 = SCREEN_CENTER_X.get() + var49 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                                let mut var59: i32 = MAYBE_CAMERA_PRESET.get() - var47 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                                let mut var60: i32 = MAYBE_CAMERA_PRESET.get() - var44 * MAYBE_CAMERA_PRESET_PARAM.get() / var45;
                                let mut var61: i32 = MAYBE_CAMERA_PRESET.get() - var43 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                                let var62: bool = var40 & 2048 != 0;
                                let var63: bool = var40 & 1024 != 0;
                                if var56 > var58 {
                                    if !var62 {
                                        continue;
                                    }
                                    let mut var64: i32 = var56;
                                    var56 = var58;
                                    var58 = var64;
                                    var64 = var57;
                                    var57 = var59;
                                    var59 = var64;
                                    var64 = var60;
                                    var60 = var61;
                                    var61 = var64;
                                } else if var56 < var56 && var62 {
                                    continue;
                                }
                                ucls_c::um_a_72(var42 >> 8 & 255);
                                if var51 == var48 && var48 == var45 {
                                    let var65: i32 =
                                        (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var39;
                                    let var66: i32 = i32::wrapping_abs(var38) * var65
                                        / ucls_c::um_a_101(var42 & 255, 0, 0, game_engine::FIXED_ONE.get(), true);
                                    let var67: i32 = var42 & 255;
                                    let mut var68: i32 = 0;
                                    if var63 {
                                        if var62 {
                                            let var69: i32 = var58;
                                            var68 = i32::max(var56, var69);
                                        } else {
                                            let var70: i32 = var58;
                                            var68 = i32::min(var56, var70);
                                        }
                                        var68 += 1;
                                    } else {
                                        let var71: i32 = var58;
                                        var68 = i32::min(var56, var71);
                                    }
                                    ucls_c::um_a_98(var67, 0, var66, var68, var57, if var63 { 1 } else { 0 }, true, 0, false);
                                } else {
                                    ucls_c::um_a_93(
                                        var42 & 255,
                                        0,
                                        var56,
                                        var58,
                                        var57,
                                        var59,
                                        var60,
                                        var61,
                                        if var63 { 1 } else { 0 },
                                        true,
                                    );
                                }
                                ucls_c::um_a_63();
                            }
                        } else {
                            let mut var72: i32 = 0;
                            if var51 > k_i_dI.get() {
                                var72 = (var51 - k_i_dI.get() << 8) / (15360 - k_i_dI.get());
                            }
                            if var72 != 0 {
                                if var41 & 512 != 0 {
                                    var42 = blend_colors(
                                        get_sun_glare_color_for(u_i_eb.get(), (var52 + var49 + var46) / 3, k_i_dG.get()),
                                        var42,
                                        var72,
                                    );
                                } else {
                                    var42 = blend_colors(um_k_376(u_i_eb.get(), (var52 + var49 + var46) / 3), var42, var72);
                                }
                            }
                            let var73: i32 = var42;
                            game_engine::GRAPHICS.get().set_color(var73);
                            if var51 < 10 && var48 < 10 {
                                let var74: i32 = var52 - var46;
                                let var75: i32 = var49 - var46;
                                let var76: i32 = var51 - var45;
                                let var77: i32 = var48 - var45;
                                let var78: i32 = var50 - var44;
                                let var79: i32 = var47 - var44;
                                let var80: i32 = 10 - var45;
                                var52 = var46
                                    + ((var74 << device_config::FIXED_POINT_SHIFT) / var76 * var80
                                        >> device_config::FIXED_POINT_SHIFT);
                                var49 = var46
                                    + ((var75 << device_config::FIXED_POINT_SHIFT) / var77 * var80
                                        >> device_config::FIXED_POINT_SHIFT);
                                var50 = var44
                                    + ((var78 << device_config::FIXED_POINT_SHIFT) / var76 * var80
                                        >> device_config::FIXED_POINT_SHIFT);
                                var47 = var44
                                    + ((var79 << device_config::FIXED_POINT_SHIFT) / var77 * var80
                                        >> device_config::FIXED_POINT_SHIFT);
                                var51 = 10;
                                var48 = 10;
                            } else if var48 < 10 && var45 < 10 {
                                let var81: i32 = var49 - var52;
                                let var82: i32 = var46 - var52;
                                let var83: i32 = var48 - var51;
                                let var84: i32 = var45 - var51;
                                let var85: i32 = var47 - var50;
                                let var86: i32 = var44 - var50;
                                let var87: i32 = 10 - var51;
                                var49 = var52
                                    + ((var81 << device_config::FIXED_POINT_SHIFT) / var83 * var87
                                        >> device_config::FIXED_POINT_SHIFT);
                                var46 = var52
                                    + ((var82 << device_config::FIXED_POINT_SHIFT) / var84 * var87
                                        >> device_config::FIXED_POINT_SHIFT);
                                var47 = var50
                                    + ((var85 << device_config::FIXED_POINT_SHIFT) / var83 * var87
                                        >> device_config::FIXED_POINT_SHIFT);
                                var44 = var50
                                    + ((var86 << device_config::FIXED_POINT_SHIFT) / var84 * var87
                                        >> device_config::FIXED_POINT_SHIFT);
                                var48 = 10;
                                var45 = 10;
                            } else if var51 < 10 && var45 < 10 {
                                let var88: i32 = var52 - var49;
                                let var89: i32 = var46 - var49;
                                let var90: i32 = var51 - var48;
                                let var91: i32 = var45 - var48;
                                let var92: i32 = var50 - var47;
                                let var93: i32 = var44 - var47;
                                let var94: i32 = 10 - var48;
                                var52 = var49
                                    + ((var88 << device_config::FIXED_POINT_SHIFT) / var90 * var94
                                        >> device_config::FIXED_POINT_SHIFT);
                                var46 = var49
                                    + ((var89 << device_config::FIXED_POINT_SHIFT) / var91 * var94
                                        >> device_config::FIXED_POINT_SHIFT);
                                var50 = var47
                                    + ((var92 << device_config::FIXED_POINT_SHIFT) / var90 * var94
                                        >> device_config::FIXED_POINT_SHIFT);
                                var44 = var47
                                    + ((var93 << device_config::FIXED_POINT_SHIFT) / var91 * var94
                                        >> device_config::FIXED_POINT_SHIFT);
                                var51 = 10;
                                var45 = 10;
                            } else {
                                if var51 < 10 {
                                    let var95: i32 = var49 - var52;
                                    let var96: i32 = var46 - var52;
                                    let var97: i32 = var48 - var51;
                                    let var98: i32 = var45 - var51;
                                    let var99: i32 = var47 - var50;
                                    let var100: i32 = var44 - var50;
                                    let var101: i32 = 10 - var51;
                                    let var102: i32 = var52;
                                    let var103: i32 = var50;
                                    var52 += (var95 << device_config::FIXED_POINT_SHIFT) / var97 * var101
                                        >> device_config::FIXED_POINT_SHIFT;
                                    var50 += (var99 << device_config::FIXED_POINT_SHIFT) / var97 * var101
                                        >> device_config::FIXED_POINT_SHIFT;
                                    let var104: i32 = SCREEN_CENTER_X.get() + var52 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    let var105: i32 = MAYBE_CAMERA_PRESET.get() - var50 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    let mut var106: i32 = SCREEN_CENTER_X.get() + var49 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                                    let mut var107: i32 =
                                        MAYBE_CAMERA_PRESET.get() - var47 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                                    let mut var108: i32 = SCREEN_CENTER_X.get() + var46 * MAYBE_CAMERA_PRESET_PARAM.get() / var45;
                                    let mut var109: i32 =
                                        MAYBE_CAMERA_PRESET.get() - var44 * MAYBE_CAMERA_PRESET_PARAM.get() / var45;
                                    um_a_90(var104, var105, var106, var107, var108, var109);
                                    var106 = var108;
                                    var107 = var109;
                                    var46 = var102
                                        + ((var96 << device_config::FIXED_POINT_SHIFT) / var98 * var101
                                            >> device_config::FIXED_POINT_SHIFT);
                                    var44 = var103
                                        + ((var100 << device_config::FIXED_POINT_SHIFT) / var98 * var101
                                            >> device_config::FIXED_POINT_SHIFT);
                                    var108 = SCREEN_CENTER_X.get() + var46 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    var109 = MAYBE_CAMERA_PRESET.get() - var44 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    um_a_90(var104, var105, var106, var107, var108, var109);
                                    continue;
                                }
                                if var48 < 10 {
                                    let var110: i32 = var52 - var49;
                                    let var111: i32 = var46 - var49;
                                    let var112: i32 = var51 - var48;
                                    let var113: i32 = var45 - var48;
                                    let var114: i32 = var50 - var47;
                                    let var115: i32 = var44 - var47;
                                    let var116: i32 = 10 - var48;
                                    let var117: i32 = var49;
                                    let var118: i32 = var47;
                                    var49 += (var111 << device_config::FIXED_POINT_SHIFT) / var113 * var116
                                        >> device_config::FIXED_POINT_SHIFT;
                                    var47 += (var115 << device_config::FIXED_POINT_SHIFT) / var113 * var116
                                        >> device_config::FIXED_POINT_SHIFT;
                                    let var119: i32 = SCREEN_CENTER_X.get() + var52 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                                    let var120: i32 = MAYBE_CAMERA_PRESET.get() - var50 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                                    let mut var121: i32 = SCREEN_CENTER_X.get() + var49 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    let mut var122: i32 =
                                        MAYBE_CAMERA_PRESET.get() - var47 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    let mut var123: i32 = SCREEN_CENTER_X.get() + var46 * MAYBE_CAMERA_PRESET_PARAM.get() / var45;
                                    let mut var124: i32 =
                                        MAYBE_CAMERA_PRESET.get() - var44 * MAYBE_CAMERA_PRESET_PARAM.get() / var45;
                                    um_a_90(var119, var120, var121, var122, var123, var124);
                                    var123 = var121;
                                    var124 = var122;
                                    var49 = var117
                                        + ((var110 << device_config::FIXED_POINT_SHIFT) / var112 * var116
                                            >> device_config::FIXED_POINT_SHIFT);
                                    var47 = var118
                                        + ((var114 << device_config::FIXED_POINT_SHIFT) / var112 * var116
                                            >> device_config::FIXED_POINT_SHIFT);
                                    var121 = SCREEN_CENTER_X.get() + var49 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    var122 = MAYBE_CAMERA_PRESET.get() - var47 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    um_a_90(var119, var120, var121, var122, var123, var124);
                                    continue;
                                }
                                if var45 < 10 {
                                    let var125: i32 = var52 - var46;
                                    let var126: i32 = var49 - var46;
                                    let var127: i32 = var51 - var45;
                                    let var128: i32 = var48 - var45;
                                    let var129: i32 = var50 - var44;
                                    let var130: i32 = var47 - var44;
                                    let var131: i32 = 10 - var45;
                                    let var132: i32 = var46;
                                    let var133: i32 = var44;
                                    var46 += (var125 << device_config::FIXED_POINT_SHIFT) / var127 * var131
                                        >> device_config::FIXED_POINT_SHIFT;
                                    var44 += (var129 << device_config::FIXED_POINT_SHIFT) / var127 * var131
                                        >> device_config::FIXED_POINT_SHIFT;
                                    let mut var134: i32 = SCREEN_CENTER_X.get() + var52 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                                    let mut var135: i32 =
                                        MAYBE_CAMERA_PRESET.get() - var50 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                                    let var136: i32 = SCREEN_CENTER_X.get() + var49 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                                    let var137: i32 = MAYBE_CAMERA_PRESET.get() - var47 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                                    let mut var138: i32 = SCREEN_CENTER_X.get() + var46 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    let mut var139: i32 =
                                        MAYBE_CAMERA_PRESET.get() - var44 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    um_a_90(var134, var135, var136, var137, var138, var139);
                                    var134 = var138;
                                    var135 = var139;
                                    var46 = var132
                                        + ((var126 << device_config::FIXED_POINT_SHIFT) / var128 * var131
                                            >> device_config::FIXED_POINT_SHIFT);
                                    var44 = var133
                                        + ((var130 << device_config::FIXED_POINT_SHIFT) / var128 * var131
                                            >> device_config::FIXED_POINT_SHIFT);
                                    var138 = SCREEN_CENTER_X.get() + var46 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    var139 = MAYBE_CAMERA_PRESET.get() - var44 * MAYBE_CAMERA_PRESET_PARAM.get() / 10;
                                    um_a_90(var134, var135, var136, var137, var138, var139);
                                    continue;
                                }
                            }
                            let var140: i32 = SCREEN_CENTER_X.get() + var52 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                            let var141: i32 = MAYBE_CAMERA_PRESET.get() - var50 * MAYBE_CAMERA_PRESET_PARAM.get() / var51;
                            let var142: i32 = SCREEN_CENTER_X.get() + var49 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                            let var143: i32 = MAYBE_CAMERA_PRESET.get() - var47 * MAYBE_CAMERA_PRESET_PARAM.get() / var48;
                            let var144: i32 = SCREEN_CENTER_X.get() + var46 * MAYBE_CAMERA_PRESET_PARAM.get() / var45;
                            let var145: i32 = MAYBE_CAMERA_PRESET.get() - var44 * MAYBE_CAMERA_PRESET_PARAM.get() / var45;
                            um_a_90(var140, var141, var142, var143, var144, var145);
                        }
                    }
                }
            }
        } else if shorts.at(0) as i32 == 1 {
            let mut var146: i32 = 0;
            if (({
                var146 = shorts.at(8) as i32;
                var146
            }) != 2
                || var1 < 11)
                && (var146 != 3 || var1 < 7)
                && (var146 != 4 || var1 >= 11)
            {
                let var147: i32 = shorts.at(3) as i32;
                let var148: i32 = shorts.at(6) as i32;
                let var149: i32 = 1024 - var147;
                let var150: i32 = 1024 - var148;
                let mut var151: i32 = 0;
                if ({
                    var151 = (var12 * var147 >> 10) + (var9 * var149 >> 10);
                    var151
                }) >= 10
                {
                    let var152: i32 = (var12 * var148 >> 10) + (var9 * var150 >> 10);
                    let mut var153: i32 = 0;
                    let mut var154: i32 = {
                        var153 = if var2 != 0 {
                            ROAD_HALF_WIDTH.get() + var2
                        } else {
                            if var6 {
                                k_ai_aF.at(var1)
                            } else {
                                k_ai_aG.at(var1)
                            }
                        };
                        var153
                    };
                    let mut var155: i32 = shorts.at(2) as i32;
                    let var156: i32 = shorts.at(5) as i32;
                    let mut var157: i32 = shorts.at(4) as i32;
                    let var158: i32 = shorts.at(7) as i32;
                    if var6 {
                        var153 += -var155 + (var11 * var147 >> 10) + (var8 * var149 >> 10);
                        var154 += -var156 + (var11 * var148 >> 10) + (var8 * var150 >> 10);
                    } else {
                        var153 += var155 + (var11 * var147 >> 10) + (var8 * var149 >> 10);
                        var154 += var156 + (var11 * var148 >> 10) + (var8 * var150 >> 10);
                    }
                    let mut var159: i32 = var157 + (var13 * var147 >> 10) + (var10 * var149 >> 10);
                    var157 = var158 + (var13 * var148 >> 10) + (var10 * var150 >> 10);
                    var153 = SCREEN_CENTER_X.get() + var153 * MAYBE_CAMERA_PRESET_PARAM.get() / var151;
                    var154 = SCREEN_CENTER_X.get() + var154 * MAYBE_CAMERA_PRESET_PARAM.get() / var152;
                    var159 = MAYBE_CAMERA_PRESET.get() - var159 * MAYBE_CAMERA_PRESET_PARAM.get() / var151;
                    var157 = MAYBE_CAMERA_PRESET.get() - var157 * MAYBE_CAMERA_PRESET_PARAM.get() / var152;
                    if var153 != var154 || var159 != var157 {
                        if var153 > var154 {
                            let var160: i32 = var153;
                            var153 = var154;
                            var154 = var160;
                        }
                        if var159 > var157 {
                            let var161: i32 = var159;
                            var159 = var157;
                            var157 = var161;
                        }
                        let mut var162: i32 = 0;
                        if var151 > k_i_dI.get() {
                            var162 = (var151 - k_i_dI.get() << 8) / (15360 - k_i_dI.get());
                        }
                        if var162 != 0 {
                            var155 = k_i_dH.get();
                            if u_i_dO.get() == 1 {
                                var155 = um_k_376(u_i_eb.get(), (var153 + var154) / 2);
                            }
                            var5 = blend_colors(var155, var5, var162);
                        }
                        let var163: i32 = var5;
                        game_engine::GRAPHICS.get().set_color(var163);
                        fill_rect_clipped(var153, var159, var154 - var153, var157 - var159);
                    }
                }
            }
        } else if shorts.at(0) as i32 == 3 {
            let mut var164: i32 = 0;
            if (({
                var164 = shorts.at(8) as i32;
                var164
            }) != 2
                || var1 < 11)
                && (var164 != 3 || var1 < 7)
                && (var164 != 4 || var1 >= 11)
            {
                let var165: i32 = shorts.at(3) as i32;
                let var166: i32 = shorts.at(6) as i32;
                let var167: i32 = 1024 - var165;
                let var168: i32 = 1024 - var166;
                let mut var169: i32 = (var12 * var165 >> 10) + (var9 * var167 >> 10);
                let mut var170: i32 = (var12 * var166 >> 10) + (var9 * var168 >> 10);
                if var169 >= 10 || var170 >= 10 {
                    let mut var171: i32 = 0;
                    let mut var172: i32 = {
                        var171 = if var2 != 0 {
                            ROAD_HALF_WIDTH.get() + var2
                        } else {
                            if var6 {
                                k_ai_aF.at(var1)
                            } else {
                                k_ai_aG.at(var1)
                            }
                        };
                        var171
                    };
                    let var173: i32 = shorts.at(2) as i32;
                    let var174: i32 = shorts.at(5) as i32;
                    let mut var175: i32 = shorts.at(4) as i32;
                    let var176: i32 = shorts.at(7) as i32;
                    let mut var177: i32 = var175 + (var13 * var165 >> 10) + (var10 * var167 >> 10);
                    var175 = var176 + (var13 * var166 >> 10) + (var10 * var168 >> 10);
                    if var6 {
                        var171 += -var173 + (var11 * var165 >> 10) + (var8 * var167 >> 10);
                        var172 += -var174 + (var11 * var166 >> 10) + (var8 * var168 >> 10);
                    } else {
                        var171 += var173 + (var11 * var165 >> 10) + (var8 * var167 >> 10);
                        var172 += var174 + (var11 * var166 >> 10) + (var8 * var168 >> 10);
                    }
                    if var169 < 10 {
                        var171 = var172 - (var172 - var171) * (var170 - 10) / (var170 - var169);
                        var177 = var175 - (var175 - var177) * (var170 - 10) / (var170 - var169);
                        var169 = 10;
                    } else if var170 < 10 {
                        var172 = var171 - (var171 - var172) * (var169 - 10) / (var169 - var170);
                        var175 = var177 - (var177 - var175) * (var169 - 10) / (var169 - var170);
                        var170 = 10;
                    }
                    var171 = SCREEN_CENTER_X.get() + var171 * MAYBE_CAMERA_PRESET_PARAM.get() / var169;
                    var172 = SCREEN_CENTER_X.get() + var172 * MAYBE_CAMERA_PRESET_PARAM.get() / var170;
                    var177 = MAYBE_CAMERA_PRESET.get() - var177 * MAYBE_CAMERA_PRESET_PARAM.get() / var169;
                    var175 = MAYBE_CAMERA_PRESET.get() - var175 * MAYBE_CAMERA_PRESET_PARAM.get() / var170;
                    if var171 != var172 || var177 != var175 {
                        let mut var178: i32 = 0;
                        if var169 > k_i_dI.get() {
                            var178 = (var169 - k_i_dI.get() << 8) / (15360 - k_i_dI.get());
                        }
                        if var178 != 0 {
                            let mut var179: i32 = k_i_dH.get();
                            if u_i_dO.get() == 1 {
                                var179 = um_k_376(u_i_eb.get(), (var171 + var172) / 2);
                            }
                            var5 = blend_colors(var179, var5, var178);
                        }
                        let var180: i32 = var5;
                        game_engine::GRAPHICS.get().set_color(var180);
                        let mut var181: i32 = var175;
                        let mut var182: i32 = var172;
                        let mut var183: i32 = var177;
                        let mut var184: i32 = var171;
                        let mut var185: i32 = 0;
                        let var186: i32 = ({
                            var185 = game_engine::um_a_159(game_engine::GRAPHICS.get());
                            var185
                        }) + game_engine::um_c_293(game_engine::GRAPHICS.get());
                        let mut var187: i32 = 0;
                        let var188: i32 = ({
                            var187 = game_engine::um_b_269(game_engine::GRAPHICS.get());
                            var187
                        }) + game_engine::um_d_313(game_engine::GRAPHICS.get());
                        let mut var189: i32 = 0;
                        let mut var190: i32 = 0;
                        if var184 < var182 {
                            if var184 >= var186 || var182 < var185 {
                                continue;
                            }
                            var189 = var184;
                            var190 = var182;
                            if var184 < var185 {
                                var183 += (var181 - var183) * (var185 - var184) / (var182 - var184);
                                var184 = var185;
                                var189 = var185;
                            }
                            if var182 >= var186 {
                                var181 -= (var181 - var183) * (var182 - var186 + 1) / (var182 - var184);
                                var190 = {
                                    var182 = var186 - 1;
                                    var182
                                };
                            }
                        } else if var184 == var182 {
                            if var183 == var181
                                || var184 >= var186
                                || var184 < var185
                                || i32::max(var183, var181) < var187
                                || i32::min(var183, var181) >= var188
                            {
                                continue;
                            }
                            var190 = var184;
                            var189 = var184;
                        } else {
                            if var182 >= var186 || var184 < var185 {
                                continue;
                            }
                            var189 = var182;
                            var190 = var184;
                            if var182 < var185 {
                                var181 += (var183 - var181) * (var185 - var182) / (var184 - var182);
                                var182 = var185;
                                var189 = var185;
                            }
                            if var184 >= var186 {
                                var183 -= (var183 - var181) * (var184 - var186 + 1) / (var184 - var182);
                                var190 = {
                                    var184 = var186 - 1;
                                    var184
                                };
                            }
                        }
                        if if var183 < var181 {
                            var183 < var188 && var181 >= var187
                        } else {
                            if var183 == var181 {
                                var184 != var182 && var183 < var188 && var183 >= var187 && var189 < var186 && var190 >= var185
                            } else {
                                var181 < var188 && var183 >= var187
                            }
                        } {
                            game_engine::um_c_289(var184, var183, var182, var181);
                        }
                    }
                }
            }
        } else {
            let mut var191: i32 = 0;
            if shorts.at(0) as i32 == 6
                && (({
                    var191 = shorts.at(9) as i32;
                    var191
                }) != 2
                    || var1 < 11)
                && (var191 != 3 || var1 < 7)
                && (var191 != 4 || var1 >= 11)
            {
                let var192: i32 = shorts.at(3) as i32;
                let var193: i32 = shorts.at(6) as i32;
                let mut var194: i32 = 0;
                if ({
                    var194 = SLOT_CAMERA_DEPTH.at(var1) + var192;
                    var194
                }) >= 10
                {
                    let var195: i32 = shorts.at(8) as i32 & 255;
                    let mut var196: i32 = shorts.at(2) as i32;
                    let var197: i32 = shorts.at(5) as i32;
                    let var198: i32 = shorts.at(4) as i32;
                    let mut var199: i32 = 0;
                    let mut var200: i32 = 0;
                    if var6 {
                        var199 = (if var2 != 0 { ROAD_HALF_WIDTH.get() + var2 } else { k_ai_aF.at(var1) }) - var196
                            + var11 * var192 / 1024
                            + var8 * (1024 - var192) / 1024;
                        var200 = (if var2 != 0 { ROAD_HALF_WIDTH.get() + var2 } else { k_ai_aF.at(var1) }) - var197
                            + var11 * var193 / 1024
                            + var8 * (1024 - var193) / 1024;
                    } else {
                        var199 = (if var2 != 0 { ROAD_HALF_WIDTH.get() + var2 } else { k_ai_aG.at(var1) })
                            + var196
                            + var11 * var192 / 1024
                            + var8 * (1024 - var192) / 1024;
                        var200 = (if var2 != 0 { ROAD_HALF_WIDTH.get() + var2 } else { k_ai_aG.at(var1) })
                            + var197
                            + var11 * var193 / 1024
                            + var8 * (1024 - var193) / 1024;
                    }
                    let mut var201: i32 =
                        MAYBE_SLOT_CAMERA_Y.at(var1 + 1) * var192 / 1024 + MAYBE_SLOT_CAMERA_Y.at(var1) * (1024 - var192) / 1024;
                    var191 = (MAYBE_CAMERA_PRESET_PARAM.get() << device_config::FIXED_POINT_SHIFT) / var194;
                    var196 = i32::wrapping_abs({
                        var194 = var200 - var199;
                        var194
                    }) * var191;
                    var199 = SCREEN_CENTER_X.get() + (var199 * var191 >> device_config::FIXED_POINT_SHIFT);
                    var200 = SCREEN_CENTER_X.get() + (var200 * var191 >> device_config::FIXED_POINT_SHIFT);
                    var201 = MAYBE_CAMERA_PRESET.get() - game_engine::fixed_to_int(var201 * var191);
                    if shorts.at(10) as i32 != 0 {
                        var194 = shorts.at(11) as i32 & 15;
                        var0 = shorts.at(10) as i32;
                        let mut var202: i32 = game_engine::u_i_c2.get() % var0;
                        if var194 == 1 && GAME_STATE.get() == 41 && RACE_START_PHASE.get() < 3 {
                            var202 = 0;
                        } else if var194 == 1 && GAME_STATE.get() != 41 {
                            var202 = var0 - 1;
                        } else if var194 == 1 {
                            var0 = 4000;
                            var202 = 4000 - (START_COUNTDOWN_REMAINING_MS.get() + COUNTDOWN_TIMER_MS.get());
                            var0 += 1;
                        }
                        let mut var203: i32 = 0;
                        if ({
                            var203 = var196 / ucls_c::um_a_101(var195, 0, 0, game_engine::FIXED_ONE.get(), true);
                            var203
                        }) > game_engine::FIXED_ONE.get()
                        {
                            var201 -= var198 * var191 / var203;
                        } else {
                            var201 -= var198 * var191 >> device_config::FIXED_POINT_SHIFT;
                        }
                        let mut var204: i32 = 0;
                        if var7 {
                            if var6 {
                                let var205: i32 = var200;
                                var204 = i32::max(var199, var205);
                            } else {
                                let var206: i32 = var200;
                                var204 = i32::min(var199, var206);
                            }
                        } else {
                            let var207: i32 = var200;
                            var204 = i32::min(var199, var207);
                        }
                        ucls_c::um_a_95(var195, 0, var203, var204, var201, if var7 { 1 } else { 0 }, var202, var0, true, false);
                    } else {
                        var194 = 0;
                        let mut var208: i32 = 0;
                        if ({
                            var208 = shorts.at(11) as i32;
                            var208
                        }) & 15
                            == 2
                        {
                            let mut var209: i32 = var208 >> 4;
                            let mut var210: i32 = u_ai_s.at(RACERS.at((var209 - 1) / 7).racer_id.get());
                            var209 = (var209 - 1) % 7 + 1;
                            var208 = (i32::wrapping_abs(var210) & game_engine::FIXED_ONE.get() - 1) * 999
                                / game_engine::FIXED_ONE.get();
                            let mut var211: i32 = 0;
                            let var212: i32 = ({
                                var211 = i32::wrapping_abs(var210) >> device_config::FIXED_POINT_SHIFT;
                                var211
                            }) / 60;
                            var210 = var211 % 60;
                            match var209 {
                                1 => {
                                    var194 = var212 / 10;
                                }
                                2 => {
                                    var194 = var212 % 10;
                                }
                                3 => {
                                    var194 = var210 / 10;
                                }
                                4 => {
                                    var194 = var210 % 10;
                                }
                                5 => {
                                    var194 = var208 / 100;
                                }
                                6 => {
                                    var194 = var208 % 100 / 10;
                                }
                                7 => {
                                    var194 = var208 % 10;
                                }
                                _ => {}
                            }
                            var194 += 1;
                        }
                        let mut var213: i32 = 0;
                        if ({
                            var213 = var196 / ucls_c::um_a_101(var195, var194, 0, game_engine::FIXED_ONE.get(), true);
                            var213
                        }) > game_engine::FIXED_ONE.get()
                        {
                            var201 -= var198 * var191 / var213;
                        } else {
                            var201 -= var198 * var191 >> device_config::FIXED_POINT_SHIFT;
                        }
                        ucls_c::um_a_72(0);
                        let mut var214: i32 = 0;
                        if var7 {
                            if var6 {
                                var191 = var200;
                                var214 = i32::max(var199, var191);
                            } else {
                                var191 = var200;
                                var214 = i32::min(var199, var191);
                            }
                        } else {
                            let var215: i32 = var200;
                            var214 = i32::min(var199, var215);
                        }
                        ucls_c::um_a_98(var195, var194, var213, var214, var201, if var7 { 1 } else { 0 }, true, 0, false);
                    }
                }
            }
        }
    }
}

pub fn um_a_90(mut var0: i32, mut var1: i32, mut var2: i32, mut var3: i32, mut var4: i32, mut var5: i32) {
    let screen_height2: i32 = device_config::SCREEN_HEIGHT.get();
    let screen_width2: i32 = device_config::SCREEN_WIDTH.get();
    let mut var8: i32 = i32::min(var3, var5);
    if i32::min(var1, var8) <= screen_height2 {
        var8 = i32::max(var3, var5);
        if i32::max(var1, var8) >= 0 {
            var8 = i32::min(var2, var4);
            if i32::min(var0, var8) <= screen_width2 {
                var8 = i32::max(var2, var4);
                if i32::max(var0, var8) >= 0 {
                    if (var2 - var0) * (var5 - var1) != (var4 - var0) * (var3 - var1) {
                        let mut var9: i32 = 0;
                        let mut var10: i32 = 0;
                        if var0 < 0 {
                            var9 = 1;
                        } else if var0 >= screen_width2 {
                            var10 = 1;
                        }
                        if var2 < 0 {
                            var9 |= 2;
                        } else if var2 >= screen_width2 {
                            var10 |= 2;
                        }
                        if var4 < 0 {
                            var9 |= 4;
                        } else if var4 >= screen_width2 {
                            var10 |= 4;
                        }
                        match var9 {
                            3 => {
                                var1 += (var5 - var1) * (0 - var0) / (var4 - var0);
                                var3 += (var5 - var3) * (0 - var2) / (var4 - var2);
                                var2 = 0;
                                var0 = 0;
                            }
                            5 => {
                                var1 += (var3 - var1) * (0 - var0) / (var2 - var0);
                                var5 += (var3 - var5) * (0 - var4) / (var2 - var4);
                                var4 = 0;
                                var0 = 0;
                            }
                            6 => {
                                var3 += (var1 - var3) * (0 - var2) / (var0 - var2);
                                var5 += (var1 - var5) * (0 - var4) / (var0 - var4);
                                var4 = 0;
                                var2 = 0;
                            }
                            7 => {
                                return;
                            }
                            _ => {}
                        }
                        match var10 {
                            3 => {
                                var1 += (var5 - var1) * (screen_width2 - var0 - 1) / (var4 - var0);
                                var3 += (var5 - var3) * (screen_width2 - var2 - 1) / (var4 - var2);
                                var0 = {
                                    var2 = screen_width2 - 1;
                                    var2
                                };
                            }
                            5 => {
                                var1 += (var3 - var1) * (screen_width2 - var0 - 1) / (var2 - var0);
                                var5 += (var3 - var5) * (screen_width2 - var4 - 1) / (var2 - var4);
                                var0 = {
                                    var4 = screen_width2 - 1;
                                    var4
                                };
                            }
                            6 => {
                                var3 += (var1 - var3) * (screen_width2 - var2 - 1) / (var0 - var2);
                                var5 += (var1 - var5) * (screen_width2 - var4 - 1) / (var0 - var4);
                                var2 = {
                                    var4 = screen_width2 - 1;
                                    var4
                                };
                            }
                            7 => {
                                return;
                            }
                            _ => {}
                        }
                        let mut var11: i32 = 0;
                        var9 = 0;
                        if var1 < 0 {
                            var11 = 1;
                        } else if var1 >= screen_height2 {
                            var9 = 1;
                        }
                        if var3 < 0 {
                            var11 |= 2;
                        } else if var3 >= screen_height2 {
                            var9 |= 2;
                        }
                        if var5 < 0 {
                            var11 |= 4;
                        } else if var5 >= screen_height2 {
                            var9 |= 4;
                        }
                        match var11 {
                            3 => {
                                var0 += (var4 - var0) * (0 - var1) / (var5 - var1);
                                var2 += (var4 - var2) * (0 - var3) / (var5 - var3);
                                var3 = 0;
                                var1 = 0;
                            }
                            5 => {
                                var0 += (var2 - var0) * (0 - var1) / (var3 - var1);
                                var4 += (var2 - var4) * (0 - var5) / (var3 - var5);
                                var5 = 0;
                                var1 = 0;
                            }
                            6 => {
                                var2 += (var0 - var2) * (0 - var3) / (var1 - var3);
                                var4 += (var0 - var4) * (0 - var5) / (var1 - var5);
                                var5 = 0;
                                var3 = 0;
                            }
                            7 => {
                                return;
                            }
                            _ => {}
                        }
                        match var9 {
                            3 => {
                                var0 += (var4 - var0) * (screen_height2 - var1 - 1) / (var5 - var1);
                                var2 += (var4 - var2) * (screen_height2 - var3 - 1) / (var5 - var3);
                                var1 = {
                                    var3 = screen_height2 - 1;
                                    var3
                                };
                            }
                            5 => {
                                var0 += (var2 - var0) * (screen_height2 - var1 - 1) / (var3 - var1);
                                var4 += (var2 - var4) * (screen_height2 - var5 - 1) / (var3 - var5);
                                var1 = {
                                    var5 = screen_height2 - 1;
                                    var5
                                };
                            }
                            6 => {
                                var2 += (var0 - var2) * (screen_height2 - var3 - 1) / (var1 - var3);
                                var4 += (var0 - var4) * (screen_height2 - var5 - 1) / (var1 - var5);
                                var3 = {
                                    var5 = screen_height2 - 1;
                                    var5
                                };
                            }
                            7 => {
                                return;
                            }
                            _ => {}
                        }
                        var5 = var5;
                        var4 = var4;
                        var3 = var3;
                        var2 = var2;
                        var1 = var1;
                        var0 = var0;
                        game_engine::GRAPHICS.get().fill_triangle(var0, var1, var2, var3, var4, var5);
                    }
                }
            }
        }
    }
}

pub fn um_ar_234() {
    u_i_ec.set(u_i_eW.get() + 70);
    u_i_ed.set(u_i_ed.assign(u_i_eV.get() + 167) % u_i_eZ.get());
    while u_i_ed.get() < 0 {
        u_i_ed.set(u_i_ed.get() + u_i_eZ.get());
    }
    let mut var0: bool = false;
    'label25: {
        let mut var1: i32 = SEGMENT_ROADSIDE_IMAGE.at(PLAYER_RACER.get().segment_index.get() << 1) as i32;
        if k_as_j.at(var1) as i32 != 7
            && k_as_j.at(var1) as i32 != 13
            && k_as_j.at(var1) as i32 != 8
            && k_as_j.at(var1) as i32 != 23
        {
            var1 = 0;
            if RACE_TRACK_INDEX.at(var1) as i32 != 3 {
                var0 = true;
                break 'label25;
            }
        }
        var0 = false;
    }
    u_z_ac.set(var0);
    if u_i_ed.get() >= -20 && u_i_ed.get() <= 0 + u_i_fr.get() + 20 {
        let mut var2: i32 = 0;
        u_i_eb.set({
            var2 = u_i_ed.get() - (0 + u_i_fr.get() / 2);
            var2
        });
    } else {
        u_i_eb.set(u_i_eb.get() >> 1);
        u_z_ac.set(false);
    }
}

pub fn um_k_376(var0: i32, var1: i32) -> i32 {
    return get_sun_glare_color_for(var0, var1, k_i_dH.get());
}

pub fn get_sun_glare_color_for(mut var0: i32, mut var1: i32, var2: i32) -> i32 {
    if ({
        var0 = var0 - var1;
        var0
    }) <= 10
    {
        return -1;
    }
    if var0 >= 10 {
        return var2;
    }
    var1 = (var2 as u32 >> 8) as i32 & 255;
    let var3: i32 = (var2 as u32 >> 4) as i32 & 255;
    let var4: i32 = var2 & 255;
    let mut var5: i32 = 255 - var1;
    let mut var6: i32 = 255 - var3;
    let mut var7: i32 = 255 - var4;
    var5 = var1 + (var0 - 10) * var5 / 190;
    var6 = var3 + (var0 - 10) * var6 / 190;
    var7 = var4 + (var0 - 10) * var7 / 190;
    if var5 > 255 {
        var5 = 255;
    }
    if var6 > 255 {
        var6 = 255;
    }
    if var7 > 255 {
        var7 = 255;
    }
    return var2 & -16777216 | var5 << 8 | var6 << 4 | var7;
}

pub fn um_a_204(ints: Arr<i32>) -> bool {
    return um_a_86(ints.at(0), ints.at(1), ints.at(2), ints.at(3));
}

pub fn um_a_86(var0: i32, var1: i32, var2: i32, var3: i32) -> bool {
    return km_a_120(u_i_eg.get(), u_i_eh.get(), var0, var1, var2, var3);
}

pub fn um_b_275(ints: Arr<i32>) -> bool {
    return um_b_255(ints.at(0), ints.at(1), ints.at(2), ints.at(3));
}

pub fn um_k_372() -> bool {
    return u_i_em.get() != -1
        && u_i_en.get() != -1
        && (if u_ai_aD.get().is_null() {
            false
        } else {
            if u_ai_aD.len() < 4 {
                false
            } else {
                km_a_120(u_i_ek.get(), u_i_el.get(), u_ai_aD.at(0), u_ai_aD.at(1), u_ai_aD.at(2), u_ai_aD.at(3))
            }
        });
}

pub fn um_b_255(var0: i32, var1: i32, var2: i32, var3: i32) -> bool {
    return km_a_120(u_i_ek.get(), u_i_el.get(), var0, var1, var2, var3);
}

pub fn km_a_120(var0: i32, var1: i32, var2: i32, var3: i32, var4: i32, var5: i32) -> bool {
    rt::host_hit_4(var2, var3, var4, var5);
    if hd::MENU.get()
        && var2 == 0
        && var3 == 0
        && var4 == device_config::SCREEN_WIDTH.get()
        && var5 == device_config::SCREEN_HEIGHT.get()
    {
        return var0 != -1 || var1 != -1;
    }
    return if var0 == -1 && var1 == -1 {
        false
    } else {
        var0 >= var2 && var0 <= var2 + var4 && var1 >= var3 && var1 <= var3 + var5
    };
}

pub fn um_a_206(ints: Arr<i32>) -> Arr<Arr<i32>> {
    let mut ints2: Arr<Arr<i32>> = Arr::<Arr<i32>>::NULL;
    let mut var2: i32 = 0;
    ints2 = Arr::fill(
        {
            var2 = ints.len();
            var2
        },
        || Arr::<i32>::new(4),
    );
    let ints3: Arr<i32> = Arr::<i32>::new(4);
    MENU_SPRITES.at(4).um_a_112(u_i_cy.get(), 0, ints3.clone(), 0);
    let var4: i32 = MENU_SPRITES.at(63).um_g_339(3);
    let var5: i32 = MENU_SPRITES.at(63).um_f_330(3);
    let var6: i32 = device_config::SCREEN_WIDTH.get() >> 1;
    let var7: i32 = (device_config::SCREEN_HEIGHT.get() >> 1) + ints3.at(1);
    for var8 in 0..var2 {
        ints2.at(var8).put(0, var6 - (var5 >> 1));
        ints2.at(var8).put(1, var7 + var8 * var4);
        ints2.at(var8).put(2, var5);
        ints2.at(var8).put(3, var4);
    }
    return ints2.clone();
}

pub fn um_a_83(var0: i32, var1: i32, mut var2: i32) -> Arr<Arr<i32>> {
    let mut ints: Arr<Arr<i32>> = Arr::<Arr<i32>>::NULL;
    ints = Arr::fill(var0, || Arr::<i32>::new(4));
    let var4: i32 = MENU_SPRITES.at(63).um_f_330(1);
    let var5: i32 = MENU_SPRITES.at(63).um_g_339(1);
    for var6 in 0..var0 {
        ints.at(var6).put(0, var1);
        ints.at(var6).put(1, var2 + -22);
        if GAME_STATE.get() == 6 && !in_game_promotion::um_a_64() && var6 == 1 {
            ints.at(var6).put(2, 0);
            ints.at(var6).put(3, 0);
        } else {
            ints.at(var6).put(2, var4);
            ints.at(var6).put(3, var5);
            var2 += var5;
        }
    }
    return ints.clone();
}

pub fn um_as_235() {
    if u_aai_l.get().is_null() {
        u_aai_l.set(um_a_206(u_ai_D.get()));
    }
    if !u_aai_l.get().is_null() {
        {
            let mut var0: i32 = 0;
            while var0 < u_ai_D.len() {
                if um_b_275(u_aai_l.at(var0)) {
                    if var0 == 0 {
                        u_z_y.set(false);
                    }
                    if var0 == 1 {
                        u_z_y.set(true);
                    }
                    u_z_z.set(true);
                    u_z_am.set(true);
                }
                if um_a_204(u_aai_l.at(var0)) {
                    u_z_z.set(true);
                    let var1: bool = u_z_y.get();
                    k_z_g.set(u_z_y.get());
                    um_a_78(4, 5);
                    um_g_340(4);
                }
                var0 += 1;
            }
        }
    }
}

pub fn km_C_10() -> bool {
    return um_a_86(0, 0, device_config::SCREEN_WIDTH.get(), device_config::SCREEN_HEIGHT.get());
}

pub fn um_at_236() {
    if !MENU_SPRITES.at(63).is_null() {
        if u_ai_aE.get().is_null() && u_ai_aE.get().is_null() {
            u_ai_aE.set(Arr::<i32>::new(4));
            let var0: i32 = MENU_SPRITES.at(63).um_f_330(8) << 1;
            let var1: i32 = device_config::SCREEN_WIDTH.get() - var0;
            u_ai_aE.put(0, var1);
            u_ai_aE.put(1, 0);
            u_ai_aE.put(2, var0);
            u_ai_aE.put(3, var0);
        }
        if um_b_275(u_ai_aE.get()) {
            u_i_eo.set(7);
        } else {
            u_i_eo.set(8);
        }
        if um_a_204(u_ai_aE.get()) {
            u_z_e.set(true);
            um_g_340(33);
        }
    }
}

pub fn um_a_64() -> bool {
    if !km_E_18() {
        return false;
    }
    let var0: i32 = MENU_SPRITES.at(64).um_g_339(4);
    let mut var1: i32 = device_config::SCREEN_HEIGHT.get() - var0 - 10;
    if SELECTED_EVENT_CATEGORY.get() == 6 {
        var1 = device_config::SCREEN_HEIGHT.get() - var0 - MENU_SPRITES.at(63).um_g_339(3);
    }
    return um_b_255(15, var1, var0, var0);
}

pub fn km_b_408() -> bool {
    if !km_E_18() {
        return false;
    } else {
        return if um_a_64() {
            false
        } else {
            um_b_255(
                0,
                hd::steer_y() - (MENU_SPRITES.at(64).um_g_339(0) >> 1),
                device_config::SCREEN_WIDTH.get() >> 1,
                MENU_SPRITES.at(64).um_g_339(0),
            ) && !um_c_278()
        };
    }
    unreachable!()
}

pub fn um_c_278() -> bool {
    if u_z_e.get() {
        return false;
    }
    if GAME_STATE.get() == 42 && SELECTED_EVENT_CATEGORY.get() == 6 && TUTORIAL_STEP.get() != 7 {
        return false;
    }
    let mut var0: i32 = 90;
    let var1: i32 = MENU_SPRITES.at(12).um_f_330(6);
    let var2: i32 = (MENU_SPRITES.at(12).um_g_339(6) << 1) + MENU_SPRITES.at(30).um_g_339(17);
    if SELECTED_EVENT_CATEGORY.get() == 6 {
        var0 = 130;
    }
    return um_b_255(0, var0, var1 << 1, var2);
}

pub fn um_d_299() -> bool {
    if !u_z_e.get() && (PLAYER_RACER.get().u_i_L.get() == 3 || SELECTED_EVENT_CATEGORY.get() == 6) {
        if u_ai_aF.get().is_null() {
            um_au_237();
        }
        if um_b_275(u_ai_aF.get()) && u_i_ep.pre_inc() > 15 {
            u_i_ep.set(0);
            PLAYER_RACER.get().u_i_L.set(-1);
            return true;
        } else {
            return false;
        }
    } else {
        return false;
    }
    unreachable!()
}

pub fn km_e_570() -> bool {
    if !km_E_18() {
        return false;
    } else {
        return if um_a_64() {
            false
        } else {
            um_b_255(
                device_config::SCREEN_WIDTH.get() >> 1,
                hd::steer_y() - (MENU_SPRITES.at(64).um_g_339(2) >> 1),
                device_config::SCREEN_WIDTH.get() >> 1,
                MENU_SPRITES.at(64).um_g_339(2),
            )
        };
    }
    unreachable!()
}

pub fn km_f_587() -> bool {
    if !km_E_18() {
        return false;
    }
    let var0: i32 = race_entity::k_ok_a.get().um_f_330(5);
    let var1: i32 = race_entity::k_ok_a.get().um_g_339(5);
    let var2: i32 = device_config::SCREEN_WIDTH.get() - var0 >> 1;
    let var3: i32 = device_config::SCREEN_HEIGHT.get() - var1;
    return um_b_255(var2, var3, var0, var1);
}

pub fn km_E_18() -> bool {
    let mut var0: bool = false;
    'case1_1: {
        'case1_0: {
            match GAME_STATE.get() {
                42 => break 'case1_0,
                _ => break 'case1_1,
            }
        }
        var0 = true;
    }
    return var0;
}

pub fn um_au_237() {
    if u_ai_aF.get().is_null() {
        u_ai_aF.assign(Arr::<i32>::new(4)).put(0, hd::right(683));
        u_ai_aF.get().put(1, hd::below(363));
        u_ai_aF.get().put(2, MENU_SPRITES.at(26).um_f_330(18));
        u_ai_aF.get().put(3, MENU_SPRITES.at(26).um_g_339(18));
    }
}

pub fn um_g_338() -> bool {
    if u_ai_aF.get().is_null() {
        um_au_237();
    }
    if um_b_275(u_ai_aF.get()) {
        u_z_ai.set(true);
    } else {
        u_z_ai.set(false);
    }
    if um_a_204(u_ai_aF.get()) {
        u_z_ai.set(false);
        return true;
    } else {
        return false;
    }
    unreachable!()
}

pub fn um_av_238() {
    if u_aai_n.get().is_null() && u_aai_n.get().is_null() {
        u_aai_n.set(Arr::fill(um_h_345(), || Arr::<i32>::new(4)));
        let var0: i32 = um_h_345();
        for var1 in 0..var0 {
            let var2: i32 = 45 + var1 % 3 * 131;
            let var3: i32 = kifc_m::u_i_g.get() + var1 / 3 * 108;
            u_aai_n.at(var1).put(0, var2);
            u_aai_n.at(var1).put(1, var3);
            u_aai_n.at(var1).put(2, 105);
            u_aai_n.at(var1).put(3, 105);
        }
    }
    let mut driver_portrait_sprite_id: i32 = get_driver_portrait_sprite_id(u_i_bO.get());
    let var5: i32 = MENU_SPRITES.at(driver_portrait_sprite_id).um_f_330(0);
    driver_portrait_sprite_id = MENU_SPRITES.at(driver_portrait_sprite_id).um_g_339(0);
    let var6: i32 = k_i_s.get();
    {
        let mut i: i32 = 0;
        while i < um_h_345() {
            if um_b_275(u_aai_n.at(i)) {
                k_i_s.set(i);
                u_i_bN.set(u_i_bO.get());
                u_i_bO.set(k_i_s.get());
                u_i_bP.set(k_as_a.at(k_i_s.get()) as i32);
                if var6 != k_i_s.get() {
                    u_i_bH.set(300);
                }
                u_i_bI.set(-1);
                u_z_am.set(true);
            }
            if (um_a_204(u_aai_n.at(i)) || um_a_86(500, 300 - driver_portrait_sprite_id, var5, driver_portrait_sprite_id))
                && u_i_bH.get() == 0
                && um_i_359(k_i_s.get())
            {
                u_i_bw.set(u_i_bO.get());
                u_z_aj.set(true);
            }
            i += 1;
        }
    }
}

pub fn um_m_389(mut var0: i32) -> bool {
    if GAME_STATE.get() == 31 {
        if u_aai_p.get().is_null() {
            u_aai_p.set(Arr::fill(2, || Arr::<i32>::new(4)));
            let var1: i32 = MENU_SPRITES.at(7).um_f_330(0);
            u_aai_p.at(0).put(0, var1 / 3 - (var1 >> 1));
            u_aai_p.at(0).put(1, (device_config::SCREEN_HEIGHT.get() >> 1) - var1 / 2);
            u_aai_p.at(0).put(2, var1 << 1);
            u_aai_p.at(0).put(3, var1);
            u_aai_p.at(1).put(0, device_config::SCREEN_WIDTH.get() - var1 / 3 - var1 - (var1 >> 1));
            u_aai_p.at(1).put(1, (device_config::SCREEN_HEIGHT.get() >> 1) - var1 / 2);
            u_aai_p.at(1).put(2, var1 << 1);
            u_aai_p.at(1).put(3, var1);
        }
        u_aai_o.set(u_aai_p.get());
    } else if GAME_STATE.get() != 18 && GAME_STATE.get() != 16 {
        if u_aai_q.get().is_null() {
            u_aai_q.set(Arr::fill(4, || Arr::<i32>::new(4)));
            let var2: i32 = MENU_SPRITES.at(7).um_f_330(0);
            u_aai_q.at(0).put(0, kifc_m::k_i_d.get() - var2);
            u_aai_q.at(0).put(1, kifc_m::k_i_f.get() - (var2 << 1));
            u_aai_q.at(0).put(2, var2 << 2);
            u_aai_q.at(0).put(3, var2 << 2);
            u_aai_q.at(2).put(0, kifc_m::k_i_d.get() - (var2 << 1));
            u_aai_q.at(2).put(1, kifc_m::k_i_f.get() + 245 - (var2 << 1));
            u_aai_q.at(2).put(2, var2 << 2);
            u_aai_q.at(2).put(3, var2 << 2);
            u_aai_q.at(1).put(0, kifc_m::k_i_e.get() - var2 * 3);
            u_aai_q.at(1).put(1, kifc_m::k_i_f.get() - (var2 << 1));
            u_aai_q.at(1).put(2, var2 << 2);
            u_aai_q.at(1).put(3, var2 << 2);
            u_aai_q.at(3).put(0, kifc_m::k_i_e.get() - var2 * 3);
            u_aai_q.at(3).put(1, kifc_m::k_i_f.get() + 245 - (var2 << 1));
            u_aai_q.at(3).put(2, var2 << 2);
            u_aai_q.at(3).put(3, var2 * 3);
        }
        u_aai_o.set(u_aai_q.get());
    } else {
        if u_aai_r.get().is_null() {
            u_aai_r.set(Arr::fill(2, || Arr::<i32>::new(4)));
            let var3: i32 = MENU_SPRITES.at(7).um_f_330(0);
            u_aai_r.at(0).put(0, kifc_m::k_i_d.get() - (var3 >> 1));
            u_aai_r.at(0).put(1, kifc_m::k_i_f.get() + 80 - (var3 << 1));
            u_aai_r.at(0).put(2, var3 << 1);
            u_aai_r.at(0).put(3, var3 << 2);
            u_aai_r.at(1).put(0, kifc_m::k_i_e.get() - var3 - (var3 >> 1));
            u_aai_r.at(1).put(1, kifc_m::k_i_f.get() + 80 - (var3 << 1));
            u_aai_r.at(1).put(2, var3 << 1);
            u_aai_r.at(1).put(3, var3 << 2);
        }
        u_aai_o.set(u_aai_r.get());
    }
    if u_ai_aG.get().is_null() && u_ai_aG.get().is_null() {
        u_ai_aG.assign(Arr::<i32>::new(4)).put(0, device_config::SCREEN_WIDTH.get() - 140 >> 1);
        u_ai_aG.put(1, 115);
        u_ai_aG.put(2, 140);
        u_ai_aG.put(3, 140);
    }
    {
        let mut var4: i32 = 0;
        while var4 < u_aai_o.len() {
            if um_b_275(u_aai_o.at(var4)) {
                let mut ints: Arr<i32> = Arr::<i32>::NULL;
                if ({
                    ints = u_aai_o.at(var4);
                    ints.clone()
                })
                .len()
                    >= 4
                {
                    for var6 in 0..4 {
                        u_ai_aD.put(var6, ints.at(var6));
                    }
                }
                if u_aai_o.len() == 4 {
                    u_i_eq.set(var4);
                    k_i_s.set(var4 >> 1);
                }
                if u_aai_o.len() == 2 {
                    u_i_eq.set(var4);
                }
            }
            if um_a_204(u_aai_o.at(var4)) && var0 > 1 {
                match var4 {
                    0 => {
                        if GAME_STATE.get() != 31 && GAME_STATE.get() != 18 {
                            k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 - 1 + var0) % var0) as i16);
                            u_i_bA.set(device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get());
                        } else {
                            u_z_ag.set(true);
                            k_i_s.set((k_i_s.get() - 1 + k_i_t.get()) % k_i_t.get());
                        }
                    }
                    1 => {
                        if GAME_STATE.get() != 31 && GAME_STATE.get() != 18 {
                            k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 + 1) % var0) as i16);
                            u_i_bA.set(device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get());
                        } else {
                            u_z_ag.set(true);
                            k_i_s.set((k_i_s.get() + 1) % k_i_t.get());
                        }
                    }
                    2 => {
                        k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 - 1 + var0) % var0) as i16);
                    }
                    3 => {
                        k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 + 1) % var0) as i16);
                    }
                    4 => {
                        k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 - 1 + var0) % var0) as i16);
                    }
                    5 => {
                        k_as_a.put(k_i_s.get(), ((k_as_a.at(k_i_s.get()) as i32 + 1) % var0) as i16);
                    }
                    _ => {}
                }
            }
            var4 += 1;
        }
    }
    if GAME_STATE.get() == 31 {
        return false;
    }
    if um_n_392() {
        return true;
    }
    let mut var7: i32 = 0;
    'case5_1: {
        'case5_0: {
            match GAME_STATE.get() {
                12 | 16 => break 'case5_0,
                _ => break 'case5_1,
            }
        }
        var7 = 1;
    }
    if var7 != 0 {
        let var8: i32 = u_aai_o.at(0).at(0) + u_aai_o.at(0).at(2);
        let var9: i32 = u_aai_o.at(1).at(0);
        let screen_height2: i32 = device_config::SCREEN_HEIGHT.get();
        var0 = var9;
        let var11: bool = false;
        var7 = var8;
        if um_a_86(var8, 0, var0 - var7, screen_height2) {
            if !um_q_406() {
                return true;
            }
            return false;
        }
    }
    return false;
}

pub fn km_bW_484() {
    u_aai_s.set(Arr::fill(2, || Arr::<i32>::new(4)));
    let var0: i32 = MENU_SPRITES.at(63).um_f_330(4);
    let var1: i32 = MENU_SPRITES.at(63).um_g_339(4) - 4;
    if k_i_r.get() >= 0 && !get_soft_key_label(k_i_r.get()).is_null() {
        u_aai_s.at(0).put(0, -8 - hd::MARGIN_X.get());
        u_aai_s.at(0).put(1, device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - var1);
        u_aai_s.at(0).put(2, var0);
        u_aai_s.at(0).put(3, var1);
    }
    if km_j_635() && !get_soft_key_label(3).is_null() {
        u_aai_s.at(0).put(0, -8 - hd::MARGIN_X.get());
        u_aai_s.at(0).put(1, device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - var1);
        u_aai_s.at(0).put(2, var0);
        u_aai_s.at(0).put(3, var1);
    }
    if k_i_q.get() >= 0 && !get_soft_key_label(k_i_q.get()).is_null() {
        u_aai_s.at(1).put(0, device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get() - var0 + 4);
        u_aai_s.at(1).put(1, device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - var1);
        u_aai_s.at(1).put(2, var0);
        u_aai_s.at(1).put(3, var1);
    }
}

pub fn um_n_392() -> bool {
    if !km_I_34() {
        return false;
    }
    km_bW_484();
    if um_b_275(u_aai_s.at(0)) {
        u_i_er.set(4);
    } else {
        u_i_er.set(5);
    }
    return um_a_204(u_aai_s.at(0));
}

pub fn km_G_26() -> bool {
    let mut var0: bool = false;
    'case1_1: {
        'case1_0: {
            match GAME_STATE.get() {
                12 | 14 | 15 | 16 | 17 | 18 | 30 | 31 | 32 | 34 | 35 => break 'case1_0,
                _ => break 'case1_1,
            }
        }
        var0 = true;
    }
    return var0;
}

pub fn km_I_34() -> bool {
    let mut var0: bool = false;
    if km_j_635() {
        var0 = true;
    }
    return var0;
}

pub fn um_q_406() -> bool {
    if !km_G_26() {
        return false;
    }
    km_bW_484();
    if um_b_275(u_aai_s.at(1)) {
        u_i_es.set(4);
    } else {
        u_i_es.set(5);
    }
    return um_a_204(u_aai_s.at(1));
}

pub fn is_ground_hill_falling(var0: i32) -> bool {
    return var0 & 128 != 0;
}

impl Ref<RacingGame> {
    pub fn um_a_63(&self) {
        if !u_z_p.get() {
            u_z_p.set(true);
            if attempt(|| {
                if is_sound_playing(0) {
                    u_i_bd.set(um_a_62());
                } else {
                    u_i_bd.set(-1);
                }
                um_f_331(5);
                show_on_display_0();
                sound_manager::post_release(0);
            })
            .is_err()
            {}
            self.super_um_a_63();
        }
    }

    pub fn um_b_241(&self) {
        if u_z_p.get() {
            if attempt(|| {
                if GAME_STATE.get() != 42 && km_g_603(u_i_bd.get()) {
                    let var0: bool = false;
                    let var1: i32 = u_i_bd.get();
                    let var2: bool = false;
                    um_a_109(0, var1, var0, 0);
                }
                um_f_331(4);
            })
            .is_err()
            {}
            u_z_p.set(false);
            self.super_um_b_241();
        }
    }

    pub fn pointer_pressed(&self, var0: i32, var1: i32) {
        u_i_em.set(var0);
        u_i_en.set(var1);
        in_game_promotion::km_b_419(u_i_em.get(), u_i_en.get());
    }

    pub fn pointer_released(&self, var0: i32, var1: i32) {
        u_i_em.set(var0);
        u_i_en.set(var1);
        u_i_ei.set(var0);
        u_i_ej.set(var1);
        u_z_ad.set(true);
        in_game_promotion::km_a_105(u_i_ei.get(), u_i_ej.get());
    }

    pub fn pointer_dragged(&self, var0: i32, var1: i32) {
        u_i_em.set(var0);
        u_i_en.set(var1);
        in_game_promotion::km_c_522(u_i_em.get(), u_i_en.get());
    }

    pub fn init(&self, obj: Object, obj2: Object) {
        self.super_init(obj.clone(), obj2.clone());
        GAME_STATE.set(1);
        PREVIOUS_GAME_STATE.set(-1);
        u_i_ba.set(-1);
        u_z_m.set(false);
        u_z_n.set(true);
        u_i_bb.set(0);
        u_i_bc.set(0);
        u_ai_t.set(Arr::<i32>::new(32));
        STATE_STACK_DEPTH.set(0);
        um_g_340(1);
    }

    pub fn um_f_328(&self) {
        if attempt(|| {
            u_graphics_c.set(game_engine::GRAPHICS.get());
            game_engine::GRAPHICS.set(u_graphics_b.get());
            if u_z_n.get() {
                if GAME_STATE.get() != 42 {
                    game_engine::um_h_346();
                }
                u_z_n.set(false);
                u_i_bb.set(0);
                u_i_bc.set(0);
                hd::enter(GAME_STATE.get());
                um_f_331(0);
            }
            um_f_331(1);
            let screen_height2: i32 = device_config::SCREEN_HEIGHT.get();
            let screen_width2: i32 = device_config::SCREEN_WIDTH.get();
            game_engine::um_b_271(game_engine::GRAPHICS.get(), 0, 0, screen_width2, screen_height2);
            um_f_331(2);
            if u_z_m.get() {
                um_f_331(3);
                u_z_m.set(false);
                u_z_n.set(true);
                PREVIOUS_GAME_STATE.set(GAME_STATE.get());
                GAME_STATE.set(u_i_ba.get());
                u_i_ba.set(-1);
            }
            let graphics: Graphics = game_engine::GRAPHICS.get();
            if k_i_r.get() >= 0 {
                let mut text: JStr = JStr::NULL;
                if km_I_34()
                    && !({
                        text = get_soft_key_label(k_i_r.get());
                        text.clone()
                    })
                    .is_null()
                {
                    um_n_392();
                    let mut sprite: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(63);
                    let mut var5: i32 = u_aai_s.at(0).at(0);
                    let var6: i32 = u_aai_s.at(0).at(1);
                    let mut var7: i32 = var5;
                    let mut var8: i32 = u_i_er.get();
                    let g: Graphics = graphics.clone();
                    sprite.um_a_163(g.clone(), var8, var7, var6, 0, 0, 0);
                    u_aol_c.at(2).um_a_72(1);
                    sprite = u_aol_c.at(2);
                    var5 = u_aai_s.at(0).at(0) - hd::MARGIN_X.get() + u_aai_s.at(0).at(2) >> 1;
                    var7 = device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - u_aai_s.at(0).at(3) / 2;
                    var8 = var5;
                    let text2: JStr = text.clone();
                    let g2: Graphics = graphics.clone();
                    sprite.um_a_166(g2.clone(), text2.clone(), var8, var7, 3, true);
                }
                if k_i_r.get() == 4 && !IS_RACE_FINISHED.get() {
                    let sprite2: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(63);
                    let var13: i32 = u_i_eo.get();
                    let var14: i32 = u_ai_aE.at(0) + MENU_SPRITES.at(63).um_f_330(8);
                    let var15: i32 = u_ai_aE.at(1);
                    let var16: i32 = var14;
                    let var17: i32 = var13;
                    let g3: Graphics = graphics.clone();
                    sprite2.um_a_163(g3.clone(), var17, var16, var15, 0, 0, 0);
                }
            }
            let mut text3: JStr = JStr::NULL;
            if k_i_q.get() >= 0
                && km_G_26()
                && !({
                    text3 = get_soft_key_label(k_i_q.get());
                    text3.clone()
                })
                .is_null()
            {
                um_q_406();
                let mut sprite3: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(63);
                let mut var21: i32 = u_aai_s.at(1).at(0);
                let var22: i32 = u_aai_s.at(1).at(1);
                let mut var23: i32 = var21;
                let mut var24: i32 = u_i_es.get();
                let g4: Graphics = graphics.clone();
                sprite3.um_a_163(g4.clone(), var24, var23, var22, 0, 0, 0);
                u_aol_c.at(2).um_a_72(1);
                sprite3 = u_aol_c.at(2);
                var21 = device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get()
                    - (device_config::SCREEN_WIDTH.get() + hd::MARGIN_X.get() - u_aai_s.at(1).at(0) >> 1);
                var23 = device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - u_aai_s.at(1).at(3) / 2;
                var24 = var21;
                let text4: JStr = text3.clone();
                let g5: Graphics = graphics.clone();
                sprite3.um_a_166(g5.clone(), text4.clone(), var24, var23, 3, true);
            }
            if km_j_635() {
                let g6: Graphics = graphics.clone();
                let mut text5: JStr = JStr::NULL;
                if !({
                    text5 = get_soft_key_label(3);
                    text5.clone()
                })
                .is_null()
                {
                    um_n_392();
                    let mut sprite4: Ref<animated_sprite::AnimatedSprite> = MENU_SPRITES.at(63);
                    let mut var31: i32 = u_aai_s.at(0).at(0);
                    let var32: i32 = u_aai_s.at(0).at(1);
                    let var33: i32 = var31;
                    let mut var34: i32 = u_i_er.get();
                    let g7: Graphics = g6.clone();
                    sprite4.um_a_163(g7.clone(), var34, var33, var32, 0, 0, 0);
                    u_aol_c.at(2).um_a_72(1);
                    sprite4 = u_aol_c.at(2);
                    var31 = u_aai_s.at(0).at(0) - hd::MARGIN_X.get() + u_aai_s.at(0).at(2) >> 1;
                    var34 = device_config::SCREEN_HEIGHT.get() + hd::MARGIN_Y.get() - u_aai_s.at(0).at(3) / 2;
                    let var36: i32 = var31;
                    let text6: JStr = text5.clone();
                    let g8: Graphics = g6.clone();
                    sprite4.um_a_166(g8.clone(), text6.clone(), var36, var34, 3, true);
                }
            }
            u_i_bb.inc();
            u_i_bc.set(u_i_bc.get() + game_engine::k_i_fe.get());
            sound_manager::um_b_241();
            u_i_ek.set(u_i_em.get());
            u_i_el.set(u_i_en.get());
            if u_z_ad.get() {
                u_i_em.set(-1);
                u_i_en.set(-1);
                u_z_ad.set(false);
            }
            u_i_eg.set(u_i_ei.get());
            u_i_eh.set(u_i_ej.get());
            u_i_ei.set(-1);
            u_i_ej.set(-1);
            if !hd::EXTRAS.get() {
                ucls_t::um_a_168(u_graphics_c.get(), ucls_t::u_image_a.get());
            }
        })
        .is_err()
        {}
    }
}
