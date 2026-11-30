use super::*;
#[test]
fn rider_turns_half_of_mount_turn() {
    let mut turn = RiderTurn::default();
    assert_eq!(turn.advance(7, 350., 0., 0.05), (0., 0.));
    // The mount swings 30 degrees past north: 15 is clamped to 10, then half the rest.
    assert_eq!(turn.advance(7, 20., 0., 0.05), (10., 0.));
    assert_eq!(turn.advance(7, 20., 0., 0.05), (10., 0.));
    assert_eq!(turn.advance(7, 20., 0., 0.05), (5., 0.));
    let mut total = 25.;
    for _ in 0..40 {
        total += turn.advance(7, 20., 0., 0.05).0;
    }
    assert!((total - 30.).abs() < 1e-3);
    // A new mount starts afresh.
    assert_eq!(turn.advance(8, 90., 0., 0.05), (0., 0.));
}

#[test]
fn sleeping_frame_matches_java() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../data/vanilla-poses.json")).unwrap();
    let now = std::time::Instant::now();
    let mut entities = crate::entities::Entities::default();
    entities.update_local(
        "Sleeper",
        crate::protocol::Pose {
            feet: DVec3::ZERO,
            yaw: 0.,
            pitch: 0.,
        },
        false,
        now,
    );
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), crate::chunk::Chunk::new());
    let bed = IVec3::new(8, 64, 8);
    let entity = entities.tracked.get_mut(&0).unwrap();
    entity.sleeping = Some(bed);
    for sample in data["sleeping_models"].as_array().unwrap() {
        terrain.set_remote_block(bed, 26, sample["direction"].as_u64().unwrap() as u8);
        let (base, rotation) = frame(entity, Some(&terrain), now, bed_position(&terrain, bed));
        let matrix = glam::Mat4::from_rotation_translation(rotation, base).to_cols_array();
        for (i, value) in matrix.into_iter().enumerate() {
            assert!(
                (f64::from(value) - sample["matrix"][i].as_f64().unwrap()).abs() < 2e-6,
                "{sample}: component {i}={value}"
            );
        }
    }
}
