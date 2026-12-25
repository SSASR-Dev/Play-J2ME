//! Controllers.
use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Replay, Ticks};
use gilrs::{Axis, Button, EventType, Gilrs};
use ssasr_j2me::front::Front;

/// The order of the web's standard gamepad, which src/input.rs uses.
const BUTTONS: [Button; 16] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::LeftTrigger,
    Button::RightTrigger,
    Button::LeftTrigger2,
    Button::RightTrigger2,
    Button::Select,
    Button::Start,
    Button::LeftThumb,
    Button::RightThumb,
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
];

pub struct Pads {
    gilrs: Option<Gilrs>,
    rumble: Option<Effect>,
}

impl Pads {
    pub fn new() -> Pads {
        Pads { gilrs: Gilrs::new().ok(), rumble: None }
    }

    pub fn read(&mut self, front: &mut Front) {
        let Some(g) = &mut self.gilrs else { return };
        while let Some(e) = g.next_event() {
            if e.event == EventType::Disconnected {
                front.pad(usize::from(e.id) as i32, 0, 0.0, 0.0);
            }
        }
        for (id, pad) in g.gamepads() {
            let bits = BUTTONS.iter().enumerate().fold(0, |bits, (i, &b)| bits | (pad.is_pressed(b) as u32) << i);
            // The web counts down as positive.
            front.pad(usize::from(id) as i32, bits, pad.value(Axis::LeftStickX), -pad.value(Axis::LeftStickY));
        }
    }

    pub fn vibrate(&mut self, ms: u32) {
        let Some(g) = &mut self.gilrs else { return };
        let pads: Vec<_> = g.gamepads().filter(|(_, p)| p.is_ff_supported()).map(|(id, _)| id).collect();
        if pads.is_empty() {
            return;
        }
        let play_for = Ticks::from_ms(ms);
        let effect = EffectBuilder::new()
            .add_effect(BaseEffect {
                kind: BaseEffectType::Strong { magnitude: 40_000 },
                scheduling: Replay { play_for, ..Default::default() },
                envelope: Default::default(),
            })
            .repeat(gilrs::ff::Repeat::For(play_for))
            .gamepads(&pads)
            .finish(g);
        if let Ok(e) = effect {
            let _ = e.play();
            self.rumble = Some(e); // it stops when it is dropped
        }
    }
}
