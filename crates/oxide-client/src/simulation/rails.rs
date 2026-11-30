//! Beta rails: track that bends and slopes to join the rails around it (RailLogic), powered rails
//! carrying power along up to eight rails, and detector rails pressed by minecarts.
use crate::{
    block,
    block_update::{Blocks, Level},
    geometry::BoundingBox,
};
use glam::{DVec3, IVec3};

/// BlockRail.isRailBlock.
pub(crate) fn rail(id: u8) -> bool {
    matches!(id, block::RAIL | block::POWERED_RAIL | block::DETECTOR_RAIL)
}

/// The two places a rail of `shape` joins (RailLogic.setConnections).
fn joins(p: IVec3, shape: u8) -> Vec<IVec3> {
    let pairs: [[[i32; 3]; 2]; 10] = [
        [[0, 0, -1], [0, 0, 1]],
        [[-1, 0, 0], [1, 0, 0]],
        [[-1, 0, 0], [1, 1, 0]],
        [[-1, 1, 0], [1, 0, 0]],
        [[0, 1, -1], [0, 0, 1]],
        [[0, 0, -1], [0, 1, 1]],
        [[1, 0, 0], [0, 0, 1]],
        [[-1, 0, 0], [0, 0, 1]],
        [[-1, 0, 0], [0, 0, -1]],
        [[1, 0, 0], [0, 0, -1]],
    ];
    pairs.get(usize::from(shape)).map_or_else(Vec::new, |pair| {
        pair.iter().map(|&o| p + IVec3::from_array(o)).collect()
    })
}

/// A RailLogic: a rail, whether it's a kind that can't bend, and the places it joins.
struct Track {
    p: IVec3,
    straight: bool,
    joins: Vec<IVec3>,
}

impl Track {
    /// isConnectedTo: whether one of its joins is above or below `other`.
    fn joined(&self, other: IVec3) -> bool {
        self.joins.iter().any(|j| j.x == other.x && j.z == other.z)
    }

    /// handleKeyPress: whether it can take `other` on.
    fn takes(&self, other: IVec3) -> bool {
        self.joined(other) || self.joins.len() != 2
    }
}

