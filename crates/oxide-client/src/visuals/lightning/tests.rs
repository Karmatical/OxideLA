use super::*;
#[test]
fn fire_follows_java_rules() {
    let mut terrain = crate::terrain::Terrain::empty();
    for x in -1..=1 {
        for z in -1..=1 {
            terrain.chunks.insert((x, z), crate::chunk::Chunk::new());
        }
    }
    let pos = IVec3::new(8, 64, 8);
    let now = Instant::now();
    assert!(!can_ignite(&terrain, pos));
    terrain.set_remote_block(pos - IVec3::Y, 1, 0);
    assert!(can_ignite(&terrain, pos));
    terrain.set_remote_block(pos, 9, 0);
    assert!(!can_ignite(&terrain, pos));
    terrain.set_remote_block(pos, 0, 0);
    for difficulty in 0..=3 {
        let mut strike = Strike::new(pos.as_dvec3(), 173, now);
        let requests = strike.fire_requests(&terrain, difficulty, now);
        assert_eq!(requests.len(), if difficulty >= 2 { 5 } else { 0 });
        if !requests.is_empty() {
            assert_eq!(requests[0], pos);
            assert!(requests.iter().all(|p| (*p - pos).abs().max_element() <= 1));
        }
        let mut retries = Vec::new();
        for tick in 1..=100 {
            retries.extend(strike.fire_requests(
                &terrain,
                difficulty,
                now + std::time::Duration::from_millis(tick * 50),
            ));
        }
        assert!(!retries.is_empty());
        assert!(retries.iter().all(|&p| p == pos));
    }
    terrain.chunks.clear();
    let mut strike = Strike::new(pos.as_dvec3(), 173, now);
    assert!(strike.fire_requests(&terrain, 2, now).is_empty());
}
#[test]
fn weather_packet_geometry_and_expiry() {
    let mut bytes = vec![71];
    bytes.extend(9_i32.to_be_bytes());
    bytes.push(1);
    for v in [-33_i32, 2048, 320] {
        bytes.extend(v.to_be_bytes());
    }
    let packet = crate::protocol::read_packet(&mut bytes.as_slice()).unwrap();
    let crate::protocol::Packet::Lightning { id, kind, position } = packet else {
        panic!("weather packet discarded");
    };
    assert_eq!((id, kind), (9, 1));
    assert_eq!(position, DVec3::new(-1.03125, 64., 10.));
    let now = Instant::now();
    let mut strike = Strike::new(position, 173, now);
    let mut mesh = Mesh::default();
    strike.append(&mut mesh, position);
    assert_eq!(mesh.indices.len(), 4 * 14 * 4 * 6);
    assert!(
        mesh.vertices
            .iter()
            .all(|v| v.mode == 43. && v.position.iter().all(|n| n.is_finite()))
    );
    strike.advance(now + std::time::Duration::from_secs(10));
    assert!(strike.finished());
    let mut expired = Mesh::default();
    strike.append(&mut expired, position);
    assert!(expired.indices.is_empty());
}
