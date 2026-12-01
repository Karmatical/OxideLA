use super::*;

fn layout(ids: &[&str]) -> Layout {
    Layout::from_saved(&ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>())
}

fn pointed(dx: f64, dy: f64) -> Wheel {
    let mut wheel = Wheel::default();
    wheel.open(Instant::now());
    wheel.moved(dx, dy, 1.);
    wheel
}

#[test]
fn pointer_picks_slots_clockwise_from_the_top() {
    let slots = layout(&["a", "b", "c", "d", "e", "f", "", "h"]);
    // In the middle nothing is picked, so letting go cancels.
    assert_eq!(pointed(0., 0.).selected(&slots), None);
    for (dx, dy, id) in [
        (0., -40., "a"),
        (40., -40., "b"),
        (40., 0., "c"),
        (40., 40., "d"),
        (0., 40., "e"),
        (-40., 40., "f"),
        (-40., -40., "h"),
    ] {
        assert_eq!(pointed(dx, dy).selected(&slots), Some(id));
    }
    // An empty slot plays nothing.
    assert_eq!(pointed(-40., 0.).selected(&slots), None);
}

#[test]
fn pointer_stays_within_reach_and_scales_with_the_gui() {
    let slots = layout(&["a", "b", "c", "d", "e", "f", "g", "h"]);
    let mut wheel = Wheel::default();
    wheel.open(Instant::now());
    wheel.moved(30., 0., 3.);
    // Ten GUI pixels at scale 3 are inside the dead zone.
    assert_eq!(wheel.selected(&slots), None);
    wheel.moved(9000., 0., 3.);
    assert!((wheel.pointer - Vec2::new(REACH, 0.)).length() < 1e-3);
    wheel.moved(f64::from(-2. * REACH * 3.), 0., 3.);
    assert_eq!(wheel.selected(&slots), Some("g"));
}

#[test]
fn scrolling_turns_pages() {
    let slots = layout(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"]);
    let mut wheel = pointed(0., -40.);
    assert_eq!(wheel.selected(&slots), Some("a"));
    wheel.scroll(-1, &slots);
    assert_eq!(wheel.selected(&slots), Some("i"));
    wheel.scroll(-1, &slots);
    assert_eq!(wheel.selected(&slots), Some("a"));
    // With fewer emotes than the page it was left on, the wheel shows its last page.
    wheel.scroll(-1, &slots);
    assert_eq!(wheel.selected(&layout(&["a", "b"])), Some("a"));
}

#[test]
fn clicking_a_slot_plays_it_and_dragging_exchanges_two() {
    let mut slots = layout(&["a", "b", "c"]);
    let mut wheel = pointed(0., -40.);
    wheel.press(&slots);
    assert!(wheel.dragging());
    assert_eq!(wheel.release(&mut slots), Released::Play(0));
    assert!(!wheel.dragging());
    // Dragged a quarter turn round to slot 2, the two emotes change places.
    wheel.press(&slots);
    wheel.moved(40., 40., 1.);
    assert_eq!(wheel.release(&mut slots), Released::Moved);
    assert_eq!(slots, layout(&["c", "b", "a"]));
    // Dropped on an empty slot, it leaves its own empty.
    wheel.press(&slots);
    wheel.moved(-40., 60., 1.);
    assert_eq!(wheel.release(&mut slots), Released::Moved);
    assert_eq!(slots, layout(&["c", "b", "", "", "a"]));
    // Let go in the middle, it stays where it was; an empty slot cannot be picked up.
    wheel.press(&slots);
    wheel.moved(0., -60., 1.);
    assert_eq!(wheel.release(&mut slots), Released::Nothing);
    assert_eq!(slots, layout(&["c", "b", "", "", "a"]));
    wheel.moved(40., 40., 1.);
    assert_eq!(wheel.selected(&slots), None);
    wheel.press(&slots);
    assert!(!wheel.dragging());
    assert_eq!(wheel.release(&mut slots), Released::Nothing);
}

#[test]
fn dragging_reaches_a_new_page() {
    let mut slots = layout(&["a", "b"]);
    let mut wheel = pointed(0., -40.);
    wheel.scroll(-1, &slots);
    assert_eq!(
        wheel.selected(&slots),
        Some("a"),
        "one page has nowhere to turn to"
    );
    wheel.press(&slots);
    wheel.scroll(-1, &slots);
    assert_eq!(wheel.release(&mut slots), Released::Moved);
    assert_eq!(slots.get(0), None);
    assert_eq!(slots.get(SLOTS), Some("a"));
    assert_eq!(
        wheel.selected(&slots),
        Some("a"),
        "the wheel stays on the new page"
    );
}

#[test]
fn layout_keeps_its_order_and_takes_in_new_clips() {
    let library = Library::built_in();
    let mut slots = Layout::default();
    slots.sync(&library);
    let ids: Vec<_> = library.clips.iter().map(|clip| clip.id.clone()).collect();
    assert_eq!(slots.saved(), ids);
    // A saved order survives, with a gap and a clip whose file is away; clips new to the
    // wheel fill the gap first.
    let mut slots = layout(&["sit", "", "mine", "wave"]);
    slots.sync(&library);
    let saved = slots.saved();
    assert_eq!(&saved[..4], ["sit", "clap", "mine", "wave"]);
    assert_eq!(saved.len(), ids.len() + 1);
    for id in &ids {
        assert_eq!(saved.iter().filter(|slot| *slot == id).count(), 1);
    }
    assert_eq!(Layout::from_saved(&saved), slots);
}

#[test]
fn wheel_draws_a_slice_and_a_player_for_every_emote() {
    let widths = [6; 256];
    let mut b = Builder {
        mesh: Default::default(),
        scale: 2.,
        glyph_widths: &widths,
    };
    let library = Library::built_in();
    let mut slots = Layout::default();
    slots.sync(&library);
    let wheel = pointed(0., 0.);
    wheel.build(&mut b, (427., 240.), &slots, &library, None, Instant::now());
    let slices: Vec<_> = b.mesh.vertices.iter().filter(|v| v.mode == 12.).collect();
    assert_eq!(slices.len(), SLOTS * 6 * 4);
    // Every slice lies within the wheel's ring about the middle of the screen.
    let center = Vec2::new(213., 120.) * 2.;
    for vertex in slices {
        let radius = (Vec2::new(vertex.position[0], vertex.position[1]) - center).length() / 2.;
        assert!((INNER - 0.01..=OUTER + 0.01).contains(&radius), "{radius}");
    }
    // Each emote's player is drawn in its skin (mode 3 without a look), inside the ring.
    let players: Vec<_> = b.mesh.vertices.iter().filter(|v| v.mode == 3.).collect();
    assert!(players.len() >= library.clips.len() * 6 * 4);
    for vertex in players {
        let radius = (Vec2::new(vertex.position[0], vertex.position[1]) - center).length() / 2.;
        assert!(radius < OUTER + 12., "{radius}");
    }
}
