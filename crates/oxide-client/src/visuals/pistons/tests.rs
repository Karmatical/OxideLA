use super::*;
fn world() -> Terrain {
    let mut t = Terrain::empty();
    for x in -1..=1 {
        for z in -1..=1 {
            t.chunks.insert((x, z), crate::chunk::Chunk::new());
        }
    }
    t
}
#[test]
fn progress_and_offsets_match_java() {
    let start = Instant::now();
    for line in include_str!("../../../../../data/vanilla-pistons.csv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = line.split(',').collect();
        let m = Moving {
            block: 1,
            metadata: 0,
            facing: f[0].parse().unwrap(),
            extending: f[1].parse().unwrap(),
            source: false,
            started: start,
            last: None,
        };
        let tick: f64 = f[2].parse().unwrap();
        let partial: f64 = f[3].parse().unwrap();
        let now = start + Duration::from_secs_f64((tick + partial) * 0.05);
        let expected: f32 = f[4].parse().unwrap();
        assert!((m.progress(now) - expected).abs() < 1e-6, "{line}");
        let want = DVec3::new(
            f[5].parse().unwrap(),
            f[6].parse().unwrap(),
            f[7].parse().unwrap(),
        );
        assert!(m.offset(now).abs_diff_eq(want, 1e-6), "{line}");
    }
}
#[test]
fn pushed_block_lit_as_target() {
    let now = Instant::now();
    let cell = IVec3::new(8, 32, 8);
    let mut t = world();
    // Dark up and to one side, so the top face's corners differ.
    std::sync::Arc::make_mut(t.chunks.get_mut(&(0, 0)).unwrap())
        .set_sky_light(cell + IVec3::new(1, 1, 0), 0);
    let stone = Moving {
        block: 1,
        metadata: 0,
        facing: 5,
        extending: true,
        source: false,
        started: now,
        last: None,
    };
    t.pistons.insert(key(cell), stone);
    let mut mesh = Mesh::default();
    append(&mut mesh, &t, now, DVec3::ZERO);
    assert_eq!(mesh.vertices.len(), 24);
    for (face, quad) in crate::mesh::FACES.iter().zip(mesh.vertices.chunks(4)) {
        let lit = face
            .corners
            .map(|c| face.shade * t.face_light(cell, 1, face.normal, c, false));
        assert_eq!(quad.iter().map(|v| v.shade).collect::<Vec<_>>(), lit);
        if face.normal == IVec3::Y {
            assert!(lit.iter().any(|&l| l != lit[0]), "smooth lighting: {lit:?}");
        }
    }
}
#[test]
fn events_extend_and_pull() {
    let now = Instant::now();
    let p = IVec3::new(8, 32, 8);
    for face in 0..6 {
        for base in [29, 33] {
            let mut t = world();
            let mut dirty = crate::terrain::Dirty::default();
            let d = crate::targeting::delta(face);
            t.set_remote_block(p, base, face);
            t.set_remote_block(p + d, 35, 14);
            event(&mut t, p, 0, face, now, &mut dirty);
            assert_eq!(t.block_state(p), (base, face | 8));
            assert_eq!(t.pistons.len(), 2);
            let mut mesh = Mesh::default();
            append(&mut mesh, &t, now + Duration::from_millis(75), DVec3::ZERO);
            assert!(!mesh.vertices.is_empty());
            advance(&mut t, now + Duration::from_millis(150), &mut dirty);
            assert_eq!(
                t.block_state(p + d),
                (34, face | if base == 29 { 8 } else { 0 })
            );
            assert_eq!(t.block_state(p + d * 2), (35, 14));
            assert!(t.pistons.is_empty());
            event(&mut t, p, 1, face, now, &mut dirty);
            advance(&mut t, now + Duration::from_millis(150), &mut dirty);
            assert_eq!(t.block_state(p), (base, face));
            assert_eq!(
                t.block_state(p + d),
                if base == 29 { (35, 14) } else { (0, 0) }
            );
            assert_eq!(t.block(p + d * 2), if base == 29 { 0 } else { 35 });
        }
    }
}
#[test]
fn push_limits_and_corrections() {
    let now = Instant::now();
    let p = IVec3::new(8, 32, 8);
    let mut dirty = crate::terrain::Dirty::default();
    for count in [12, 13] {
        let mut t = world();
        t.set_remote_block(p, 33, 5);
        for n in 1..=count {
            t.set_remote_block(p + IVec3::X * n, 1, 0);
        }
        event(&mut t, p, 0, 5, now, &mut dirty);
        assert_eq!(t.pistons.len(), if count == 12 { 13 } else { 0 });
    }
    for id in [7, 49, 54, 61, 23, 52, 90] {
        let mut t = world();
        t.set_remote_block(p, 33, 5);
        t.set_remote_block(p + IVec3::X, id, 0);
        event(&mut t, p, 0, 5, now, &mut dirty);
        assert!(t.pistons.is_empty(), "id {id}");
    }
    let mut t = world();
    t.set_remote_block(p, 33, 5);
    event(&mut t, p, 0, 5, now, &mut dirty);
    t.set_remote_block(p + IVec3::X, 4, 0);
    advance(&mut t, now + Duration::from_millis(200), &mut dirty);
    assert_eq!(t.block(p + IVec3::X), 4);
    assert!(t.pistons.is_empty());
}
