//! What the port adds to the original game. All of it is off without `EXTRAS`.
use super::*;
use crate::rt::{self, *};

pub const MENU_WIDTH: i32 = 800;
pub const MENU_HEIGHT: i32 = 480;
pub const RACE_MAX_HEIGHT: i32 = 1040;
pub const RACE_MIN_WIDTH: i32 = 520;
pub static EXTRAS: J<bool> = J::new(false);
pub static WIDTH: J<i32> = J::new(0);
pub static HEIGHT: J<i32> = J::new(0);
pub static FULL_WIDTH: J<i32> = J::new(0);
pub static FULL_HEIGHT: J<i32> = J::new(0);
pub static MENU: J<bool> = J::new(false);
pub static MARGIN_X: J<i32> = J::new(0);
pub static MARGIN_Y: J<i32> = J::new(0);
pub const CHECKS: i32 = 72;
pub const TOKYO: i32 = 4;
pub const CARNIVAL: i32 = 7;
pub const SUN: i32 = 67;
pub const VOLUME: i32 = 0;
pub const SPEED: i32 = 1;
pub const PICTURE: i32 = 2;
pub const FULL_SCREEN: i32 = 3;

pub fn init_statics() {}

/// Called before the game starts.
pub fn start(new_width: i32, new_height: i32, on: bool) {
    EXTRAS.set(on);
    WIDTH.set(FULL_WIDTH.assign(device_config::SCREEN_WIDTH.assign(new_width)));
    HEIGHT.set(FULL_HEIGHT.assign(device_config::SCREEN_HEIGHT.assign(new_height)));
    if on {
        device_config::SPRITE_SCRATCH_BUFFER_SIZE.set(0xdbba0);
    }
}

/// Changes the size of the picture between two frames. It must have room for 800x480 pixels.
pub fn resize(new_width: i32, new_height: i32) {
    FULL_WIDTH.set(new_width);
    FULL_HEIGHT.set(new_height);
    show(MENU.get());
    game_engine::HAS_JUST_RESUMED.set(true);
}

/// Switches between menus and races.
pub fn show(new_menu: bool) {
    let old_width: i32 = WIDTH.get();
    let old_height: i32 = HEIGHT.get();
    WIDTH.set(if new_menu { FULL_WIDTH.get() } else { race_width() });
    HEIGHT.set(if new_menu { FULL_HEIGHT.get() } else { race_height() });
    if WIDTH.get() != old_width || HEIGHT.get() != old_height {
        ucls_t::resize();
        racing_game::u_graphics_b.set(ucls_t::u_graphics_a.get());
    }
    layout(new_menu, WIDTH.get(), HEIGHT.get());
}

pub fn race_width() -> i32 {
    return if FULL_HEIGHT.get() > RACE_MAX_HEIGHT {
        i32::max(RACE_MIN_WIDTH, FULL_WIDTH.get() * RACE_MAX_HEIGHT / FULL_HEIGHT.get())
    } else {
        FULL_WIDTH.get()
    };
}

pub fn race_height() -> i32 {
    return if FULL_HEIGHT.get() > RACE_MAX_HEIGHT {
        FULL_HEIGHT.get() * race_width() / FULL_WIDTH.get()
    } else {
        FULL_HEIGHT.get()
    };
}

pub fn layout(new_menu: bool, picture_width: i32, picture_height: i32) {
    MENU.set(new_menu);
    device_config::SCREEN_WIDTH.set(if MENU.get() { MENU_WIDTH } else { picture_width });
    device_config::SCREEN_HEIGHT.set(if MENU.get() { MENU_HEIGHT } else { picture_height });
    MARGIN_X.set(picture_width - device_config::SCREEN_WIDTH.get() >> 1);
    MARGIN_Y.set(picture_height - device_config::SCREEN_HEIGHT.get() >> 1);
    rt::host_set_stage_5(
        ucls_t::u_graphics_a.get(),
        MARGIN_X.get(),
        MARGIN_Y.get(),
        if MENU.get() { MENU_WIDTH } else { 0 },
        device_config::SCREEN_HEIGHT.get(),
    );
    if !MENU.get() {
        racing_game::fit();
    }
}

