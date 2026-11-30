//! Multiplayer spawners default to Pig, delay 20, and activate within 16 blocks.
use crate::{mesh::Mesh, terrain::Terrain};
use glam::{DVec3, IVec3, Mat4, Vec3};
pub fn nearby(terrain: &Terrain, viewer: DVec3) -> Vec<IVec3> {
    within(terrain, viewer, 16.)
}
fn within(terrain: &Terrain, viewer: DVec3, radius: f64) -> Vec<IVec3> {
    let mut result = Vec::new();
    let center = viewer.floor().as_ivec3();
    for (&(cx, cz), chunk) in &terrain.chunks {
        if (cx * 16 + 8 - center.x).abs() as f64 > radius + 16.
            || (cz * 16 + 8 - center.z).abs() as f64 > radius + 16.
        {
            continue;
        }
        for &local in &chunk.spawners {
            let pos = local + IVec3::new(cx * 16, 0, cz * 16);
            if (pos.as_dvec3() + DVec3::splat(0.5)).distance_squared(viewer) < radius * radius {
                result.push(pos);
            }
        }
    }
    result
}
pub fn append(mesh: &mut Mesh, terrain: &Terrain, now: web_time::Instant, origin: DVec3) {
    let positions = within(terrain, origin, 64.);
    if positions.is_empty() {
        return;
    }
    static PIG: std::sync::OnceLock<Mesh> = std::sync::OnceLock::new();
    let pig = PIG.get_or_init(|| {
        let mut entities = crate::entities::Entities::default();
        let _ = entities.apply(
            crate::entities::Update::Spawn {
                id: 1,
                kind: crate::entities::Kind::Mob(90),
                position: DVec3::ZERO,
                yaw: 0.,
                pitch: 0.,
                metadata: Default::default(),
            },
            now,
        );
        crate::entity_mesh::build_world_appearance(
            &entities,
            now,
            0.,
            None,
            DVec3::ZERO,
            Vec3::NEG_Z,
            None,
        )
    });
    // TileEntityMobSpawnerRenderer: 1000/(delay+200) degrees per tick.
    static START: std::sync::OnceLock<web_time::Instant> = std::sync::OnceLock::new();
    let ticks = now
        .saturating_duration_since(*START.get_or_init(|| now))
        .as_secs_f32()
        * 20.;
    for pos in positions {
        let transform =
            Mat4::from_translation((pos.as_dvec3() + DVec3::new(0.5, 0.4, 0.5) - origin).as_vec3())
                * Mat4::from_rotation_y((ticks * 10000. / 220.).to_radians())
                * Mat4::from_rotation_x((-30_f32).to_radians())
                * Mat4::from_translation(Vec3::new(0., -0.4, 0.))
                * Mat4::from_scale(Vec3::splat(0.4375));
        let mut model = pig.clone();
        for v in &mut model.vertices {
            v.position = transform
                .transform_point3(Vec3::from_array(v.position))
                .to_array();
        }
        mesh.append(model);
    }
}
#[cfg(test)]
mod tests;
