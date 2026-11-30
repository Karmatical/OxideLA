use super::*;
#[test]
#[ignore = "release CPU benchmark for the newly added per-frame spawner path"]
fn spawner_lookup_cpu_benchmark() {
    let mut terrain = Terrain::empty();
    for x in -5..=5 {
        for z in -5..=5 {
            terrain.chunks.insert((x, z), crate::chunk::Chunk::new());
        }
    }
    let viewer = DVec3::new(0., 64., 0.);
    let now = std::time::Instant::now();
    for _ in 0..10 {
        let mut mesh = Mesh::default();
        append(&mut mesh, &terrain, now, viewer);
        std::hint::black_box(mesh);
    }
    for sample in 0..5 {
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let mut mesh = Mesh::default();
            append(&mut mesh, std::hint::black_box(&terrain), now, viewer);
            std::hint::black_box(mesh);
        }
        println!(
            "spawner_empty_121_chunks sample={sample} ns_per_frame={}",
            start.elapsed().as_nanos() / 1000
        );
    }
}
#[test]
fn spawner_shows_pig_and_cage() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), crate::chunk::Chunk::new());
    let pos = IVec3::new(8, 64, 8);
    terrain.set_remote_block(pos, 52, 0);
    let viewer = pos.as_dvec3() + DVec3::Z * 3.;
    assert_eq!(nearby(&terrain, viewer), vec![pos]);
    assert!(nearby(&terrain, viewer + DVec3::X * 32.).is_empty());
    let cage = crate::mesh::material(52, 0, &crate::mesh::FACES[0]);
    assert_eq!(cage.0, 65);
    let now = std::time::Instant::now();
    let mut a = Mesh::default();
    let mut b = Mesh::default();
    append(&mut a, &terrain, now, viewer);
    append(
        &mut b,
        &terrain,
        now + std::time::Duration::from_millis(100),
        viewer,
    );
    assert!(!a.indices.is_empty());
    assert_ne!(a.vertices[0].position, b.vertices[0].position);
}
