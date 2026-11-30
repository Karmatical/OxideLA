use super::*;
use crate::{chunk::Chunk, entities::Update};
use std::sync::Arc;

fn fixture() -> Terrain {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), Chunk::new());
    terrain.set_remote_block(IVec3::new(8, 0, 8), 1, 0);
    terrain
}

#[test]
fn local_shadow_survives_landing() {
    let now = Instant::now();
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), Chunk::new());
    let mut entities = Entities::default();
    let mut camera = crate::camera::Camera::new(&terrain);
    for height in [1., 64., 65., 100.] {
        let feet = DVec3::new(8.5, height, 8.5);
        terrain.set_remote_block(feet.as_ivec3() - IVec3::Y, crate::block::STONE, 0);
        for lift in [0., 0.25, 0.] {
            let player = crate::player::Player::new(feet + DVec3::Y * lift);
            camera.set_position(player.eye());
            let pose = camera.network_pose();
            entities.update_local("Local", pose, false, now);
            let shadow = build(
                &entities,
                &terrain,
                now,
                camera.precise_position(),
                camera.precise_position(),
            );
            assert!(
                !shadow.indices.is_empty(),
                "local shadow missing at feet={:?}, lift={lift}",
                pose.feet
            );
            assert!(shadow.vertices.iter().all(|v| v.shade > 0.));
        }
        camera.set_position(feet + DVec3::Y * (crate::player::EYE_HEIGHT - 0.001));
        entities.update_local("Local", camera.network_pose(), false, now);
        let origin = camera.precise_position();
        assert!(
            build(&entities, &terrain, now, origin, origin)
                .vertices
                .iter()
                .all(|v| f64::from(v.position[1]) + origin.y < feet.y),
            "tolerance must not project onto a surface genuinely above the feet"
        );
    }
}

#[test]
fn projection_matches_java() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../data/vanilla-shadows.json")).unwrap();
    let mut terrain = fixture();
    for case in data["projections"].as_array().unwrap() {
        Arc::make_mut(terrain.chunks.get_mut(&(0, 0)).unwrap())
            .set_sky_light(IVec3::new(8, 1, 8), case["light"].as_u64().unwrap() as u8);
        let mut mesh = Mesh::default();
        project(
            &mut mesh,
            &terrain,
            DVec3::new(8.25, 1., 8.625),
            DVec3::new(8., 0., 8.),
            case["radius"].as_f64().unwrap() as f32,
            case["offset"].as_f64().unwrap() as f32,
            0.8,
        );
        let expected = case["vertices"].as_array().unwrap();
        assert_eq!(mesh.vertices.len(), expected.len(), "{case}");
        for (actual, expected) in mesh.vertices.iter().zip(expected) {
            let actual = [
                actual.position[0],
                actual.position[1],
                actual.position[2],
                actual.uv[0],
                actual.uv[1],
                actual.shade * 255.,
            ];
            for (i, value) in actual.into_iter().enumerate() {
                assert!(
                    (f64::from(value) - expected[i].as_f64().unwrap()).abs() < 1e-5,
                    "{case}, component {i}: {value}"
                );
            }
        }
    }
}

#[test]
fn shadow_visibility_gates() {
    let now = Instant::now();
    let mut entities = Entities::default();
    entities
        .apply(
            Update::Spawn {
                id: 1,
                kind: Kind::Item {
                    id: 1,
                    count: 1,
                    damage: 0,
                },
                position: DVec3::new(8.5, 1.125, 8.5),
                yaw: 0.,
                pitch: 0.,
                metadata: Default::default(),
            },
            now,
        )
        .unwrap();
    let mut terrain = fixture();
    let viewer = DVec3::new(8.5, 2., 8.5);
    assert!(
        !build(&entities, &terrain, now, viewer, viewer)
            .indices
            .is_empty()
    );
    terrain.lighting.fancy = false;
    assert!(
        build(&entities, &terrain, now, viewer, viewer)
            .indices
            .is_empty()
    );
    terrain.lighting.fancy = true;
    assert!(
        build(&entities, &terrain, now, viewer, viewer + DVec3::X * 16.)
            .indices
            .is_empty()
    );
    Arc::make_mut(terrain.chunks.get_mut(&(0, 0)).unwrap()).set_sky_light(IVec3::new(8, 1, 8), 3);
    assert!(
        build(&entities, &terrain, now, viewer, viewer)
            .indices
            .is_empty()
    );
    Arc::make_mut(terrain.chunks.get_mut(&(0, 0)).unwrap()).set_sky_light(IVec3::new(8, 1, 8), 15);
    for id in [8, 9, 44, 53, 60, 65, 85] {
        terrain.set_remote_block(IVec3::new(8, 0, 8), id, 0);
        assert!(
            build(&entities, &terrain, now, viewer, viewer)
                .indices
                .is_empty(),
            "block {id}"
        );
    }
    terrain.set_remote_block(IVec3::new(8, 0, 8), 1, 0);
    entities
        .tracked
        .get_mut(&1)
        .unwrap()
        .metadata
        .insert(0, 0x20);
    assert!(
        build(&entities, &terrain, now, viewer, viewer)
            .indices
            .is_empty()
    );
}

#[test]
fn mob_radii_match_java() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../data/vanilla-shadows.json")).unwrap();
    let now = Instant::now();
    let mut entities = Entities::default();
    for (id, name) in [
        (50, "Creeper"),
        (51, "Skeleton"),
        (52, "Spider"),
        (53, "GiantZombie"),
        (54, "Zombie"),
        (55, "Slime"),
        (56, "Ghast"),
        (57, "PigZombie"),
        (90, "Pig"),
        (91, "Sheep"),
        (92, "Cow"),
        (93, "Chicken"),
        (94, "Squid"),
        (95, "Wolf"),
    ] {
        entities
            .apply(
                Update::Spawn {
                    id: 1,
                    kind: Kind::Mob(id),
                    position: DVec3::ZERO,
                    yaw: 0.,
                    pitch: 0.,
                    metadata: [(16, 4)].into(),
                },
                now,
            )
            .unwrap();
        let (radius, strength, offset) = properties(&entities.tracked[&1]).unwrap();
        let expected = data["renderers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["entity"] == name)
            .unwrap();
        for (value, key) in [
            (radius, "radius"),
            (strength, "strength"),
            (offset, "offset"),
        ] {
            assert!(
                (f64::from(value) - expected[key].as_f64().unwrap()).abs() < 1e-6,
                "{name} {key}"
            );
        }
    }
}
