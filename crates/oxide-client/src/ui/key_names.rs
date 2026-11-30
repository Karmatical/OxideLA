//! Beta's keyboard numbers and names (org.lwjgl.input.Keyboard), for files that store keys as
//! Beta's mods wrote them: HowManyItems' config and SinglePlayerCommands' key bindings.
use winit::keyboard::KeyCode;

const KEYS: [(u16, &str, KeyCode); 103] = {
    use KeyCode::*;
    [
        (1, "ESCAPE", Escape),
        (2, "1", Digit1),
        (3, "2", Digit2),
        (4, "3", Digit3),
        (5, "4", Digit4),
        (6, "5", Digit5),
        (7, "6", Digit6),
        (8, "7", Digit7),
        (9, "8", Digit8),
        (10, "9", Digit9),
        (11, "0", Digit0),
        (12, "MINUS", Minus),
        (13, "EQUALS", Equal),
        (14, "BACK", Backspace),
        (15, "TAB", Tab),
        (16, "Q", KeyQ),
        (17, "W", KeyW),
        (18, "E", KeyE),
        (19, "R", KeyR),
        (20, "T", KeyT),
        (21, "Y", KeyY),
        (22, "U", KeyU),
        (23, "I", KeyI),
        (24, "O", KeyO),
        (25, "P", KeyP),
        (26, "LBRACKET", BracketLeft),
        (27, "RBRACKET", BracketRight),
        (28, "RETURN", Enter),
        (29, "LCONTROL", ControlLeft),
        (30, "A", KeyA),
        (31, "S", KeyS),
        (32, "D", KeyD),
        (33, "F", KeyF),
        (34, "G", KeyG),
        (35, "H", KeyH),
        (36, "J", KeyJ),
        (37, "K", KeyK),
        (38, "L", KeyL),
        (39, "SEMICOLON", Semicolon),
        (40, "APOSTROPHE", Quote),
        (41, "GRAVE", Backquote),
        (42, "LSHIFT", ShiftLeft),
        (43, "BACKSLASH", Backslash),
        (44, "Z", KeyZ),
        (45, "X", KeyX),
        (46, "C", KeyC),
        (47, "V", KeyV),
        (48, "B", KeyB),
        (49, "N", KeyN),
        (50, "M", KeyM),
        (51, "COMMA", Comma),
        (52, "PERIOD", Period),
        (53, "SLASH", Slash),
        (54, "RSHIFT", ShiftRight),
        (55, "MULTIPLY", NumpadMultiply),
        (56, "LMENU", AltLeft),
        (57, "SPACE", Space),
        (58, "CAPITAL", CapsLock),
        (59, "F1", F1),
        (60, "F2", F2),
        (61, "F3", F3),
        (62, "F4", F4),
        (63, "F5", F5),
        (64, "F6", F6),
        (65, "F7", F7),
        (66, "F8", F8),
        (67, "F9", F9),
        (68, "F10", F10),
        (69, "NUMLOCK", NumLock),
        (70, "SCROLL", ScrollLock),
        (71, "NUMPAD7", Numpad7),
        (72, "NUMPAD8", Numpad8),
        (73, "NUMPAD9", Numpad9),
        (74, "SUBTRACT", NumpadSubtract),
        (75, "NUMPAD4", Numpad4),
        (76, "NUMPAD5", Numpad5),
        (77, "NUMPAD6", Numpad6),
        (78, "ADD", NumpadAdd),
        (79, "NUMPAD1", Numpad1),
        (80, "NUMPAD2", Numpad2),
        (81, "NUMPAD3", Numpad3),
        (82, "NUMPAD0", Numpad0),
        (83, "DECIMAL", NumpadDecimal),
        (87, "F11", F11),
        (88, "F12", F12),
        (156, "NUMPADENTER", NumpadEnter),
        (157, "RCONTROL", ControlRight),
        (181, "DIVIDE", NumpadDivide),
        (184, "RMENU", AltRight),
        (197, "PAUSE", Pause),
        (199, "HOME", Home),
        (200, "UP", ArrowUp),
        (201, "PRIOR", PageUp),
        (203, "LEFT", ArrowLeft),
        (205, "RIGHT", ArrowRight),
        (207, "END", End),
        (208, "DOWN", ArrowDown),
        (209, "NEXT", PageDown),
        (210, "INSERT", Insert),
        (211, "DELETE", Delete),
        (219, "LMETA", SuperLeft),
        (220, "RMETA", SuperRight),
        (221, "APPS", ContextMenu),
    ]
};

/// Keyboard's number for a key; 0 (KEY_NONE) for one it has no number for.
pub fn code(key: KeyCode) -> u16 {
    KEYS.iter().find(|k| k.2 == key).map_or(0, |k| k.0)
}

/// The key with Keyboard's number `code`; KEY_NONE and unknown numbers are none.
pub fn key(code: u16) -> Option<KeyCode> {
    KEYS.iter().find(|k| k.0 == code).map(|k| k.2)
}

/// Keyboard.getKeyName: "NONE" for no key.
pub fn name(key: Option<KeyCode>) -> &'static str {
    key.and_then(|key| KEYS.iter().find(|k| k.2 == key))
        .map_or("NONE", |k| k.1)
}

/// Keyboard.getKeyIndex of an upper-cased name.
pub fn from_name(name: &str) -> Option<KeyCode> {
    let name = name.to_uppercase();
    KEYS.iter().find(|k| k.1 == name).map(|k| k.2)
}

#[cfg(test)]
mod tests;
