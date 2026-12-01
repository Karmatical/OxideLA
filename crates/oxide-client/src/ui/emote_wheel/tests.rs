use super::*;

#[test]
fn pointer_picks_slots_clockwise_from_the_top() {
    let mut wheel = Wheel::default();
    wheel.open();
    // In the middle nothing is picked, so letting go cancels.
    assert_eq!(wheel.selected(8), None);
    wheel.moved(0., -40., 1.);
    assert_eq!(wheel.selected(8), Some(0));
    for (dx, dy, slot) in [
        (40., -40., 1),
        (40., 0., 2),
        (40., 40., 3),
        (0., 40., 4),
        (-40., 40., 5),
        (-40., 0., 6),
        (-40., -40., 7),
    ] {
        wheel.open();
        wheel.moved(dx, dy, 1.);
        assert_eq!(wheel.selected(8), Some(slot));
    }
    // An empty slot plays nothing.
    wheel.open();
    wheel.moved(-40., 0., 1.);
    assert_eq!(wheel.selected(6), None);
}

#[test]
fn pointer_stays_within_reach_and_scales_with_the_gui() {
    let mut wheel = Wheel::default();
    wheel.open();
    wheel.moved(30., 0., 3.);
    // Ten GUI pixels at scale 3 are inside the dead zone.
    assert_eq!(wheel.selected(8), None);
    wheel.moved(9000., 0., 3.);
    assert!((wheel.pointer - Vec2::new(REACH, 0.)).length() < 1e-3);
    wheel.moved(f64::from(-2. * REACH * 3.), 0., 3.);
    assert_eq!(wheel.selected(8), Some(6));
}

#[test]
fn scrolling_turns_pages() {
    let mut wheel = Wheel::default();
    wheel.open();
    wheel.moved(0., -40., 1.);
    assert_eq!(wheel.selected(11), Some(0));
    wheel.scroll(-1, 11);
    assert_eq!(wheel.selected(11), Some(8));
    // Slot 3 of the second page is past the end of eleven emotes.
    wheel.open();
    wheel.moved(40., 40., 1.);
    assert_eq!(wheel.selected(11), None);
    wheel.scroll(-1, 11);
    assert_eq!(wheel.selected(11), Some(3));
    // With fewer emotes than the page it was left on, the wheel shows its last page.
    wheel.scroll(-1, 11);
    assert_eq!(wheel.selected(4), Some(3));
}

#[test]
fn wheel_draws_a_slice_for_every_slot() {
    let widths = [6; 256];
    let mut b = Builder {
        mesh: Default::default(),
        scale: 2.,
        glyph_widths: &widths,
    };
    let mut wheel = Wheel::default();
    wheel.open();
    wheel.build(&mut b, (427., 240.), &["Wave", "Clap"]);
    let translucent = b.mesh.vertices.iter().filter(|v| v.mode == 12.).count();
    assert_eq!(translucent, SLOTS * 6 * 4);
    // Every slice lies within the wheel's ring about the middle of the screen.
    let center = Vec2::new(213., 120.) * 2.;
    for vertex in b.mesh.vertices.iter().filter(|v| v.mode == 12.) {
        let radius = (Vec2::new(vertex.position[0], vertex.position[1]) - center).length() / 2.;
        assert!((INNER - 0.01..=OUTER + 0.01).contains(&radius), "{radius}");
    }
}
