use super::*;

#[test]
fn water_currents_match_beta() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((-1, -1), crate::chunk::Chunk::new());
    let pos = IVec3::new(-8, 3, -8);
    let bb = crate::player::body(pos.as_dvec3() + DVec3::new(0.5, 0., 0.5));
    terrain.set_remote_block(pos, block::WATER_STILL, 0);
    assert_eq!(water_current(&terrain, bb), (true, DVec3::ZERO));
    terrain.set_remote_block(pos + IVec3::X, block::WATER_MOVING, 1);
    assert_eq!(water_current(&terrain, bb), (true, DVec3::X * 0.014));
    terrain.set_remote_block(pos - IVec3::X, block::WATER_MOVING, 1);
    assert_eq!(water_current(&terrain, bb), (true, DVec3::ZERO));
    terrain.set_remote_block(pos, block::WATER_MOVING, 8);
    terrain.set_remote_block(pos + IVec3::Z, block::STONE, 0);
    assert_eq!(water_current(&terrain, bb), (true, DVec3::NEG_Y * 0.014));
    terrain.set_remote_block(pos + IVec3::Z, block::ICE, 0);
    assert_eq!(water_current(&terrain, bb), (true, DVec3::ZERO));
}

#[test]
fn lava_has_no_current() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), crate::chunk::Chunk::new());
    terrain.set_remote_block(IVec3::new(8, 3, 8), block::LAVA_MOVING, 7);
    let bb = crate::player::body(DVec3::new(8.5, 3., 8.5));
    assert_eq!(water_current(&terrain, bb), (false, DVec3::ZERO));
    assert!(in_lava(&terrain, bb));
    assert!(!in_lava(&terrain, bb.offset(DVec3::Y * 2.)));
    assert!(any_liquid(&terrain, bb));
}
