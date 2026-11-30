use super::*;
#[test]
fn spawner_index_survives_edits() {
    let mut chunk = Chunk::new();
    let pos = IVec3::new(-1, 64, 17);
    Arc::make_mut(&mut chunk).set_block(pos, 52, 0);
    Arc::make_mut(&mut chunk).set_block(pos, 52, 1);
    assert_eq!(chunk.spawners, vec![IVec3::new(15, 64, 1)]);
    let snapshot = chunk.clone();
    Arc::make_mut(&mut chunk).set_block(pos, 0, 0);
    assert!(chunk.spawners.is_empty());
    assert_eq!(snapshot.spawners.len(), 1);
    Arc::make_mut(&mut chunk).set_block(pos, 52, 0);
    assert_eq!(chunk.spawners.len(), 1);
}
