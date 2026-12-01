use super::*;
use crate::emote::Clip;
use std::sync::Arc;

fn layout(ids: &[&str]) -> Layout {
    Layout::from_saved(&ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>())
}

/// A library of empty clips with these ids, in this order.
fn clips(ids: &[&str]) -> Library {
    Library {
        clips: ids.iter().map(|id| Arc::new(Clip::blank(id, id))).collect(),
        ..Library::default()
    }
}

const LETTERS: [&str; 11] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"];

fn pointed(dx: f64, dy: f64) -> Wheel {
    let mut wheel = Wheel::default();
    wheel.open(Instant::now());
    wheel.moved(dx, dy, 1.);
    wheel
}

/// Moves the pointer to a slot of the page, counted clockwise from the top.
fn point_at(wheel: &mut Wheel, slot: usize) {
    let angle = slot as f32 / SLOTS as f32 * TAU;
    wheel.pointer = Vec2::new(angle.sin(), -angle.cos()) * 50.;
}

#[test]
fn pointer_picks_slots_clockwise_from_the_top() {
    let slots = layout(&["a", "b", "c", "d", "e", "f", "", "h"]);
    let library = clips(&LETTERS[..8]);
    // In the middle nothing is picked, so letting go cancels.
    assert_eq!(pointed(0., 0.).selected(&slots, &library), None);
    for (dx, dy, id) in [
        (0., -40., "a"),
        (40., -40., "b"),
        (40., 0., "c"),
        (40., 40., "d"),
        (0., 40., "e"),
        (-40., 40., "f"),
        (-40., -40., "h"),
    ] {
        assert_eq!(
            pointed(dx, dy).selected(&slots, &library).as_deref(),
            Some(id)
        );
    }
    // An empty slot plays nothing.
    assert_eq!(pointed(-40., 0.).selected(&slots, &library), None);
}

#[test]
fn pointer_stays_within_reach_and_scales_with_the_gui() {
    let slots = layout(&LETTERS[..8]);
    let library = clips(&LETTERS[..8]);
    let mut wheel = Wheel::default();
    wheel.open(Instant::now());
    wheel.moved(30., 0., 3.);
    // Ten GUI pixels at scale 3 are inside the dead zone.
    assert_eq!(wheel.selected(&slots, &library), None);
    wheel.moved(9000., 0., 3.);
    assert!((wheel.pointer - Vec2::new(REACH, 0.)).length() < 1e-3);
    wheel.moved(f64::from(-2. * REACH * 3.), 0., 3.);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("g"));
}

#[test]
fn emotes_off_the_wheel_wait_on_the_pages_after_it() {
    // Three emotes on the wheel; the other eight of the library are the collection.
    let slots = layout(&["c", "a", "k"]);
    let library = clips(&LETTERS);
    let mut wheel = pointed(0., -40.);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("c"));
    // One page of the wheel, then the collection in the library's order.
    wheel.scroll(-1, &slots, &library);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("b"));
    point_at(&mut wheel, 7);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("j"));
    // Its pages come round to the wheel again, either way.
    wheel.scroll(-1, &slots, &library);
    point_at(&mut wheel, 1);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("a"));
    wheel.scroll(1, &slots, &library);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("d"));
    // With everything on the wheel there is no page but its own.
    let all = layout(&LETTERS[..8]);
    let few = clips(&LETTERS[..8]);
    let mut wheel = pointed(0., -40.);
    wheel.scroll(-1, &all, &few);
    assert_eq!(wheel.selected(&all, &few).as_deref(), Some("a"));
    // The wheel opens on its own first page each time.
    let mut wheel = pointed(0., -40.);
    wheel.scroll(-1, &slots, &library);
    wheel.open(Instant::now());
    wheel.moved(0., -40., 1.);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("c"));
}

#[test]
fn clicking_plays_and_dragging_rearranges_the_wheel() {
    let mut slots = layout(&["a", "b", "c"]);
    let library = clips(&LETTERS[..5]);
    let mut wheel = pointed(0., -40.);
    wheel.press(&slots, &library);
    assert!(wheel.dragging());
    assert_eq!(
        wheel.release(&mut slots, &library),
        Released::Play("a".into())
    );
    assert!(!wheel.dragging());
    // Dragged a quarter turn round to slot 2, the two emotes change places.
    wheel.press(&slots, &library);
    point_at(&mut wheel, 2);
    assert_eq!(wheel.release(&mut slots, &library), Released::Moved);
    assert_eq!(slots, layout(&["c", "b", "a"]));
    // Dropped on an empty slot, it leaves its own empty.
    wheel.press(&slots, &library);
    point_at(&mut wheel, 4);
    assert_eq!(wheel.release(&mut slots, &library), Released::Moved);
    assert_eq!(slots, layout(&["c", "b", "", "", "a"]));
    // Let go in the middle, it stays where it was; an empty slot cannot be picked up.
    wheel.press(&slots, &library);
    wheel.pointer = Vec2::ZERO;
    assert_eq!(wheel.release(&mut slots, &library), Released::Nothing);
    assert_eq!(slots, layout(&["c", "b", "", "", "a"]));
    point_at(&mut wheel, 3);
    assert_eq!(wheel.selected(&slots, &library), None);
    wheel.press(&slots, &library);
    assert!(!wheel.dragging());
    assert_eq!(wheel.release(&mut slots, &library), Released::Nothing);
}

