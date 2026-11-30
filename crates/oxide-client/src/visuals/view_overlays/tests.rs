use super::*;
#[test]
fn overlays_match_java() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), crate::chunk::Chunk::new());
    let pos = IVec3::new(8, 64, 8);
    let eye = pos.as_dvec3() + DVec3::splat(0.5);
    for id in [1, 18, 20, 52, 79] {
        terrain.set_remote_block(pos, id, 0);
        let state = Overlays::sample(&terrain, eye, 0., 0.);
        assert_eq!(state.inside.is_some(), id == 1 || id == 52, "block {id}");
    }
    terrain.set_remote_block(pos, 9, 0);
    let wet = Overlays::sample(&terrain, eye, 8., 16.);
    assert!(wet.underwater && wet.inside.is_none());
    let mesh = wet.build();
    assert_eq!(mesh.vertices[0].uv, [3.875, 4.25]);
    assert_eq!(mesh.vertices[0].mode, 41.);
    assert!(
        !Overlays::sample(
            &terrain,
            pos.as_dvec3() + DVec3::new(0.5, 0.95, 0.5),
            0.,
            0.
        )
        .underwater
    );
}
