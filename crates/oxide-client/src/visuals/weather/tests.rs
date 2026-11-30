use super::*;
#[test]
fn rain_and_snow_motion_match_java() {
    let mut count = 0;
    for line in include_str!("../../../../../data/vanilla-weather-motion.csv")
        .lines()
        .skip(1)
    {
        let c: Vec<_> = line.split(',').collect();
        let actual = motion(
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
            c[3].parse().unwrap(),
            c[4].parse().unwrap(),
            c[0] == "true",
        );
        for (value, expected) in actual.into_iter().zip(&c[5..]) {
            assert!(
                (value - expected.parse::<f32>().unwrap()).abs() < 2e-6,
                "{line}: {actual:?}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 90);
}
#[test]
fn snow_respects_roofs_and_dimensions() {
    let mut terrain = test_world();
    let viewer = DVec3::new(8., 67., 8.);
    let snow = build_precipitation(&terrain, viewer, 0., 1., true, true);
    assert!(!snow.indices.is_empty());
    assert!(snow.vertices.iter().all(|v| v.mode == 1.));
    let later = build_precipitation(&terrain, viewer, 20., 1., true, true);
    assert!(
        snow.vertices
            .iter()
            .zip(later.vertices)
            .any(|(a, b)| a.uv != b.uv)
    );
    for x in -2..=18 {
        for z in -2..=18 {
            terrain.set_remote_block(IVec3::new(x, 70, z), 1, 0);
        }
    }
    assert!(
        build_precipitation(&terrain, viewer, 0., 1., true, true)
            .vertices
            .iter()
            .all(|v| v.position[1] + viewer.y as f32 >= 71.)
    );
    terrain.lighting.dimension = -1;
    assert!(
        build_precipitation(&terrain, viewer, 0., 1., true, true)
            .indices
            .is_empty()
    );
}
#[test]
fn precipitation_obeys_climate() {
    assert!(!rains(0.99, 0.05)); // desert
    assert!(!rains(0.3, 0.5)); // tundra/taiga
    assert!(rains(0.8, 0.6));
    let mut terrain = test_world();
    let viewer = DVec3::new(8., 67., 8.);
    let wet = build(&terrain, viewer, 0., 1., true);
    assert!(!wet.indices.is_empty());
    assert!(
        wet.vertices
            .iter()
            .all(|v| v.position[1] + viewer.y as f32 >= 65.)
    );
    let animated = build(&terrain, viewer, 3.5, 1., true);
    assert!(
        wet.vertices
            .iter()
            .zip(animated.vertices)
            .any(|(a, b)| a.uv != b.uv)
    );
    assert!(build(&terrain, viewer, 0., 1., false).indices.len() < wet.indices.len());
    assert!(build(&terrain, viewer, 0., 0., true).indices.is_empty());
    // Fully cover the local rain volume. No rain can appear below this roof.
    for x in -2..=18 {
        for z in -2..=18 {
            terrain.set_remote_block(IVec3::new(x, 70, z), 1, 0);
        }
    }
    let roof = build(&terrain, viewer, 0., 1., true);
    assert!(!roof.vertices.is_empty());
    assert!(
        roof.vertices
            .iter()
            .all(|v| v.position[1] + viewer.y as f32 >= 71.)
    );
    assert!(
        build(&terrain, DVec3::new(8., 59., 8.), 0., 1., true)
            .indices
            .is_empty()
    );
    terrain.lighting.dimension = -1;
    assert!(build(&terrain, viewer, 0., 1., true).indices.is_empty());
    assert_eq!(surface(&terrain, 1000, 1000), None);
}
