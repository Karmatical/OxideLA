//! RenderPlayer sleep transform and EntityPlayer bed offsets.
use crate::{entities::Entity, terrain::Terrain};
use glam::{DVec3, IVec3, Quat, Vec3};

/// Entity.updateRidden's entityRiderYawDelta and entityRiderPitchDelta for the player: the
/// mount's turns pile up, and each tick the rider's view takes half of what's left, at most
/// 10 degrees.
#[derive(Default)]
pub struct RiderTurn {
    mount: Option<i32>,
    last: (f32, f32),
    delta: (f64, f64),
    accumulator: f64,
}

impl RiderTurn {
    /// Follows mount `id` at `yaw` and `pitch` (degrees) for `seconds`; returns the degrees of
    /// yaw and pitch to add to the rider's view. A new mount starts from nothing, as
    /// Entity.mountEntity does.
    pub fn advance(&mut self, id: i32, yaw: f32, pitch: f32, seconds: f64) -> (f32, f32) {
        if self.mount != Some(id) {
            *self = Self {
                mount: Some(id),
                last: (yaw, pitch),
                ..Self::default()
            };
            return (0., 0.);
        }
        self.delta.0 += f64::from(yaw - self.last.0);
        self.delta.1 += f64::from(pitch - self.last.1);
        self.last = (yaw, pitch);
        self.accumulator += seconds.clamp(0., 0.25);
        let mut turn = (0_f32, 0_f32);
        while self.accumulator >= 0.05 {
            self.accumulator -= 0.05;
            let wrap = |d: f64| (d + 180.).rem_euclid(360.) - 180.;
            self.delta = (wrap(self.delta.0), wrap(self.delta.1));
            let half = (
                (self.delta.0 * 0.5).clamp(-10., 10.),
                (self.delta.1 * 0.5).clamp(-10., 10.),
            );
            self.delta.0 -= half.0;
            self.delta.1 -= half.1;
            turn.0 += half.0 as f32;
            turn.1 += half.1 as f32;
        }
        turn
    }

    /// Off a mount.
    pub fn clear(&mut self) {
        self.mount = None;
    }
}

pub fn bed_position(terrain: &Terrain, bed: IVec3) -> DVec3 {
    let facing = terrain.block_state(bed).1 & 3;
    let [x, z] = match facing {
        0 => [0.5, 0.9],
        1 => [0.1, 0.5],
        2 => [0.5, 0.1],
        _ => [0.9, 0.5],
    };
    bed.as_dvec3() + DVec3::new(x, 15. / 16., z)
}
pub fn rider_feet(vehicle: &Entity, now: web_time::Instant) -> DVec3 {
    let (mut pos, yaw) = vehicle.transform(now);
    pos.y += match vehicle.kind {
        crate::entities::Kind::Object { kind: 1 | 10..=12 } => -f64::from(0.3_f32) - 0.5,
        _ => {
            crate::targeting::entity_bounds(&vehicle.kind, vehicle.byte(16), pos)
                .map_or(0.9, |b| b.size().y)
                * 0.75
                - 0.5
        }
    };
    if matches!(vehicle.kind, crate::entities::Kind::Object { kind: 1 }) {
        pos += DVec3::new(f64::from(yaw).cos() * 0.4, 0., f64::from(yaw).sin() * 0.4);
    }
    pos
}
pub fn frame(
    entity: &Entity,
    terrain: Option<&Terrain>,
    now: web_time::Instant,
    origin: DVec3,
) -> (Vec3, Quat) {
    if !entity.dying()
        && let Some(bed) = entity.sleeping
        && let Some(terrain) = terrain
    {
        let direction = terrain.block_state(bed).1 & 3;
        let angle = [90_f32, 0., 270., 180.][usize::from(direction)].to_radians();
        let offset = [
            Vec3::new(0., 0., -1.8),
            Vec3::new(1.8, 0., 0.),
            Vec3::new(0., 0., 1.8),
            Vec3::new(-1.8, 0., 0.),
        ][usize::from(direction)];
        return (
            (bed_position(terrain, bed) - origin - DVec3::Y * f64::from(0.2_f32)).as_vec3()
                + offset,
            Quat::from_rotation_y(angle)
                * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
                * Quat::from_rotation_y(270_f32.to_radians()),
        );
    }
    let mut feet = (entity.transform(now).0 - origin).as_vec3();
    // RenderPlayer.renderPlayer: another player's sneak is drawn an eighth lower.
    if entity.sneaking_other() {
        feet.y -= 0.125;
    }
    (
        feet,
        Quat::from_rotation_y(std::f32::consts::PI - entity.model_angles(now).body_yaw)
            * Quat::from_rotation_z(entity.death_rotation(now)),
    )
}

#[cfg(test)]
mod tests;
