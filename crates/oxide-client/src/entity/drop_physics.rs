//! Beta EntityItem / EntityFallingSand visual simulation, at 20 Hz.
use crate::{geometry::BoundingBox, terrain::Terrain};
use glam::DVec3;

#[derive(Default)]
pub struct Motion {
    pub velocity: DVec3,
    pub grounded: bool,
    pub landed: bool,
    /// Entity.isInWeb: BlockWeb slows the next move.
    pub in_web: bool,
    random: u64,
}

/// What the move ran into: cactus cells (BlockCactus hurts by one each), and the pitch of
/// the fizz when lava threw an item up.
#[derive(Default)]
pub struct Contact {
    pub cactus: u32,
    pub fizz: Option<f32>,
}

pub fn bounds(position: DVec3, sand: bool) -> BoundingBox {
    let half = if sand { 0.98_f32 as f64 / 2. } else { 0.125 };
    BoundingBox {
        min: position - DVec3::splat(half),
        max: position + DVec3::splat(half),
    }
}

impl Motion {
    pub fn seeded(seed: u64) -> Self {
        Self {
            random: (seed ^ 0x5deece66d) & ((1 << 48) - 1),
            ..Default::default()
        }
    }
    pub fn random(&mut self) -> f32 {
        self.random = (self.random.wrapping_mul(0x5deece66d).wrapping_add(11)) & ((1 << 48) - 1);
        (self.random >> 24) as f32 / (1 << 24) as f32
    }
    #[cfg(test)]
    pub fn tick(&mut self, position: &mut DVec3, terrain: &Terrain, sand: bool) -> Contact {
        self.tick_among(position, terrain, sand, &[])
    }
    /// `tick` with boxes other than blocks that stop it too: boats'
    /// (World.getCollidingBoundingBoxes counts Entity.getBoundingBox).
    pub fn tick_among(
        &mut self,
        position: &mut DVec3,
        terrain: &Terrain,
        sand: bool,
        solid: &[BoundingBox],
    ) -> Contact {
        let mut contact = Contact::default();
        if self.landed {
            return contact;
        }
        let bb = bounds(*position, sand);
        if !terrain.area_loaded(bb.min, bb.max) {
            return contact;
        }
        if !sand {
            self.velocity += crate::movement_environment::water_current_box(terrain, bb).1;
        }
        self.velocity.y -= 0.04_f32 as f64;
        if !sand {
            let cell = position.floor().as_ivec3();
            if matches!(terrain.block(cell), 10 | 11) {
                self.velocity.y = 0.2_f32 as f64;
                self.velocity.x = f64::from((self.random() - self.random()) * 0.2);
                self.velocity.z = f64::from((self.random() - self.random()) * 0.2);
                contact.fizz = Some(2. + self.random() * 0.4);
            }
            // EntityItem.pushOutOfBlocks: World.isBlockNormalCube.
            let solid = |p| crate::block_update::normal(terrain.block(p));
            if solid(cell) {
                let fraction = *position - cell.as_dvec3();
                let sides = [
                    (glam::IVec3::NEG_X, fraction.x),
                    (glam::IVec3::X, 1. - fraction.x),
                    (glam::IVec3::NEG_Y, fraction.y),
                    (glam::IVec3::Y, 1. - fraction.y),
                    (glam::IVec3::NEG_Z, fraction.z),
                    (glam::IVec3::Z, 1. - fraction.z),
                ];
                let mut nearest = None;
                let mut distance = 9999.;
                for (side, d) in sides {
                    if !solid(cell + side) && d < distance {
                        nearest = Some(side);
                        distance = d;
                    }
                }
                let speed = self.random() * 0.2 + 0.1;
                if let Some(side) = nearest {
                    for axis in 0..3 {
                        if side[axis] != 0 {
                            self.velocity[axis] = f64::from(speed) * f64::from(side[axis]);
                        }
                    }
                }
            }
        }
        // Entity.moveEntity: a web caught last move slows this one and stops the motion.
        let mut delta = self.velocity;
        if self.in_web {
            self.in_web = false;
            delta *= DVec3::new(0.25, f64::from(0.05_f32), 0.25);
            self.velocity = DVec3::ZERO;
        }
        let swept = bb.expand(delta);
        let mut boxes = Vec::new();
        let min = swept.min.floor().as_ivec3() - glam::IVec3::ONE;
        let max = swept.max.floor().as_ivec3() + glam::IVec3::ONE;
        for x in min.x..=max.x {
            for y in min.y.max(0)..=max.y.min(127) {
                for z in min.z..=max.z {
                    let p = glam::IVec3::new(x, y, z);
                    boxes.extend(terrain.collision(p));
                }
            }
        }
        boxes.extend(solid.iter().copied().filter(|b| b.intersects(swept)));
        let (_, moved) = crate::player::clip(bb, delta, &boxes);
        self.grounded = moved.y != delta.y && delta.y < 0.;
        *position += moved;
        for axis in 0..3 {
            if moved[axis] != delta[axis] {
                self.velocity[axis] = 0.;
            }
        }
        // Entity.moveEntity's Block.onEntityCollidedWithBlock for the cells the box overlaps.
        let inside = bounds(*position, sand).inflate(DVec3::splat(-0.001));
        for p in crate::movement_environment::blocks(inside) {
            match terrain.block(p) {
                crate::block::COBWEB => self.in_web = true,
                // BlockSoulSand.
                88 => {
                    self.velocity.x *= 0.4;
                    self.velocity.z *= 0.4;
                }
                crate::block::CACTUS => contact.cactus += 1,
                _ => {}
            }
        }
        let drag = if !sand && self.grounded {
            let below = glam::IVec3::new(
                position.x.floor() as i32,
                (position.y - 0.125).floor() as i32 - 1,
                position.z.floor() as i32,
            );
            f64::from(
                if terrain.block(below) == 79 {
                    0.98_f32
                } else {
                    0.6_f32
                } * 0.98_f32,
            )
        } else {
            0.98_f32 as f64
        };
        self.velocity.x *= drag;
        self.velocity.z *= drag;
        self.velocity.y *= 0.98_f32 as f64;
        if self.grounded {
            self.velocity.y *= -0.5;
            if sand {
                self.velocity.x *= 0.7_f32 as f64;
                self.velocity.z *= 0.7_f32 as f64;
                self.landed = true;
            }
        }
        contact
    }
}

#[cfg(test)]
mod tests;
