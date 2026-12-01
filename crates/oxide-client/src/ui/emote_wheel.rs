//! The emote wheel: held open by its key, steered by the mouse, and played on release. Each
//! slot shows its emote playing, and dragging one slot onto another rearranges the wheel.

use crate::{
    emote::{Library, Playing},
    hud::Builder,
    mesh::Mesh,
};
use glam::Vec2;
use std::f32::consts::TAU;
use web_time::Instant;

/// Emotes on one page of the wheel; the mouse wheel turns the pages.
pub const SLOTS: usize = 8;
const INNER: f32 = 30.;
const OUTER: f32 = 104.;
/// How far the pointer travels from the middle, in GUI pixels.
const REACH: f32 = 84.;
/// Inside this the wheel picks nothing, so letting go there cancels.
const DEAD_ZONE: f32 = 18.;
/// GUI pixels to a block of a slot's player.
const PREVIEW: f32 = 19.;

/// The emotes on the wheel when the player has not arranged it: one page.
pub const DEFAULT_WHEEL: [&str; SLOTS] = [
    "wave",
    "clap",
    "dance",
    "sit",
    "facepalm",
    "shrug",
    "bow",
    "rat_dance",
];

/// Which emote sits in which slot of the wheel, by clip id, a page of `SLOTS` at a time. A
/// slot may be empty, and may name a clip that is not loaded just now (its file is being
/// edited, say): that slot shows empty and takes the clip back when it returns. Every emote
/// that has no slot is in the collection, on the pages after the wheel's own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    slots: Vec<Option<String>>,
}
impl Layout {
    /// From the saved list, where an empty name is an empty slot.
    pub fn from_saved(saved: &[String]) -> Self {
        let mut layout = Self {
            slots: saved
                .iter()
                .map(|id| (!id.is_empty()).then(|| id.clone()))
                .collect(),
        };
        layout.trim();
        layout
    }

    pub fn saved(&self) -> Vec<String> {
        self.slots
            .iter()
            .map(|slot| slot.clone().unwrap_or_default())
            .collect()
    }

    /// A wheel nobody has arranged takes the default emotes. One that has been keeps what it
    /// has: emotes new to the client wait in the collection to be put on it.
    pub fn sync(&mut self, library: &Library) {
        if self.slots.is_empty() {
            self.slots = DEFAULT_WHEEL
                .iter()
                .map(|id| library.find(id).map(|clip| clip.id.clone()))
                .collect();
            self.trim();
        }
    }

    /// Puts `to` where `from` sits on the wheel, unless `to` already has a slot.
    pub fn replace(&mut self, from: &str, to: &str) {
        if self.slots.iter().flatten().any(|id| id == to) {
            return;
        }
        if let Some(slot) = self
            .slots
            .iter_mut()
            .find(|slot| slot.as_deref() == Some(from))
        {
            *slot = Some(to.to_owned());
        }
    }

    fn trim(&mut self) {
        while self.slots.last().is_some_and(Option::is_none) {
            self.slots.pop();
        }
    }

    pub fn get(&self, slot: usize) -> Option<&str> {
        self.slots.get(slot)?.as_deref()
    }

    fn has(&self, id: &str) -> bool {
        self.slots.iter().flatten().any(|known| known == id)
    }

    /// Exchanges two slots, either of which may be empty or past the last page.
    fn swap(&mut self, a: usize, b: usize) {
        let needed = a.max(b) + 1;
        if self.slots.len() < needed {
            self.slots.resize(needed, None);
        }
        self.slots.swap(a, b);
        self.trim();
    }

    /// Puts an emote from the collection in a slot; what sat there goes to the collection.
    fn place(&mut self, slot: usize, id: &str) {
        if self.slots.len() <= slot {
            self.slots.resize(slot + 1, None);
        }
        self.slots[slot] = Some(id.to_owned());
    }

    /// Takes a slot's emote off the wheel, into the collection.
    fn clear(&mut self, slot: usize) {
        if let Some(slot) = self.slots.get_mut(slot) {
            *slot = None;
        }
        self.trim();
    }

