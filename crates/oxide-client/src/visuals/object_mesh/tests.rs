use super::*;
use crate::entities::{Entities, Kind, Metadata, Update};
use std::{sync::Arc, time::Instant};
#[test]
fn objects_use_real_geometry() {
    let now = Instant::now();
    for (kind, count) in [
        (1, 120),
        (10, 144),
        (11, 168),
        (12, 168),
        (50, 24),
        (60, 24),
        (61, 4),
        (62, 4),
        (63, 4),
        (70, 24),
        (71, 24),
        (90, 4),
    ] {
        let mut entities = Entities::default();
        entities
            .apply(
                Update::Spawn {
                    id: 1,
                    kind: Kind::Object { kind },
                    position: DVec3::ZERO,
                    yaw: 0.,
                    pitch: 0.,
                    metadata: Metadata::new(),
                },
                now,
            )
            .unwrap();
        let mesh = crate::entity_mesh::build(&entities, now, 0.);
        assert_eq!(mesh.vertices.len(), count, "object {kind}");
        assert!(
            mesh.vertices
                .iter()
                .all(|v| v.mode != 2. && v.position.iter().all(|v| v.is_finite())),
            "object {kind}"
        );
    }
    for (title, w, h, _, _) in &capture().art {
        let mut mesh = Mesh::default();
        painting(&mut mesh, title, Vec3::ZERO, 0., |_, _| 1.);
        assert_eq!(
            mesh.vertices.len(),
            usize::from(*w / 16) * usize::from(*h / 16) * 24
        );
        assert!(mesh.vertices.iter().all(|v| v.tile == Skin::Art as u32));
    }
}
#[test]
fn painting_tiles_lighting() {
    // A 32x16 painting hung facing south (direction 2) on the wall at z = 0.
    let mut t = Terrain::empty();
    let mut c = crate::chunk::Chunk::new();
    Arc::make_mut(&mut c).sky_light.inner.fill(0);
    Arc::make_mut(&mut c).set_block_light(IVec3::new(4, 64, 1), 15);
    t.chunks.insert((0, 0), c);
    let mut entities = Entities::default();
    let now = Instant::now();
    let centre = DVec3::new(4., 64.5, 1.0625);
    entities
        .apply(
            Update::Spawn {
                id: 1,
                kind: Kind::Painting {
                    title: "Pool".into(),
                    direction: 2,
                    width: 32,
                    height: 16,
                },
                position: centre,
                yaw: std::f32::consts::PI,
                pitch: 0.,
                metadata: Metadata::new(),
            },
            now,
        )
        .unwrap();
    // Facing south, the tile 8 pixels along is at x - 0.5 and the other at x + 0.5.
    assert_eq!(painting_tile(centre, 2, 8., 0.), IVec3::new(3, 64, 1));
    assert_eq!(painting_tile(centre, 2, -8., 0.), IVec3::new(4, 64, 1));
    let mut mesh = Mesh::default();
    append_entity(
        &mut mesh,
        &entities.tracked[&1],
        now,
        Some(&t),
        DVec3::ZERO,
        Vec3::Z,
    );
    assert_eq!(mesh.vertices.len(), 48);
    let lit = t.brightness(IVec3::new(4, 64, 1), 0);
    let dark = t.brightness(IVec3::new(3, 64, 1), 0);
    assert!(lit > dark);
    let tints: Vec<f32> = mesh.vertices.chunks(24).map(|v| v[0].tint[0]).collect();
    assert_eq!(tints, [lit, dark]);
    // The front faces south and is lit as such; the top edge has Beta's downward normal.
    let front = mesh.vertices[0].shade;
    assert!((front - crate::lighting::model_light(Vec3::Z)).abs() < 1e-5);
    assert!((mesh.vertices[8].shade - crate::lighting::model_light(Vec3::NEG_Y)).abs() < 1e-5);
}
#[test]
fn sign_geometry_matches_java() {
    let mut t = Terrain::empty();
    let mut c = crate::chunk::Chunk::new();
    Arc::make_mut(&mut c).sky_light.inner.fill(255);
    Arc::make_mut(&mut c).set_block(IVec3::new(8, 64, 8), 63, 0);
    t.chunks.insert((0, 0), c);
    t.update_sign(
        IVec3::new(8, 64, 8),
        ["A".into(), String::new(), String::new(), String::new()],
    );
    let mut mesh = Mesh::default();
    sign(&mut mesh, &t, IVec3::new(8, 64, 8), 63, 0);
    assert_eq!(mesh.vertices.len(), 48);
    let lo = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::INFINITY, f32::min);
    let hi = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::NEG_INFINITY, f32::max);
    assert_eq!(lo, 64.);
    assert!((hi - (65. + 1. / 12.)).abs() < 1e-5);
    let mut text = Mesh::default();
    sign_text(&mut text, &t, DVec3::ZERO, &[6; 256]);
    assert_eq!(text.vertices.len(), 4);
    assert!(text.vertices.iter().all(|v| v.position[2] > 8.5 + 1. / 24.));
    for meta in [2, 3, 4, 5] {
        let mut wall = Mesh::default();
        sign(&mut wall, &t, IVec3::new(8, 64, 8), 68, meta);
        assert_eq!(wall.vertices.len(), 24);
    }
}
#[test]
fn distant_signs_keep_geometry() {
    let terrain = Terrain::empty();
    for (id, meta) in (0..16)
        .map(|meta| (63, meta))
        .chain((2..=5).map(|meta| (68, meta)))
    {
        let mut reference = Mesh::default();
        sign(&mut reference, &terrain, IVec3::new(9, 64, 9), id, meta);
        for offset in [
            65_536,
            -65_536,
            1_048_576,
            -1_048_576,
            30_000_000,
            -30_000_000,
        ] {
            let mut mesh = Mesh::default();
            sign(
                &mut mesh,
                &terrain,
                IVec3::new(offset + 9, 64, offset + 9),
                id,
                meta,
            );
            let translation = DVec3::new(offset as f64, 0., offset as f64);
            let bounds = crate::render_scene::Bounds::of(&mesh).unwrap();
            for (v, expected) in mesh.vertices.iter().zip(&reference.vertices) {
                let exact = Vec3::from_array(v.position).as_dvec3()
                    + Vec3::from_array(v.position_low).as_dvec3();
                let relative = exact - translation;
                let expected_position = Vec3::from_array(expected.position).as_dvec3()
                    + Vec3::from_array(expected.position_low).as_dvec3();
                assert!(
                    relative.abs_diff_eq(expected_position, 1e-7),
                    "id={id}, meta={meta}, offset={offset}"
                );
                assert_eq!(v.tint, expected.tint);
                assert_eq!(v.shade, expected.shade);
                assert!(exact.cmpge(bounds.min.as_dvec3()).all());
                assert!(exact.cmple(bounds.max.as_dvec3()).all());
            }
        }
    }
}

#[test]
fn carts_follow_rail_centers() {
    let mut t = Terrain::empty();
    t.chunks.insert((-1, -1), crate::chunk::Chunk::new());
    let cell = IVec3::new(-8, 64, -8);
    let pos = cell.as_dvec3() + DVec3::new(0.5, 0.3, 0.5);
    for (meta, height) in [(0, 64.5), (1, 64.5), (2, 65.), (3, 65.), (4, 65.), (5, 65.)] {
        t.set_remote_block(cell, 66, meta);
        let (point, yaw, pitch) = cart_pose(&t, pos).unwrap();
        assert!((point.y - height).abs() < 1e-12, "rail {meta}");
        assert!(yaw.is_finite());
        assert_eq!(pitch != 0., meta >= 2);
    }
    t.set_remote_block(cell, 66, 6);
    let point = rail_point(&t, pos).unwrap();
    assert!((point.x - (-7.25)).abs() < 1e-12);
    assert!((point.z - (-7.25)).abs() < 1e-12);
}
