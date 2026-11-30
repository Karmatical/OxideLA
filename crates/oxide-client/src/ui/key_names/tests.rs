use super::*;

#[test]
fn key_names_round_trip() {
    assert_eq!(code(KeyCode::KeyR), 19);
    assert_eq!(code(KeyCode::Backspace), 14);
    assert_eq!(code(KeyCode::Enter), 28);
    assert_eq!(code(KeyCode::Delete), 211);
    assert_eq!(key(24), Some(KeyCode::KeyO));
    assert_eq!(key(0), None);
    assert_eq!(name(Some(KeyCode::KeyU)), "U");
    assert_eq!(name(None), "NONE");
    assert_eq!(from_name("numpad1"), Some(KeyCode::Numpad1));
    assert_eq!(from_name("NONE"), None);
    for (code, name, _) in KEYS {
        assert_eq!(KEYS.iter().filter(|k| k.0 == code).count(), 1, "{name}");
    }
}