/// Called when a state is entered. Races, and what opens over them, use the whole picture.
pub fn enter(state: i32) {
    if !EXTRAS.get() || state == 7 || state == 8 || state == 9 {
        return;
    }
    let race: bool = state >= 33 && state <= 36 || state >= 39 && state <= 43;
    if MENU.get() == race {
        show(!race);
        game_engine::GRAPHICS.set(racing_game::u_graphics_b.get());
    }
}

/// The loading screen is a menu, but what it loads for the race needs the size of that picture.
pub fn loading(step: bool) {
    if EXTRAS.get() {
        layout(!step, if step { race_width() } else { WIDTH.get() }, if step { race_height() } else { HEIGHT.get() });
    }
}

/// How much higher the horizon lies in a race when the picture is taller than the original.
pub fn lift() -> i32 {
    return if EXTRAS.get() { i32::max(0, i32::min(115, (device_config::SCREEN_HEIGHT.get() - MENU_HEIGHT) * 2 / 5)) } else { 0 };
}

/// Screen height for things that keep their distance from the top.
pub fn hud_height() -> i32 {
    return if EXTRAS.get() { MENU_HEIGHT } else { device_config::SCREEN_HEIGHT.get() };
}

pub fn hud_width() -> i32 {
    return if EXTRAS.get() { MENU_WIDTH } else { device_config::SCREEN_WIDTH.get() };
}

/// Positions of the original for things that keep their distance from the middle, the right edge or the bottom.
pub fn middle(x: i32) -> i32 {
    return x + (device_config::SCREEN_WIDTH.get() - MENU_WIDTH) / 2;
}

pub fn centre(y: i32) -> i32 {
    return y + (device_config::SCREEN_HEIGHT.get() - MENU_HEIGHT) / 2;
}

pub fn right(x: i32) -> i32 {
    return x + device_config::SCREEN_WIDTH.get() - MENU_WIDTH;
}

pub fn below(y: i32) -> i32 {
    return y + device_config::SCREEN_HEIGHT.get() - MENU_HEIGHT;
}

pub fn fit_text(text_width: i32, margin: i32) -> i32 {
    return i32::min(text_width, device_config::SCREEN_WIDTH.get() - margin * 2);
}

/// Height of the steering arrows: half way down, but within reach of the thumbs on upright screens.
pub fn steer_y() -> i32 {
    return if EXTRAS.get() {
        i32::max(device_config::SCREEN_HEIGHT.get() >> 1, device_config::SCREEN_HEIGHT.get() - 380)
    } else {
        device_config::SCREEN_HEIGHT.get() >> 1
    };
}

/// The row of portraits leaves room for the pause button.
pub fn portrait_step() -> i32 {
    return i32::min(80, (device_config::SCREEN_WIDTH.get() - 145) / 5);
}

/// Draws the menu background and the red bars so that they fill the picture. Returns false for everything else, and when sprites are only measured (g is null then).
pub fn draw_wide(sprite: Ref<animated_sprite::AnimatedSprite>, g: Graphics, frame: i32, x: i32, mut y: i32) -> bool {
    if !MENU.get() || g.is_null() {
        return false;
    }
    if sprite.same(&racing_game::MENU_SPRITES.at(5)) {
        sprite.draw(g.clone(), frame, x + WIDTH.get() - MENU_WIDTH - MARGIN_X.get(), y - MARGIN_Y.get(), 0, 0, 0);
        rt::host_extend_8(
            g.clone(),
            WIDTH.get() - MENU_WIDTH - MARGIN_X.get(),
            -MARGIN_Y.get(),
            MENU_WIDTH,
            MENU_HEIGHT,
            CHECKS,
            0,
            CHECKS,
        );
        return true;
    }
    if sprite.same(&racing_game::MENU_SPRITES.at(8)) {
        if frame == 0 {
            y += if y == 0 { -MARGIN_Y.get() } else { MARGIN_Y.get() };
            sprite.draw(g.clone(), 0, x, y, 0, 0, 0);
            rt::host_extend_8(g.clone(), 0, y, MENU_WIDTH, sprite.um_g_339(0), 1, 1, 0);
            return true;
        }
        if frame == 1 && x == MENU_WIDTH {
            sprite.draw(g.clone(), 1, x, y, 1, 0, 0);
            rt::host_extend_8(g.clone(), 0, y, MENU_WIDTH, sprite.um_g_339(1), 0, 1, 0);
            return true;
        }
    }
    return false;
}

