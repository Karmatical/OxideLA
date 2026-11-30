use super::*;
#[test]
fn permission_is_exact_and_fails_closed() {
    for json in [
        "",
        "{}",
        "null",
        r#"{"perks":["flight","STAFF_MENU"]}"#,
        r#"{"perks":"staff_menu"}"#,
    ] {
        assert!(!granted(json));
    }
    assert!(granted(r#"{"perks":["staff_menu"]}"#));
    let mut flight = Flight {
        allowed: false,
        active: false,
        reply: None,
    };
    flight.toggle();
    assert!(!flight.active);
    flight.allowed = true;
    flight.toggle();
    assert!(flight.active);
    flight.toggle();
    assert!(!flight.active);
}