    fn pages(&self) -> usize {
        self.slots.len().div_ceil(SLOTS).max(1)
    }
}

/// What letting go of the mouse button did.
#[derive(Debug, PartialEq, Eq)]
pub enum Released {
    Nothing,
    /// The pressed emote was let go where it was: play it.
    Play(String),
    /// An emote was dropped somewhere else: the layout changed.
    Moved,
}

/// A place the pointer can be over: a slot of the wheel, or an emote of the collection.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Spot {
    Wheel(usize),
    /// A collection page's slot, with the emote in it if it has one.
    More(Option<String>),
}

/// The wheel's pages as they are now: its own, one more to drop on while an emote is held,
/// then the collection's.
struct Pages<'a> {
    wheel: usize,
    more: Vec<&'a str>,
}
impl Pages<'_> {
    fn count(&self) -> usize {
        self.wheel + self.more.len().div_ceil(SLOTS)
    }
}

#[derive(Default)]
pub struct Wheel {
    pub open: bool,
    pointer: Vec2,
    page: usize,
    /// What the mouse button went down on, held to be dropped somewhere else.
    grabbed: Option<Spot>,
    /// When the wheel opened: its previews play from then.
    opened: Option<Instant>,
}
impl Wheel {
    pub fn open(&mut self, now: Instant) {
        self.open = true;
        self.pointer = Vec2::ZERO;
        self.grabbed = None;
        self.opened = Some(now);
        self.page = 0;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.grabbed = None;
    }

    /// Mouse movement in window pixels, at this GUI scale.
    pub fn moved(&mut self, dx: f64, dy: f64, scale: f32) {
        self.pointer = (self.pointer + Vec2::new(dx as f32, dy as f32) / scale.max(1.))
            .clamp_length_max(REACH);
    }

