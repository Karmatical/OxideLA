//! ModelRenderer.addBox/TexturedQuad geometry, independent of terrain quad order.
//! Coordinates retain Java's downward Y until the caller applies its model basis.
use glam::Vec3;

pub struct Face {
    pub corners: [Vec3; 4],
    pub uv: [[f32; 2]; 4],
    pub rect: [u8; 4],
}

pub fn cuboid(min: Vec3, size: Vec3, texture: [u8; 2], inflation: f32, mirror: bool) -> [Face; 6] {
    cuboid_transformed(min, size, texture, inflation, mirror, |corner| corner)
}

pub fn cuboid_transformed(
    min: Vec3,
    size: Vec3,
    texture: [u8; 2],
    inflation: f32,
    mirror: bool,
    transform: impl Fn(Vec3) -> Vec3,
) -> [Face; 6] {
    let [w, h, d] = size.to_array().map(|v| v as u8);
    let [u, v] = texture;
    let rectangles = [
        [u + d + w, v + d, d, h],
        [u, v + d, d, h],
        [u + d, v, w, d],
        [u + d + w, v, w, d],
        [u + d, v + d, w, h],
        [u + d + w + d, v + d, w, h],
    ];
    // Original ModelRenderer vertex numbering and face order (+X,-X,-Y,+Y,-Z,+Z).
    let corners = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [1., 1., 1.],
        [0., 1., 1.],
    ]
    .map(|c| {
        let mut c = Vec3::from_array(c);
        if mirror {
            c.x = 1. - c.x;
        }
        transform(min - Vec3::splat(inflation) + c * (size + Vec3::splat(inflation * 2.)))
    });
    let indices = [
        [5, 1, 2, 6],
        [0, 4, 7, 3],
        [5, 4, 0, 1],
        [2, 3, 7, 6],
        [1, 0, 3, 2],
        [4, 5, 6, 7],
    ];
    std::array::from_fn(|face| {
        let rect = rectangles[face];
        // TexturedQuad insets each rectangle by 0.1 base-skin pixels.
        let iu = 0.1 / f32::from(rect[2]);
        let iv = 0.1 / f32::from(rect[3]);
        let mut quad = Face {
            corners: indices[face].map(|i| corners[i]),
            uv: [[1. - iu, iv], [iu, iv], [iu, 1. - iv], [1. - iu, 1. - iv]],
            rect,
        };
        if mirror {
            quad.corners.reverse();
            quad.uv.reverse();
        }
        quad
    })
}

/// RenderLiving's model basis: X and Y are reversed, Z is retained.
pub fn living_basis(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, -p.y, p.z)
}

#[cfg(test)]
mod tests;
