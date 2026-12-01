//! The emote wheel: held open by its key, steered by the mouse, and played on release.

use crate::hud::Builder;
use glam::Vec2;
use std::f32::consts::TAU;

/// Emotes on one page of the wheel; the mouse wheel turns the pages.
pub const SLOTS: usize = 8;
const INNER: f32 = 26.;
const OUTER: f32 = 86.;
/// How far the pointer travels from the middle, in GUI pixels.
const REACH: f32 = 70.;
/// Inside this the wheel picks nothing, so letting go there cancels.
const DEAD_ZONE: f32 = 16.;

#[derive(Default)]
pub struct Wheel {
    pub open: bool,
    pointer: Vec2,
    page: usize,
}
impl Wheel {
    pub fn open(&mut self) {
        self.open = true;
        self.pointer = Vec2::ZERO;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Mouse movement in window pixels, at this GUI scale.
    pub fn moved(&mut self, dx: f64, dy: f64, scale: f32) {
        self.pointer = (self.pointer + Vec2::new(dx as f32, dy as f32) / scale.max(1.))
            .clamp_length_max(REACH);
    }

    pub fn scroll(&mut self, steps: i32, emotes: usize) {
        let pages = emotes.div_ceil(SLOTS).max(1) as i32;
        self.page = (self.page as i32 - steps).rem_euclid(pages) as usize;
    }

    /// The slot the pointer is over, counted clockwise from the top.
    fn slot(&self) -> Option<usize> {
        if self.pointer.length() < DEAD_ZONE {
            return None;
        }
        let turn = self.pointer.x.atan2(-self.pointer.y) / TAU;
        Some((turn * SLOTS as f32).round().rem_euclid(SLOTS as f32) as usize)
    }

    fn page(&self, emotes: usize) -> usize {
        self.page.min(emotes.saturating_sub(1) / SLOTS)
    }

    /// The emote the pointer is over, as an index into the `emotes` on offer.
    pub fn selected(&self, emotes: usize) -> Option<usize> {
        let index = self.page(emotes) * SLOTS + self.slot()?;
        (index < emotes).then_some(index)
    }

    /// Draws the wheel in the middle of a `w` by `h` GUI screen.
    pub fn build(&self, b: &mut Builder<'_>, (w, h): (f32, f32), names: &[&str]) {
        let center = Vec2::new((w / 2.).floor(), (h / 2.).floor());
        let page = self.page(names.len());
        let selected = self.selected(names.len());
        let point = |turn: f32, radius: f32| {
            let angle = turn * TAU;
            center + Vec2::new(angle.sin(), -angle.cos()) * radius
        };
        for slot in 0..SLOTS {
            let index = page * SLOTS + slot;
            let name = names.get(index);
            let chosen = selected == Some(index);
            let (color, alpha) = match (name, chosen) {
                (Some(_), true) => ([1.; 3], 0.45),
                (Some(_), false) => ([0.; 3], 0.55),
                (None, _) => ([0.; 3], 0.25),
            };
            // Each slot is an arc of short straight pieces, with a gap to its neighbours.
            const PIECES: usize = 6;
            let slot_turn = 1. / SLOTS as f32;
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
            if let Some(name) = name {
                let at = point(slot as f32 * slot_turn, (INNER + OUTER) / 2.);
                let text = crate::hud::fit(name, b, 52.);
                let color = if chosen { [1., 1., 0.63] } else { [1.; 3] };
                b.center(&text, at.x, at.y - 4., color);
            }
        }
        let pages = names.len().div_ceil(SLOTS).max(1);
        if names.is_empty() {
            b.center("No emotes", center.x, center.y - 4., [0.75; 3]);
        } else if pages > 1 {
            b.center(
                &format!("{}/{pages}", page + 1),
                center.x,
                center.y - 4.,
                [0.75; 3],
            );
        }
        let pointer = center + self.pointer;
        b.solid([pointer.x - 1., pointer.y - 1., 3., 3.], [1.; 3]);
    }
}

#[cfg(test)]
mod tests;