    fn pages<'a>(&self, layout: &Layout, library: &'a Library) -> Pages<'a> {
        Pages {
            wheel: layout.pages() + usize::from(self.grabbed.is_some()),
            more: library
                .clips
                .iter()
                .map(|clip| clip.id.as_str())
                .filter(|id| !layout.has(id))
                .collect(),
        }
    }

    pub fn scroll(&mut self, steps: i32, layout: &Layout, library: &Library) {
        let pages = self.pages(layout, library).count() as i32;
        self.page = (self.page(layout, library) as i32 - steps).rem_euclid(pages) as usize;
    }

    fn page(&self, layout: &Layout, library: &Library) -> usize {
        self.page.min(self.pages(layout, library).count() - 1)
    }

    /// The slot of the page the pointer is over, counted clockwise from the top.
    fn slot(&self) -> Option<usize> {
        if self.pointer.length() < DEAD_ZONE {
            return None;
        }
        let turn = self.pointer.x.atan2(-self.pointer.y) / TAU;
        Some((turn * SLOTS as f32).round().rem_euclid(SLOTS as f32) as usize)
    }

    /// What is in a slot of a page: a slot of the wheel, or an emote of the collection.
    fn spot(&self, page: usize, slot: usize, pages: &Pages<'_>) -> Spot {
        if page < pages.wheel {
            Spot::Wheel(page * SLOTS + slot)
        } else {
            let index = (page - pages.wheel) * SLOTS + slot;
            Spot::More(pages.more.get(index).map(|id| (*id).to_owned()))
        }
    }

    fn hovered(&self, layout: &Layout, library: &Library) -> Option<Spot> {
        let pages = self.pages(layout, library);
        Some(self.spot(self.page(layout, library), self.slot()?, &pages))
    }

    fn emote(spot: &Spot, layout: &Layout) -> Option<String> {
        match spot {
            Spot::Wheel(slot) => layout.get(*slot).map(str::to_owned),
            Spot::More(id) => id.clone(),
        }
    }

    /// The emote the pointer is over, by its id.
    pub fn selected(&self, layout: &Layout, library: &Library) -> Option<String> {
        Self::emote(&self.hovered(layout, library)?, layout)
    }

    /// The mouse button going down picks up the emote under the pointer.
    pub fn press(&mut self, layout: &Layout, library: &Library) {
        let spot = self
            .hovered(layout, library)
            .filter(|spot| Self::emote(spot, layout).is_some());
        // Holding an emote puts a page to drop it on before the collection's.
        if spot.is_some() && self.page(layout, library) >= layout.pages() {
            self.page = self.page(layout, library) + 1;
        }
        self.grabbed = spot;
    }

    /// The mouse button coming up. On what it went down on, that plays; a slot dropped on
    /// another exchanges the two; an emote from the collection takes the slot it is dropped
    /// on; one dropped on the collection leaves the wheel; in the middle nothing changes.
    pub fn release(&mut self, layout: &mut Layout, library: &Library) -> Released {
        // Found while the emote is still held, when there is a page more to be over.
        let hovered = self.hovered(layout, library);
        let page = self.page(layout, library);
        let wheel_pages = layout.pages();
        let Some(from) = self.grabbed.take() else {
            return Released::Nothing;
        };
        let released = match (&from, hovered) {
            (from, Some(to)) if *from == to => match Self::emote(from, layout) {
                Some(id) => Released::Play(id),
                None => Released::Nothing,
            },
            (Spot::Wheel(a), Some(Spot::Wheel(b))) => {
                layout.swap(*a, b);
                Released::Moved
            }
            (Spot::More(Some(id)), Some(Spot::Wheel(slot))) => {
                layout.place(slot, id);
                Released::Moved
            }
            (Spot::Wheel(slot), Some(Spot::More(_))) => {
                layout.clear(*slot);
                Released::Moved
            }
            _ => Released::Nothing,
        };
        // The page to drop on is gone (or became the wheel's own): stay on what was shown.
        self.page = if page < wheel_pages {
            page
        } else if page == wheel_pages {
            page.min(layout.pages())
        } else {
            layout.pages() + (page - wheel_pages - 1)
        };
        released
    }

    pub fn dragging(&self) -> bool {
        self.grabbed.is_some()
    }

    /// Draws the wheel in the middle of a `w` by `h` GUI screen.
    pub fn build(
        &self,
        b: &mut Builder<'_>,
        (w, h): (f32, f32),
        layout: &Layout,
        library: &Library,
        look: Option<crate::player_appearance::Look>,
        now: Instant,
    ) {
        let center = Vec2::new((w / 2.).floor(), (h / 2.).floor());
        let pages = self.pages(layout, library);
        let page = self.page(layout, library);
        let hovered = self.hovered(layout, library);
        let point = |turn: f32, radius: f32| {
            let angle = turn * TAU;
            center + Vec2::new(angle.sin(), -angle.cos()) * radius
        };
        let slot_turn = 1. / SLOTS as f32;
        let clip = |spot: &Spot| Self::emote(spot, layout).and_then(|id| library.find(&id));
        for slot in 0..SLOTS {
            let spot = self.spot(page, slot, &pages);
            let chosen = hovered.as_ref() == Some(&spot);
            let held = self.grabbed.as_ref() == Some(&spot) && clip(&spot).is_some();
            let filled = clip(&spot).is_some();
            // A held emote can be dropped on any slot, an empty one too.
            let (color, alpha) = if chosen && (filled || self.grabbed.is_some()) {
                ([1.; 3], 0.45)
            } else if filled {
                ([0.; 3], 0.55)
            } else {
                ([0.; 3], 0.25)
            };
            // Each slot is an arc of short straight pieces, with a gap to its neighbours.
            const PIECES: usize = 6;
            let (from, to) = (
                (slot as f32 - 0.5) * slot_turn + 0.004,
                (slot as f32 + 0.5) * slot_turn - 0.004,
            );
            for piece in 0..PIECES {
                let a = from + (to - from) * piece as f32 / PIECES as f32;
                let c = from + (to - from) * (piece + 1) as f32 / PIECES as f32;
                b.alpha_corners(
                    [
                        point(a, INNER),
                        point(c, INNER),
                        point(c, OUTER),
                        point(a, OUTER),
                    ]
                    .map(|corner| corner.to_array()),
                    color,
                    alpha,
                );
            }
            // The held emote travels with the pointer instead.
            if let Some(clip) = clip(&spot).filter(|_| !held) {
                let at = point(slot as f32 * slot_turn, (INNER + OUTER) / 2.);
                self.draw_emote(b, clip, at, chosen, look, now);
            }
        }
        if let Some(clip) = self.grabbed.as_ref().and_then(clip) {
            self.draw_emote(b, clip, center + self.pointer, true, look, now);
        }
        // The middle says which pages these are: the wheel's own, or the collection's.
        let (title, number, of) = if page < pages.wheel {
            ("Wheel", page + 1, pages.wheel)
        } else {
            ("More", page - pages.wheel + 1, pages.count() - pages.wheel)
        };
        if library.clips.is_empty() {
            b.center("No emotes", center.x, center.y - 4., [0.75; 3]);
        } else {
            b.center(title, center.x, center.y - 9., [0.75; 3]);
            if of > 1 {
                b.center(
                    &format!("{number}/{of}"),
                    center.x,
                    center.y + 1.,
                    [0.75; 3],
                );
            }
        }
        let below = center.y + OUTER + 4.;
        if below + 9. <= h {
            let hint = if self.grabbed.is_some() {
                "Drop on a slot, or on More to take it off"
            } else if cfg!(debug_assertions) {
                "Scroll for more, drag to move, right click to edit"
            } else {
                "Scroll for more, drag to rearrange"
            };
            b.center(hint, center.x, below, [0.63; 3]);
        }
        // A file that would not load, so its author sees why without leaving the game.
        if let Some(problem) = library.problems.first()
            && below + 20. <= h
        {
            let text = crate::hud::fit(problem, b, w - 8.);
            b.center(&text, center.x, below + 11., [1., 0.33, 0.33]);
        }
        if self.grabbed.is_none() {
            let pointer = center + self.pointer;
            b.solid([pointer.x - 1., pointer.y - 1., 3., 3.], [1.; 3]);
        }
    }

    /// One emote, playing, with its name under it, about `at`.
    fn draw_emote(
        &self,
        b: &mut Builder<'_>,
        clip: &std::sync::Arc<crate::emote::Clip>,
        at: Vec2,
        chosen: bool,
        look: Option<crate::player_appearance::Look>,
        now: Instant,
    ) {
        let playing = Playing::preview(clip.clone(), self.opened.unwrap_or(now));
        let mut doll = crate::entity_mesh::emote_portrait(look, playing, now);
        doll.indices = far_to_near(&doll);
        let feet = at + Vec2::new(0., 9.);
        for vertex in &mut doll.vertices {
            let [x, y, z] = vertex.position;
            vertex.position = [
                (feet.x + x * PREVIEW) * b.scale,
                (feet.y - y * PREVIEW) * b.scale,
                z,
            ];
        }
        b.mesh.append(doll);
        let text = crate::hud::fit(&clip.name, b, 58.);
        let color = if chosen { [1., 1., 0.63] } else { [1.; 3] };
        b.center(&text, at.x, feet.y + 2., color);
    }
}

/// The HUD has no depth buffer: the faces turned toward the viewer, the farthest first. A bent
/// limb's faces are not a box's six, so they are ordered one by one, by their middles.
fn far_to_near(doll: &Mesh) -> Vec<u32> {
    let point = |i: u32| glam::Vec3::from_array(doll.vertices[i as usize].position);
    let mut quads: Vec<(f32, &[u32; 6])> = doll
        .indices
        .as_chunks::<6>()
        .0
        .iter()
        .filter(|q| {
            (point(q[1]) - point(q[0]))
                .cross(point(q[2]) - point(q[0]))
                .z
                > 0.
        })
        .map(|q| (q.iter().map(|&i| point(i).z).sum::<f32>(), q))
        .collect();
    quads.sort_by(|a, b| a.0.total_cmp(&b.0));
    quads.into_iter().flat_map(|(_, q)| *q).collect()
}

#[cfg(test)]
mod tests;
