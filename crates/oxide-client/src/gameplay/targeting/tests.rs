use super::*;
use crate::{block, chunk::Chunk};
use std::sync::Arc;
#[test]
fn slab_reach_face_and_occlusion() {
    let mut t = Terrain::empty();
    t.chunks.insert((-1, 0), Chunk::new());
    t.chunks.insert((0, 0), Chunk::new());
    Arc::make_mut(t.chunks.get_mut(&(-1, 0)).unwrap()).set_block(
        IVec3::new(-1, 0, 0),
        block::SLAB,
        0,
    );
    t.set_remote_block(IVec3::new(2, 0, 0), block::STONE, 0);
    let o = DVec3::new(-3., 0.75, 0.5);
    assert!(pick(&t, None, o, DVec3::X, Instant::now()).is_none());
    let Some(Target::Block(h)) = pick(&t, None, o - DVec3::Y * 0.5, DVec3::X, Instant::now())
    else {
        panic!()
    };
    assert_eq!(h.pos.x, -1);
    assert_eq!(h.face, 4);
    assert_eq!(h.bounds.max.y, 0.5);
    assert!(pick(&t, None, o, DVec3::ZERO, Instant::now()).is_none());
}
#[test]
fn parallel_and_inside_rays_are_finite() {
    for (direction, face) in [
        (DVec3::X, 5),
        (DVec3::NEG_X, 4),
        (DVec3::Y, 1),
        (DVec3::NEG_Y, 0),
        (DVec3::Z, 3),
        (DVec3::NEG_Z, 2),
    ] {
        assert_eq!(
            ray_box(DVec3::splat(0.5), direction, BoundingBox::CUBE, 3.),
            Some((0.5, face))
        );
    }
    assert_eq!(
        ray_box(DVec3::splat(0.5), DVec3::X, BoundingBox::CUBE, 3.)
            .unwrap()
            .0,
        0.5
    );
    assert!(ray_box(DVec3::new(0., 2., 0.), DVec3::X, BoundingBox::CUBE, 3.).is_none());
}
