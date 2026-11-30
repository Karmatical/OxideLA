//! Controllers on macOS, through Apple's GameController. Its Xbox driver publishes a USB pad
//! with no HID elements, so gilrs sees one there with no buttons or sticks.

use objc2_game_controller::{GCController, GCControllerButtonInput, GCControllerDirectionPad};

use super::*;

#[derive(Default)]
pub(super) struct Source {
    connected: bool,
}

impl Source {
    /// Reads the controller last used into `state`; true when it went away.
    pub fn poll(&mut self, state: &mut State) -> bool {
        // SAFETY: plain property reads, on the main thread, where winit's event loop runs and
        // GameController updates its values.
        let pad = unsafe {
            GCController::current()
                .or_else(|| GCController::controllers().firstObject())
                .and_then(|controller| controller.extendedGamepad())
        };
        let Some(pad) = pad else {
            return std::mem::take(&mut self.connected);
        };
        self.connected = true;
        // SAFETY: as above.
        unsafe {
            state.left = stick(&pad.leftThumbstick());
            state.right = stick(&pad.rightThumbstick());
            let dpad = pad.dpad();
            let buttons = [
                (A, Some(pad.buttonA())),
                (B, Some(pad.buttonB())),
                (X, Some(pad.buttonX())),
                (Y, Some(pad.buttonY())),
                (LB, Some(pad.leftShoulder())),
                (RB, Some(pad.rightShoulder())),
                (LT, Some(pad.leftTrigger())),
                (RT, Some(pad.rightTrigger())),
                (START, Some(pad.buttonMenu())),
                (BACK, pad.buttonOptions()),
                (LEFT_STICK, pad.leftThumbstickButton()),
                (RIGHT_STICK, pad.rightThumbstickButton()),
                (UP, Some(dpad.up())),
                (DOWN, Some(dpad.down())),
                (LEFT, Some(dpad.left())),
                (RIGHT, Some(dpad.right())),
            ];
            for (bit, button) in buttons {
                state.set(bit, button.is_some_and(|b| pressed(&b)));
            }
        }
        false
    }
}

unsafe fn stick(pad: &GCControllerDirectionPad) -> [f32; 2] {
    // SAFETY: the caller is on the main thread.
    unsafe { [pad.xAxis().value(), pad.yAxis().value()] }
}

unsafe fn pressed(button: &GCControllerButtonInput) -> bool {
    // SAFETY: the caller is on the main thread.
    unsafe { button.value() > TRIGGER_THRESHOLD }
}