#[test]
fn emotes_move_between_the_wheel_and_the_collection() {
    let mut slots = layout(&["a", "b", "c"]);
    let library = clips(&LETTERS[..6]);
    let mut wheel = pointed(0., -40.);
    // An emote of the collection plays from there with a click.
    wheel.scroll(-1, &slots, &library);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("d"));
    wheel.press(&slots, &library);
    assert_eq!(
        wheel.release(&mut slots, &library),
        Released::Play("d".into())
    );
    assert_eq!(
        wheel.selected(&slots, &library).as_deref(),
        Some("d"),
        "still on its page"
    );
    // Dragged back to the wheel (two pages up while it is held: the page to drop on, then
    // the wheel's own) onto slot 1, it takes that slot; what sat there joins the collection.
    wheel.press(&slots, &library);
    wheel.scroll(1, &slots, &library);
    wheel.scroll(1, &slots, &library);
    point_at(&mut wheel, 1);
    assert_eq!(wheel.release(&mut slots, &library), Released::Moved);
    assert_eq!(slots, layout(&["a", "d", "c"]));
    wheel.scroll(-1, &slots, &library);
    point_at(&mut wheel, 0);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("b"));
    // A wheel emote dropped anywhere on the collection leaves the wheel.
    wheel.scroll(1, &slots, &library);
    point_at(&mut wheel, 2);
    wheel.press(&slots, &library);
    wheel.scroll(-1, &slots, &library);
    wheel.scroll(-1, &slots, &library);
    point_at(&mut wheel, 6);
    assert_eq!(wheel.release(&mut slots, &library), Released::Moved);
    assert_eq!(slots, layout(&["a", "d"]));
    // The wheel stays on the collection's page it was dropped on.
    point_at(&mut wheel, 1);
    assert_eq!(wheel.selected(&slots, &library).as_deref(), Some("c"));
    // Within the collection nothing moves: its order is the library's.
    wheel.press(&slots, &library);
    point_at(&mut wheel, 3);
    assert_eq!(wheel.release(&mut slots, &library), Released::Nothing);
    assert_eq!(slots, layout(&["a", "d"]));
}

#[test]
fn dragging_reaches_a_new_page_of_the_wheel() {
    let mut slots = layout(&["a", "b"]);
    let library = clips(&LETTERS[..2]);
    let mut wheel = pointed(0., -40.);
    wheel.scroll(-1, &slots, &library);
    assert_eq!(
        wheel.selected(&slots, &library).as_deref(),
        Some("a"),
        "one page has nowhere to turn to"
    );
    wheel.press(&slots, &library);
    wheel.scroll(-1, &slots, &library);
    assert_eq!(wheel.release(&mut slots, &library), Released::Moved);
    assert_eq!(slots.get(0), None);
    assert_eq!(slots.get(SLOTS), Some("a"));
    assert_eq!(
        wheel.selected(&slots, &library).as_deref(),
        Some("a"),
        "the wheel stays on the new page"
    );
}

#[test]
fn a_new_wheel_has_the_default_emotes_and_an_arranged_one_is_kept() {
    let built_in = Library::built_in();
    let mut slots = Layout::default();
    slots.sync(&built_in);
    assert_eq!(slots.saved(), DEFAULT_WHEEL);
    // Every default is a clip the client ships, and the rest wait in the collection.
    assert!(DEFAULT_WHEEL.iter().all(|id| built_in.find(id).is_some()));
    let wheel = Wheel::default();
    assert_eq!(wheel.pages(&slots, &built_in).more, ["tip_hat"]);
    // A saved order survives, with its gap and a clip whose file is away, and takes in
    // nothing by itself.
    let mut slots = layout(&["sit", "", "mine", "wave"]);
    slots.sync(&built_in);
    assert_eq!(slots.saved(), ["sit", "", "mine", "wave"]);
    assert_eq!(Layout::from_saved(&slots.saved()), slots);
    // The wheel arranged before the collection existed: the rat dance takes the hat tip's
    // slot, unless it is on the wheel already or the hat tip is not.
    let mut old = layout(&["wave", "tip_hat", "bow"]);
    old.replace("tip_hat", "rat_dance");
    assert_eq!(old, layout(&["wave", "rat_dance", "bow"]));
    old.replace("tip_hat", "rat_dance");
    let mut both = layout(&["rat_dance", "tip_hat"]);
    both.replace("tip_hat", "rat_dance");
    assert_eq!(both, layout(&["rat_dance", "tip_hat"]));
    let mut neither = layout(&["wave"]);
    neither.replace("tip_hat", "rat_dance");
    assert_eq!(neither, layout(&["wave"]));
}

#[test]
fn wheel_draws_a_slice_and_a_player_for_every_emote() {
    let widths = [6; 256];
    let library = Library::built_in();
    let mut slots = Layout::default();
    slots.sync(&library);
    for page in 0..2 {
        let mut b = Builder {
            mesh: Default::default(),
            scale: 2.,
            glyph_widths: &widths,
        };
        let mut wheel = pointed(0., 0.);
        wheel.scroll(-page, &slots, &library);
        wheel.build(&mut b, (427., 240.), &slots, &library, None, Instant::now());
        let slices: Vec<_> = b.mesh.vertices.iter().filter(|v| v.mode == 12.).collect();
        assert_eq!(slices.len(), SLOTS * 6 * 4);
        // Every slice lies within the wheel's ring about the middle of the screen.
        let center = Vec2::new(213., 120.) * 2.;
        for vertex in slices {
            let radius = (Vec2::new(vertex.position[0], vertex.position[1]) - center).length() / 2.;
            assert!((INNER - 0.01..=OUTER + 0.01).contains(&radius), "{radius}");
        }
        // Each emote of the page is drawn as a player in its skin (mode 3 without a look).
        let emotes = if page == 0 { SLOTS } else { 1 };
        let players = b.mesh.vertices.iter().filter(|v| v.mode == 3.).count();
        assert!(players >= emotes * 6 * 4, "page {page}: {players}");
    }
}
