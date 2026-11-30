use super::*;

#[test]
fn path_climbs_and_avoids_walls() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), crate::chunk::Chunk::new());
    for x in 0..16 {
        for z in 0..16 {
            terrain.set_remote_block(IVec3::new(x, 0, z), block::STONE, 0);
        }
    }
    // A wall at x = 6 from z = 0 to 8, and a step up onto x = 10 and beyond.
    for z in 0..9 {
        terrain.set_remote_block(IVec3::new(6, 1, z), block::STONE, 0);
        terrain.set_remote_block(IVec3::new(6, 2, z), block::STONE, 0);
    }
    for x in 10..16 {
        for z in 0..16 {
            terrain.set_remote_block(IVec3::new(x, 1, z), block::STONE, 0);
        }
    }
    let feet = DVec3::new(2.5, 1., 2.5);
    let min = feet - DVec3::new(0.45, 0., 0.45);
    let to = DVec3::new(12.5, 2.5, 2.5);
    let path = find(&terrain, feet, min, (0.9, 0.9), to, 30., 16.).expect("found");
    let last = path.points.last().copied().unwrap();
    assert_eq!(last, IVec3::new(12, 2, 2));
    assert!(
        path.points
            .iter()
            .all(|p| p.x != 6 || !(0..=8).contains(&p.z))
    );
    assert!(
        path.points
            .windows(2)
            .all(|w| (w[1] - w[0]).abs().element_sum() <= 2)
    );
}
