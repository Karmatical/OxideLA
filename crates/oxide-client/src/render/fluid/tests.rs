use super::*;
#[test]
fn water_has_color_and_alpha() {
    let mut w = Water::default();
    let a = w.pixels(false, 16);
    assert_eq!(a.len(), 1024);
    assert!(
        a.as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[2] == 255 && (146..=196).contains(&p[3]))
    );
    w.advance();
    assert_ne!(a, w.pixels(false, 16));
    assert_ne!(w.pixels(false, 16), w.pixels(true, 16));
}