impl<L: Level> Blocks<'_, L> {
    fn rail_at(&mut self, p: IVec3) -> bool {
        rail(self.id(p))
    }

    fn track(&mut self, p: IVec3) -> Track {
        let straight = self.id(p) != block::RAIL;
        let mut shape = self.meta(p);
        if straight {
            shape &= !8;
        }
        Track {
            p,
            straight,
            joins: joins(p, shape),
        }
    }

    /// RailLogic.getMinecartTrackLogic: a rail there, a block up or a block down.
    fn track_near(&mut self, p: IVec3) -> Option<Track> {
        [p, p + IVec3::Y, p - IVec3::Y]
            .into_iter()
            .find(|&q| self.rail_at(q))
            .map(|q| self.track(q))
    }

    /// RailLogic.func_785_b: only the joins that join back, moved to where those rails are.
    fn refresh(&mut self, track: &mut Track) {
        let mut kept = Vec::new();
        for j in std::mem::take(&mut track.joins) {
            if let Some(other) = self.track_near(j)
                && other.joined(track.p)
            {
                kept.push(other.p);
            }
        }
        track.joins = kept;
    }

    /// RailLogic.getAdjacentTracks.
    fn adjacent_tracks(&mut self, p: IVec3) -> usize {
        crate::block_update::SIDES
            .iter()
            .filter(|&&s| {
                let q = p + s;
                self.rail_at(q) || self.rail_at(q + IVec3::Y) || self.rail_at(q - IVec3::Y)
            })
            .count()
    }

    /// The shape a rail takes joining to the sides it was given, sloping up to rails a block up
    /// that way.
    fn slope(&mut self, p: IVec3, mut shape: i32) -> i32 {
        if shape == 0 {
            if self.rail_at(p + IVec3::new(0, 1, -1)) {
                shape = 4;
            }
            if self.rail_at(p + IVec3::new(0, 1, 1)) {
                shape = 5;
            }
        }
        if shape == 1 {
            if self.rail_at(p + IVec3::new(1, 1, 0)) {
                shape = 2;
            }
            if self.rail_at(p + IVec3::new(-1, 1, 0)) {
                shape = 3;
            }
        }
        shape.max(0)
    }

    /// The metadata for `shape`, a powered rail keeping its power bit.
    fn with_power(&mut self, track: &Track, shape: i32) -> u8 {
        let shape = shape as u8;
        if track.straight {
            self.meta(track.p) & 8 | shape
        } else {
            shape
        }
    }

    /// RailLogic.func_788_d: `track` takes on `other` and turns to face it.
    fn turn_to(&mut self, track: &mut Track, other: IVec3) {
        track.joins.push(other);
        let p = track.p;
        let north = track.joined(p - IVec3::Z);
        let south = track.joined(p + IVec3::Z);
        let west = track.joined(p - IVec3::X);
        let east = track.joined(p + IVec3::X);
        let mut shape = -1;
        if north || south {
            shape = 0;
        }
        if west || east {
            shape = 1;
        }
        if !track.straight {
            if south && east && !north && !west {
                shape = 6;
            }
            if south && west && !north && !east {
                shape = 7;
            }
            if north && west && !south && !east {
                shape = 8;
            }
            if north && east && !south && !west {
                shape = 9;
            }
        }
        let shape = self.slope(p, shape);
        let meta = self.with_power(track, shape);
        self.set_meta_notify(p, meta);
    }

    /// RailLogic.func_786_c: whether the rail near `p` would join this one.
    fn would_join(&mut self, p: IVec3, this: IVec3) -> bool {
        let Some(mut other) = self.track_near(p) else {
            return false;
        };
        self.refresh(&mut other);
        other.takes(this)
    }

    /// RailLogic.func_792_a: the rail turns to join the rails around it, preferring bends a way
    /// that depends on whether it's powered, and those rails turn to join it.
    pub(crate) fn shape_rail(&mut self, p: IVec3, force: bool) {
        let powered = self.indirectly_powered(p);
        let mut track = self.track(p);
        let north = self.would_join(p - IVec3::Z, p);
        let south = self.would_join(p + IVec3::Z, p);
        let west = self.would_join(p - IVec3::X, p);
        let east = self.would_join(p + IVec3::X, p);
        let mut shape = -1;
        if (north || south) && !west && !east {
            shape = 0;
        }
        if (west || east) && !north && !south {
            shape = 1;
        }
        if !track.straight {
            if south && east && !north && !west {
                shape = 6;
            }
            if south && west && !north && !east {
                shape = 7;
            }
            if north && west && !south && !east {
                shape = 8;
            }
            if north && east && !south && !west {
                shape = 9;
            }
        }
        if shape == -1 {
            if north || south {
                shape = 0;
            }
            if west || east {
                shape = 1;
            }
            if !track.straight {
                let bends: [(bool, i32); 4] = if powered {
                    [
                        (south && east, 6),
                        (west && south, 7),
                        (east && north, 9),
                        (north && west, 8),
                    ]
                } else {
                    [
                        (north && west, 8),
                        (east && north, 9),
                        (west && south, 7),
                        (south && east, 6),
                    ]
                };
                for (yes, bend) in bends {
                    if yes {
                        shape = bend;
                    }
                }
            }
        }
        let shape = self.slope(p, shape);
        track.joins = joins(p, shape as u8);
        let meta = self.with_power(&track, shape);
        if force || self.meta(p) != meta {
            self.set_meta_notify(p, meta);
            for j in track.joins.clone() {
                if let Some(mut other) = self.track_near(j) {
                    self.refresh(&mut other);
                    if other.takes(p) {
                        self.turn_to(&mut other, p);
                    }
                }
            }
        }
    }

    /// BlockRail.onNeighborBlockChange past the support check: a powered rail takes power from
    /// beside it or from powered rails it joins; a plain rail where three meet reshapes when
    /// power changes next to it.
    pub(crate) fn rail_changed(&mut self, p: IVec3, id: u8, from: u8) {
        if id == block::POWERED_RAIL {
            let meta = self.meta(p);
            let shape = meta & 7;
            let powered = self.indirectly_powered(p)
                || self.indirectly_powered(p + IVec3::Y)
                || self.powered_along(p, meta, true, 0)
                || self.powered_along(p, meta, false, 0);
            let changed = if powered && meta & 8 == 0 {
                self.set_meta_notify(p, shape | 8);
                true
            } else if !powered && meta & 8 != 0 {
                self.set_meta_notify(p, shape);
                true
            } else {
                false
            };
            if changed {
                self.notify_neighbours(p - IVec3::Y, id);
                if (2..=5).contains(&shape) {
                    self.notify_neighbours(p + IVec3::Y, id);
                }
            }
        } else if id == block::RAIL
            && from != block::AIR
            && self.can_provide_power(from)
            && self.adjacent_tracks(p) == 3
        {
            self.shape_rail(p, false);
        }
    }

    /// BlockRail.func_27044_a: whether a powered rail further along, one way, holds power of
    /// its own, up to eight rails off.
    fn powered_along(&mut self, mut p: IVec3, meta: u8, forward: bool, depth: i32) -> bool {
        if depth >= 8 {
            return false;
        }
        let mut axis = meta & 7;
        let mut flat = true;
        let step = |forward: bool| if forward { 1 } else { -1 };
        match axis {
            0 => p.z += step(forward),
            1 => p.x -= step(forward),
            2 => {
                if forward {
                    p.x -= 1;
                } else {
                    p += IVec3::new(1, 1, 0);
                    flat = false;
                }
                axis = 1;
            }
            3 => {
                if forward {
                    p += IVec3::new(-1, 1, 0);
                    flat = false;
                } else {
                    p.x += 1;
                }
                axis = 1;
            }
            4 => {
                if forward {
                    p.z += 1;
                } else {
                    p += IVec3::new(0, 1, -1);
                    flat = false;
                }
                axis = 0;
            }
            5 => {
                if forward {
                    p += IVec3::new(0, 1, 1);
                    flat = false;
                } else {
                    p.z -= 1;
                }
                axis = 0;
            }
            _ => {}
        }
        self.powered_rail_at(p, forward, depth, axis)
            || flat && self.powered_rail_at(p - IVec3::Y, forward, depth, axis)
    }

    /// BlockRail.func_27043_a: a powered rail on the same line that is on, powered itself or by
    /// rails further along.
    fn powered_rail_at(&mut self, p: IVec3, forward: bool, depth: i32, axis: u8) -> bool {
        if self.id(p) != block::POWERED_RAIL {
            return false;
        }
        let meta = self.meta(p);
        let shape = meta & 7;
        if axis == 1 && matches!(shape, 0 | 4 | 5) || axis == 0 && matches!(shape, 1..=3) {
            return false;
        }
        if meta & 8 == 0 {
            return false;
        }
        if self.indirectly_powered(p) || self.indirectly_powered(p + IVec3::Y) {
            return true;
        }
        self.powered_along(p, meta, forward, depth + 1)
    }

    /// BlockDetectorRail.setStateIfMinecartInteractsWithRail: on while a minecart is on it,
    /// checked again every 20 ticks.
    pub(crate) fn detector_check(&mut self, p: IVec3) {
        let meta = self.meta(p);
        let was = meta & 8 != 0;
        let inset = 2_f32 / 16.;
        let bb = BoundingBox {
            min: DVec3::new(
                f64::from(p.x as f32 + inset),
                f64::from(p.y),
                f64::from(p.z as f32 + inset),
            ),
            max: DVec3::new(
                f64::from((p.x + 1) as f32 - inset),
                f64::from(p.y) + 0.25,
                f64::from((p.z + 1) as f32 - inset),
            ),
        };
        let pressed = self.level.minecart_in(bb);
        if pressed != was {
            self.set_meta_notify(p, if pressed { meta | 8 } else { meta & 7 });
            self.notify_neighbours(p, block::DETECTOR_RAIL);
            self.notify_neighbours(p - IVec3::Y, block::DETECTOR_RAIL);
        }
        if pressed {
            self.schedule_in(p, block::DETECTOR_RAIL, 20);
        }
    }
}
