use crate::{
    decoration::tests::{Area, with_stack},
    generation::Generator,
};
use glam::IVec3;
use std::collections::BTreeMap;

#[test]
#[ignore = "needs OXIDE_BETA_WORLD, a level a Java Beta 1.7.3 server made with the Nether"]
fn nether_chunks_match_java() -> anyhow::Result<()> {
    let (_, dir, _) = crate::world_save::java_world_copy("nether")?;
    let mut save = crate::world_save::Save::open(&dir)?;
    let generator = Generator::nether(save.seed());
    save.set_dimension(-1)?;
    let mut keys = Vec::new();
    for entry in std::fs::read_dir(dir.join("DIM-1").join("region"))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let ["r", x, z, "mcr"] = name.split('.').collect::<Vec<_>>()[..] {
            let (x, z): (i32, i32) = (x.parse()?, z.parse()?);
            keys.extend((0..1024).map(|i| (x * 32 + i % 32, z * 32 + i / 32)));
        }
    }
    let mut java = BTreeMap::new();
    for key in keys {
        if let Some(loaded) = save.load_chunk(key)? {
            java.insert(key, loaded);
        }
    }
    let low = (
        java.keys().map(|k| k.0).min().unwrap_or(0),
        java.keys().map(|k| k.1).min().unwrap_or(0),
    );
    let area = with_stack(|| {
        let mut area = Area::new(&generator);
        // WorldProviderHell.canCoordinateBeSpawn's walk starts at (0, 0); the rest of it
        // used an unseeded Random. Then MinecraftServer.initWorld's loop, X outer.
        area.load((0, 0));
        for dx in 0..25 {
            for dz in 0..25 {
                area.load((low.0 + dx, low.1 + dz));
            }
        }
        area
    });
    let (mut terrain, mut terrain_total, mut decorated, mut decorated_total) = (0, 0, 0, 0);
    let mut wrong: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    for (key, loaded) in &java {
        let populated = loaded.extra.byte("TerrainPopulated") != 0;
        let Some(ours) = area.chunks.get(key) else {
            continue;
        };
        for i in 0..32768 {
            let p = IVec3::new(i >> 11, i & 127, (i >> 7) & 15);
            let (j, o) = (loaded.chunk.get_block(p).0, ours.get_block(p).0);
            if populated {
                decorated_total += 1;
                decorated += usize::from(j == o);
            } else {
                terrain_total += 1;
                terrain += usize::from(j == o);
            }
            if j != o {
                *wrong.entry((j, o)).or_default() += 1;
            }
        }
    }
    println!(
        "undecorated {terrain}/{terrain_total}, decorated {decorated}/{decorated_total}; (java, ours): {wrong:?}"
    );
    assert!(terrain_total > 0 && terrain == terrain_total);
    assert!(decorated as f64 >= decorated_total as f64 * 0.999);
    Ok(())
}

#[test]
fn decoration_starts_from_world_chunk() {
    let hell = crate::nether::Hell::new(173);
    let next = || hell.random.lock().unwrap().long();
    hell.provided(3, -2);
    let first = next();
    // A chunk made ahead of time, as the worker thread does.
    hell.provided(3, -2);
    hell.chunk(9, 9);
    assert_eq!(next(), first);
    hell.provided(4, -2);
    assert_ne!(next(), first);
}