pub fn track_count() -> i32 {
    return if EXTRAS.get() { 8 } else { 6 };
}

pub fn menu_sprite_count() -> i32 {
    return if EXTRAS.get() { 69 } else { 65 };
}

pub fn race_sprite_count() -> i32 {
    return if EXTRAS.get() { 106 } else { 92 };
}

pub fn sound_count() -> i32 {
    return if EXTRAS.get() { 26 } else { 24 };
}

/// The number that a track has in the code of the original; 6 and 7 are the new ones.
pub fn original(track: i32) -> i32 {
    return if !EXTRAS.get() || track < 4 || track == CARNIVAL {
        track
    } else {
        if track == TOKYO {
            6
        } else {
            track - 1
        }
    };
}

pub fn is_music(sound: i32) -> bool {
    return sound >= 24;
}

/// The cups are those of the smaller phones.
pub fn add_tracks() {
    if !EXTRAS.get() {
        return;
    }
    racing_game::u_aai_g.set(Arr::of(vec![
        Arr::of(vec![0, 1, 2]),
        Arr::of(vec![3, 4, 5]),
        Arr::of(vec![1, 4, 6]),
        Arr::of(vec![2, 5, 7]),
    ]));
    racing_game::u_aai_e.set(Arr::of(vec![Arr::of(vec![60, 61, 62, 63, 64, 65, 66, 67])]));
    for cup in 0..3 {
        if racing_game::UNLOCKED_CUP_FLAGS.get() & 2 << cup != 0 {
            unlock(Arr::<i32>::NULL, cup);
        }
    }
}

/// The tracks that winning a cup unlocks.
pub fn unlock(mut tracks: Arr<i32>, cup: i32) -> Arr<i32> {
    if EXTRAS.get() {
        tracks = if cup == 0 { Arr::of(vec![3, 4, 5]) } else { Arr::of(vec![cup + 5]) };
        for i in 0..tracks.len() {
            racing_game::UNLOCKED_TRACK_FLAGS.set(racing_game::UNLOCKED_TRACK_FLAGS.get() | 1 << tracks.at(i));
        }
    }
    return tracks.clone();
}

/// The night over Tokyo-to goes up higher than its picture.
pub fn sky_color(color: i32) -> i32 {
    return if EXTRAS.get() && racing_game::RACE_TRACK_INDEX.at(0) as i32 == TOKYO { 0 } else { color };
}

/// Parts of Tokyo-to have a drivable strip beside the road.
pub fn verge(segment: i32) -> i32 {
    return if EXTRAS.get()
        && racing_game::RACE_TRACK_INDEX.at(0) as i32 == TOKYO
        && racing_game::k_ab_o.at(segment) as i32 & 192 == 64
    {
        512
    } else {
        0
    };
}

pub fn draw_sun(track: i32, frame: i32) {
    if EXTRAS.get() && track == CARNIVAL {
        let rays: Ref<animated_sprite::AnimatedSprite> = racing_game::MENU_SPRITES.at(68);
        rays.um_a_72((frame >> 1) % rays.palette_count.get());
        rays.draw(
            game_engine::GRAPHICS.get(),
            0,
            racing_game::SCREEN_CENTER_X.get(),
            device_config::SCREEN_HEIGHT.get() >> 2,
            0,
            0,
            0,
        );
        racing_game::MENU_SPRITES.at(SUN).draw(
            game_engine::GRAPHICS.get(),
            0,
            racing_game::SCREEN_CENTER_X.get(),
            device_config::SCREEN_HEIGHT.get() >> 2,
            0,
            0,
            0,
        );
    }
}

/// Number of options; the last one of the main menu may be the original "reset".
pub fn option_count(reset: bool) -> i32 {
    return (if rt::host_setting_1(FULL_SCREEN) < 0 { 4 } else { 5 }) + (if reset { 1 } else { 0 });
}

pub fn is_reset(row: i32) -> bool {
    return row >= option_count(false);
}

