//! Controllers on Windows and Linux, through gilrs.

use ::gilrs::{Axis, Button, EventType, GamepadId, Gilrs, GilrsBuilder};

use super::*;

pub(super) struct Source {
    gilrs: Option<Gilrs>,
    /// The controller last used, when several are connected.
    active: Option<GamepadId>,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            // Unfiltered: the dead zones in `gamepad` are the only ones.
            gilrs: GilrsBuilder::new()
                .with_default_filters(false)
                .build()
                .map_err(|error| eprintln!("Controllers are unavailable: {error}"))
                .ok(),
            active: None,
        }
    }
}

impl Source {
    /// Reads the controller last used into `state`; true when it went away.
    pub fn poll(&mut self, state: &mut State) -> bool {
        let Some(gilrs) = &mut self.gilrs else {
            return false;
        };
        let mut gone = false;
        while let Some(event) = gilrs.next_event() {
            let pressed =
                matches!(event.event, EventType::ButtonChanged(_, v, _) if v > TRIGGER_THRESHOLD);
            if self.active != Some(event.id) {
                // Another controller takes over with a button, not with a drifting stick.
                let first =
                    self.active.is_none() && matches!(event.event, EventType::AxisChanged(..));
                if !pressed && !first {
                    continue;
                }
                self.active = Some(event.id);
                *state = State::default();
            }
            match event.event {
                EventType::ButtonChanged(button, ..) => state.set(button_bit(button), pressed),
                EventType::AxisChanged(axis, value, _) => match axis {
                    Axis::LeftStickX => state.left[0] = value,
                    Axis::LeftStickY => state.left[1] = value,
                    Axis::RightStickX => state.right[0] = value,
                    Axis::RightStickY => state.right[1] = value,
                    // Many controllers report the d-pad as two axes.
                    Axis::DPadX => {
                        state.set(LEFT, value < -0.5);
                        state.set(RIGHT, value > 0.5);
                    }
                    Axis::DPadY => {
                        state.set(DOWN, value < -0.5);
                        state.set(UP, value > 0.5);
                    }
                    _ => {}
                },
                EventType::Disconnected => {
                    self.active = None;
                    gone = true;
                }
                _ => {}
            }
        }
        gone
    }
}

fn button_bit(button: Button) -> u32 {
    match button {
        Button::South => A,
        Button::East => B,
        Button::West => X,
        Button::North => Y,
        Button::LeftTrigger => LB,
        Button::RightTrigger => RB,
        Button::LeftTrigger2 => LT,
        Button::RightTrigger2 => RT,
        Button::Select => BACK,
        Button::Start => START,
        Button::LeftThumb => LEFT_STICK,
        Button::RightThumb => RIGHT_STICK,
        Button::DPadUp => UP,
        Button::DPadDown => DOWN,
        Button::DPadLeft => LEFT,
        Button::DPadRight => RIGHT,
        _ => 0,
    }
}
