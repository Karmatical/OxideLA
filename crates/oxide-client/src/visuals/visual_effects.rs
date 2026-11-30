//! Render/GuiIngame/EntityPickupFX transforms from the RetroMCP Beta reference.
use crate::{mesh::Mesh, object_mesh};
use glam::{DVec3, Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct WaterEntry {
    pub position: DVec3,
    pub velocity: DVec3,
    pub width: f32,
}

pub fn pickup_position(source: DVec3, collector: DVec3, age_ticks: f32) -> DVec3 {
    let progress = age_ticks / 3.;
    source.lerp(collector - DVec3::Y * 0.5, f64::from(progress * progress))
}

pub fn hotbar_scale(remaining_ticks: f32) -> [f32; 2] {
    let factor = 1. + remaining_ticks.max(0.) / 5.;
    [1. / factor, (factor + 1.) / 2.]
}

pub fn entity_fire(mesh: &mut Mesh, feet: Vec3, width: f32, height: f32, view: Vec3) {
    let scale = width * 1.4;
    if scale <= 0. {
        return;
    }
    let mut right = Vec3::Y.cross(Vec3::new(view.x, 0., view.z).normalize_or_zero());
    if right.length_squared() < 0.5 {
        right = Vec3::X;
    }
    let back = right.cross(Vec3::Y);
    let mut remaining = height / scale;
    let mut half_width = 0.5;
    let mut bottom = 0.;
    let mut depth = -0.3 + (remaining as i32) as f32 * 0.02;
    let mut layer = 0;
    while remaining > 0. {
        let point = |x: f32, y: f32| feet + (right * x + Vec3::Y * y + back * depth) * scale;
        let mut u = [0., 15.99 / 16.];
        if layer / 2 % 2 == 0 {
            u.swap(0, 1);
        }
        object_mesh::quad(
            mesh,
            [
                point(half_width, bottom),
                point(-half_width, bottom),
                point(-half_width, bottom + 1.4),
                point(half_width, bottom + 1.4),
            ],
            [
                [u[1], 15.99 / 16.],
                [u[0], 15.99 / 16.],
                [u[0], 0.],
                [u[1], 0.],
            ],
            11.,
            31 + (layer % 2) * 16,
            [1.; 3],
            1.,
        );
        remaining -= 0.45;
        bottom += 0.45;
        half_width *= 0.9;
        depth += 0.03;
        layer += 1;
    }
}

pub fn first_person_fire(mesh: &mut Mesh) {
    for side in 0..2 {
        let sign = (side * 2 - 1) as f32;
        let transform = Mat4::from_translation(Vec3::new(-sign * 0.24, -0.3, 0.))
            * Mat4::from_rotation_y((sign * 10.).to_radians());
        let points = [
            [-0.5, -0.5, -0.5],
            [0.5, -0.5, -0.5],
            [0.5, 0.5, -0.5],
            [-0.5, 0.5, -0.5],
        ]
        .map(|p| transform.transform_point3(Vec3::from_array(p)));
        object_mesh::quad(
            mesh,
            points,
            [
                [15.99 / 16., 15.99 / 16.],
                [0., 15.99 / 16.],
                [0., 0.],
                [15.99 / 16., 0.],
            ],
            36.,
            31 + side as u32 * 16,
            [1.; 3],
            0.9,
        );
    }
}

#[cfg(test)]
mod tests;
