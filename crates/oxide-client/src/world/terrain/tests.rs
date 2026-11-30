use super::*;

#[test]
fn region_indexing_and_noop_updates() -> Result<()> {
    let mut terrain = Terrain::empty();
    let origin = IVec3::new(-16, 0, 16);
    let mut data = vec![0; 32768 + 3 * 16384];
    data[80] = block::SPAWNER;
    data[100] = block::PORTAL;
    terrain.apply_region(&Region {
        origin,
        size: IVec3::new(16, 128, 16),
        data,
    })?;
    let snapshot = terrain.chunks[&(-1, 1)].clone();
    assert_eq!(snapshot.spawners, [IVec3::new(0, 80, 0)]);
    assert_eq!(snapshot.portals, [IVec3::new(0, 100, 0)]);
    assert!(!terrain.set_remote_block(origin + IVec3::Y * 80, block::SPAWNER, 0));
    assert!(Arc::ptr_eq(&snapshot, &terrain.chunks[&(-1, 1)]));
    assert!(terrain.set_remote_block(origin + IVec3::Y * 80, block::AIR, 0));
    assert!(terrain.chunks[&(-1, 1)].spawners.is_empty());
    assert_eq!(snapshot.spawners.len(), 1);
    Ok(())
}

#[test]
fn sign_text_follows_block_changes() {
    let mut t = Terrain::empty();
    t.chunks.insert((-1, 0), Chunk::new());
    let pos = IVec3::new(-1, 64, 8);
    t.set_remote_block(pos, 63, 0);
    t.update_sign(pos, ["A".into(), "B".into(), "C".into(), "D".into()]);
    let revision = t.sign_revisions[&(-1, 0)];
    t.update_sign(pos, ["A".into(), "B".into(), "C".into(), "D".into()]);
    assert_eq!(
        t.sign_revisions[&(-1, 0)],
        revision,
        "duplicate text invalidated the cache"
    );
    t.set_remote_block(IVec3::new(-2, 64, 8), 1, 0);
    assert_eq!(
        t.sign_revisions[&(-1, 0)],
        revision,
        "unrelated block invalidated text"
    );
    t.set_remote_block(pos, 63, 4);
    assert_ne!(
        t.sign_revisions[&(-1, 0)],
        revision,
        "orientation did not invalidate text"
    );
    assert_eq!(t.all_signs().count(), 1);
    t.set_remote_block(pos, 1, 0);
    assert!(t.all_signs().next().is_none());
    t.update_sign(pos, std::array::from_fn(|_| "stale".into()));
    assert!(t.all_signs().next().is_none());
    t.set_remote_block(pos, 68, 2);
    t.update_sign(pos, std::array::from_fn(|_| "wall".into()));
    let region = Region {
        origin: pos,
        size: IVec3::ONE,
        data: vec![0, 0, 0, 255],
    };
    t.apply_region(&region).unwrap();
    assert!(t.all_signs().next().is_none());
    t.set_remote_block(pos, 63, 0);
    t.update_sign(pos, std::array::from_fn(|_| "post".into()));
    t.unload_signs((-1, 0));
    assert!(t.all_signs().next().is_none());
}

#[test]
fn border_changes_dirty_neighbors() {
    let mut dirty = Dirty::default();
    dirty_block(&mut dirty, IVec3::new(-1, 64, -16));
    // y = 64 starts section 4, so section 3 below can see it too.
    assert_eq!(
        dirty.iter().collect::<Vec<_>>(),
        [(-1, -2), (-1, -1), (0, -2), (0, -1)].map(|key| (key, 0b11000))
    );
    dirty.clear();
    dirty_block(&mut dirty, IVec3::new(-8, 70, -8));
    assert_eq!(dirty.iter().collect::<Vec<_>>(), [((-1, -1), 0b10000)]);
    dirty_block(&mut dirty, IVec3::new(-8, 127, -8));
    assert_eq!(dirty.sections(&(-1, -1)), 0b1001_0000);
    dirty_chunk(&mut dirty, (-1, -1));
    assert_eq!(dirty.len(), 9);
    assert!(dirty.iter().all(|(_, mask)| mask == ALL_SECTIONS));
    assert_eq!(sections_near(0), 1);
    assert_eq!(sections_near(15), 0b11);
    assert_eq!(sections_near(16), 0b11);
    assert_eq!(sections_near(17), 0b10);
}

#[test]
fn bulk_copy_preserves_snapshot() -> Result<()> {
    let volume: usize = 16 * 128 * 16;
    let data: Vec<_> = (0..volume + 3 * volume / 2)
        .map(|i| (i % 251) as u8)
        .collect();
    let region = Region {
        origin: IVec3::new(-16, 0, 16),
        size: IVec3::new(16, 128, 16),
        data,
    };
    let mut terrain = Terrain::empty();
    terrain.apply_region(&region)?;
    let snapshot = terrain.meshing_snapshot((-1, 1));
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..128 {
                let pos = region.origin + IVec3::new(x, y, z);
                let i = ((x * 16 + z) * 128 + y) as usize;
                let nibble = |array| {
                    (region.data[volume + array * volume / 2 + i / 2] >> ((i % 2) * 4)) & 15
                };
                let chunk = &terrain.chunks[&(-1, 1)];
                assert_eq!(chunk.get_block(pos), (region.data[i], nibble(0)));
                assert_eq!(chunk.get_block_light(pos), nibble(1));
                assert_eq!(chunk.get_sky_light(pos), nibble(2));
            }
        }
    }
    let before = snapshot.block_state(region.origin);
    terrain.set_remote_block(region.origin, block::STONE, 7);
    assert_eq!(snapshot.block_state(region.origin), before);
    assert_eq!(terrain.block_state(region.origin), (block::STONE, 7));
    Ok(())
}
