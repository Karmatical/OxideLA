//! Client flight for EntityArrow, EntityEgg and EntitySnowball, at 20 Hz.
use crate::{targeting, terrain::Terrain};
use glam::{DVec3, IVec3};

#[derive(Clone, Default)]
pub struct Motion {
    pub velocity: DVec3,
    pub hidden: bool,
    embedded: Option<(IVec3, (u8, u8))>,
    age: u16,
    active: bool,
}
impl Motion {
    pub fn set_velocity(&mut self, velocity: DVec3) {
        self.velocity = velocity;
        self.active = velocity.length_squared() > 0.;
    }
    pub fn correct(&mut self) {
        self.embedded = None;
        self.hidden = false;
    }
    pub fn tick(&mut self, position: &mut DVec3, kind: u8, terrain: &Terrain) {
        if !self.active || self.hidden {
            return;
        }
        if let Some((cell, state)) = self.embedded {
            if terrain.block_state(cell) == state {
                return;
            }
            self.embedded = None;
            self.velocity *= 0.2;
        }
        self.age = self.age.saturating_add(1);
        if self.age >= 1200 {
            self.hidden = true;
            return;
        }
        let speed = self.velocity.length();
        if speed < 1e-10 {
            return;
        }
        let direction = self.velocity / speed;
        let end = *position + self.velocity;
        let lo = position.min(end).floor().as_ivec3();
        let hi = position.max(end).floor().as_ivec3();
        let mut hit = None;
        let mut nearest = speed;
        for x in lo.x..=hi.x {
            for y in lo.y.max(0)..=hi.y.min(127) {
                for z in lo.z..=hi.z {
                    let cell = IVec3::new(x, y, z);
                    let (id, meta) = terrain.block_state(cell);
                    if matches!(id, 0 | 8..=11) {
                        continue;
                    }
                    if let Some(bounds) = crate::shapes::selection(cell, id, meta)
                        && let Some((distance, _)) =
                            targeting::ray_box(*position, direction, bounds, speed)
                        && distance <= nearest
                    {
                        nearest = distance;
                        hit = Some((cell, (id, meta)));
                    }
                }
            }
        }
        if let Some(hit) = hit {
            if kind == 60 {
                *position += direction * (nearest - f64::from(0.05_f32)).max(0.);
                self.embedded = Some(hit);
            } else {
                self.hidden = true;
            }
            return;
        }
        *position = end;
        let wet = matches!(terrain.block(position.floor().as_ivec3()), 8 | 9);
        self.velocity *= f64::from(if wet { 0.8_f32 } else { 0.99_f32 });
        self.velocity.y -= f64::from(0.03_f32);
    }
}