pub fn option_name(row: i32) -> JStr {
    match row {
        0 => {
            return game_engine::um_b_244(if racing_game::GAME_STATE.get() == 30 { 12 } else { 59 });
        }
        1 => {
            return game_engine::um_b_244(if racing_game::GAME_STATE.get() == 30 { 148 } else { 60 });
        }
        2 => {
            return jstr("SPEED:");
        }
        3 => {
            return jstr("PIXELS:");
        }
        _ => {
            return jstr("FULL SCREEN:");
        }
    }
    unreachable!()
}

pub fn option_value(row: i32) -> JStr {
    match row {
        0 => {
            return if racing_game::k_z_g.get() {
                JStr::concat(&[&((rt::host_setting_1(VOLUME) + 1) * 25), &jstr("%")])
            } else {
                jstr("OFF")
            };
        }
        1 => {
            return if racing_game::IS_VIBRATION_ENABLED.get() { jstr("ON") } else { jstr("OFF") };
        }
        2 => {
            return if rt::host_setting_1(SPEED) == 0 { jstr("FAST") } else { jstr("PHONE") };
        }
        3 => {
            return if rt::host_setting_1(PICTURE) == 0 { jstr("SHARP") } else { jstr("SMOOTH") };
        }
        _ => {
            return if rt::host_setting_1(FULL_SCREEN) == 0 { jstr("OFF") } else { jstr("ON") };
        }
    }
    unreachable!()
}

/// Selecting an option changes it to its next value. Returns true if the original has to switch the sound on or off.
pub fn change_option(row: i32) -> bool {
    if row == 0 {
        let volume: i32 = rt::host_setting_1(VOLUME);
        if racing_game::k_z_g.get() && volume < 3 {
            rt::host_set_2(VOLUME, volume + 1);
            racing_game::um_a_109(0, 21, false, 0);
            return false;
        }
        if !racing_game::k_z_g.get() {
            rt::host_set_2(VOLUME, 0);
        }
        return true;
    }
    if row > 1 && !is_reset(row) {
        rt::host_set_2(row - 1, 1 - rt::host_setting_1(row - 1));
        racing_game::um_a_109(0, 21, false, 0);
        return false;
    }
    return true;
}

pub fn option_top(count: i32) -> i32 {
    return MENU_HEIGHT - racing_game::MENU_SPRITES.at(63).um_g_339(3) * count >> 1;
}

pub fn option_rects(count: i32) -> Arr<Arr<i32>> {
    let row_width: i32 = racing_game::MENU_SPRITES.at(63).um_f_330(3);
    let row_height: i32 = racing_game::MENU_SPRITES.at(63).um_g_339(3);
    let rects: Arr<Arr<i32>> = Arr::<Arr<i32>>::new(count);
    for i in 0..count {
        rects.put(i, Arr::of(vec![MENU_WIDTH - row_width >> 1, option_top(count) + i * row_height, row_width, row_height]));
    }
    return rects.clone();
}

pub fn draw_options(count: i32, selected: i32, top: i32) {
    let buttons: Ref<animated_sprite::AnimatedSprite> = racing_game::MENU_SPRITES.at(63);
    let font: Ref<animated_sprite::AnimatedSprite> = racing_game::u_aol_c.at(1);
    let middle: i32 = device_config::SCREEN_WIDTH.get() >> 1;
    let row_height: i32 = buttons.um_g_339(3);
    for i in 0..count {
        let mut y: i32 = top + i * row_height;
        buttons.um_a_163(
            game_engine::GRAPHICS.get(),
            if i == selected { 2 } else { 3 },
            middle - (racing_game::MENU_SPRITES.at(63).um_f_330(3) >> 1),
            y,
            0,
            0,
            0,
        );
        font.um_a_72(if i == selected { 2 } else { 1 });
        y += row_height >> 1;
        if is_reset(i) {
            font.um_a_166(game_engine::GRAPHICS.get(), game_engine::um_b_244(16), middle, y, 3, true);
        } else {
            font.um_a_166(
                game_engine::GRAPHICS.get(),
                option_name(i),
                middle - (racing_game::MENU_SPRITES.at(63).um_f_330(3) >> 1) + 20,
                y,
                6,
                true,
            );
            font.um_a_166(
                game_engine::GRAPHICS.get(),
                option_value(i),
                middle + (racing_game::MENU_SPRITES.at(63).um_f_330(3) >> 1) - 20,
                y,
                10,
                true,
            );
        }
    }
}
