//! The emote wheel's key and the local player's emote: starting it, the camera that shows it
//! and what ends it.

use super::*;

/// How far the player may drift (settling on a slab, say) before a clip counts it as moving.
const MOVED: f64 = 0.05;

impl App {
    /// Whether the emote wheel's key holds the wheel open: in the game, with nothing over it.
    pub(super) fn emote_wheel_held(&self) -> bool {
        self.captured
            && self.gui.screen == gui::Screen::Game
            && !self.options.entity_preview
            && self
                .keys
                .contains(&self.gui.options.bindings[settings::EMOTE_BINDING])
    }

    /// Letting go of the wheel's key (or clicking) plays the emote under the pointer.
    pub(super) fn release_emote_wheel(&mut self) {
        if !self.emote_wheel.open {
            return;
        }
        self.emote_wheel.close();
        if let Some(index) = self.emote_wheel.selected(self.emotes.clips.len()) {
            let clip = self.emotes.clips[index].clone();
            self.play_emote(clip);
        }
    }

    /// Starts `clip` on the local player, turning a first-person view to face it.
    pub(super) fn play_emote(&mut self, clip: Arc<emote::Clip>) {
        let now = Instant::now();
        if self.sneaking() || self.remote.as_ref().is_some_and(|s| s.health <= 0) {
            return;
        }
        let Some(local) = self.local_entities.tracked.get_mut(&0) else {
            return;
        };
        if !matches!(local.kind, entities::Kind::Player(_))
            || local.riding.is_some()
            || local.sleeping.is_some()
        {
            return;
        }
        local.emote = Some(emote::Playing::new(clip, now));
        self.emote_anchor = self.player.feet;
        if self.perspective == camera::Perspective::FirstPerson {
            self.emote_view = Some(self.perspective);
            self.perspective = camera::Perspective::Front;
        }
    }

    /// Each frame: opens and shuts the wheel with its key, ends the emote when the player does
    /// something else, and gives the view back once it is over.
    pub(super) fn update_emote(&mut self, now: Instant) {
        let held = self.emote_wheel_held();
        if held && !self.emote_wheel.open {
            self.emote_wheel.open();
        } else if !held && self.emote_wheel.open {
            // A screen opened or the window lost the mouse: the wheel shuts and plays nothing.
            self.emote_wheel.close();
        }
        let interrupted = self.sneaking() || (self.captured && (self.attacking || self.using_item));
        let moved = self.player.feet.distance_squared(self.emote_anchor) > MOVED * MOVED;
        let playing = self
            .local_entities
            .tracked
            .get_mut(&0)
            .is_some_and(|local| {
                let busy = local.riding.is_some() || local.sleeping.is_some() || local.hurt(now);
                let Some(playing) = &mut local.emote else {
                    return false;
                };
                if interrupted || busy || (moved && playing.clip.cancel_on_move) {
                    playing.stop(now);
                }
                if playing.finished(now) {
                    local.emote = None;
                }
                local.emote.is_some()
            });
        if !playing && let Some(view) = self.emote_view.take() {
            // F5 during the emote keeps the view the player chose.
            if self.perspective == camera::Perspective::Front {
                self.perspective = view;
            }
        }
    }

    /// The wheel over the HUD, while it is open.
    pub(super) fn emote_wheel_mesh(&self, size: (u32, u32)) -> Option<Mesh> {
        if !self.emote_wheel.open {
            return None;
        }
        let (scale, gui) = hud::gui_size(size);
        let mut b = hud::Builder {
            mesh: Mesh::default(),
            scale,
            glyph_widths: &self.atlas.ui.glyph_widths,
        };
        let names: Vec<&str> = self
            .emotes
            .clips
            .iter()
            .map(|clip| clip.name.as_str())
            .collect();
        self.emote_wheel.build(&mut b, gui, &names);
        Some(b.mesh)
    }
}
