use super::*;

#[test]
fn biome_lookup_and_trig_follow_beta() {
    assert_eq!(Biome::at(0.05, 0.5), Biome::Tundra);
    assert_eq!(Biome::SeasonalForest.name(), "Seasonal Forest");
    assert_eq!(Biome::at(0.99, 0.1), Biome::Desert);
    assert_eq!(Biome::at(1.0, 1.0), Biome::Rainforest);
    assert_eq!(Biome::at(0.6, 0.9), Biome::Swampland);
    // MathHelper.cos adds 16384 before truncating: -0.5 table steps lands on 16383.
    let value = -0.5 / 10430.378;
    assert_eq!(cos(value), table(16383));
    assert_eq!(sin(0.), 0.);
}

#[test]
fn chunks_are_deterministic() {
    let generator = Generator::new(173);
    let chunk = generator.chunk(0, 0);
    assert_eq!(chunk.block, generator.chunk(0, 0).block);
    assert_ne!(chunk.block, generator.chunk(1, 0).block);
    for x in 0..16 {
        for z in 0..16 {
            assert_eq!(chunk.get_block(glam::IVec3::new(x, 0, z)).0, block::BEDROCK);
        }
    }
    assert!(chunk.block.contains(&block::STONE));
}

/// Java decorates chunk (x, z) only once (x+1, z), (x, z+1) and (x+1, z+1) exist. Decoration
/// from the lower neighbours still reaches into an undecorated chunk, so in its quadrant
/// x 8..16, z 8..16 every difference must be one decoration or later ticking makes:
/// veins and plants, liquids, lakes carving stone, or caves' flowing lava since settled.
#[test]
#[ignore = "needs a Java-written Beta world in OXIDE_BETA_WORLD"]
fn undecorated_chunks_match_java() -> anyhow::Result<()> {
    let (source, dir, keys) = crate::world_save::java_world_copy("generation")?;
    let mut save = crate::world_save::Save::open(&dir)?;
    let generator = Generator::new(save.seed());
    let (mut checked, mut matched, mut explained, mut wrong) = (0, 0, 0, Vec::new());
    for key in keys {
        let Some(loaded) = save.load_chunk(key)? else {
            continue;
        };
        if loaded.extra.byte("TerrainPopulated") != 0 {
            continue;
        }
        checked += 1;
        let (java, ours) = (
            &loaded.chunk.block,
            generator.chunk(key.0, key.1).block.clone(),
        );
        for i in (0..32768).filter(|&i| (i >> 11) >= 8 && ((i >> 7) & 15) >= 8) {
            let decoration = matches!(
                java[i],
                // Veins, clay, trees and plants, springs and lakes, dungeons, snow and obsidian.
                3 | 13
                    | 14
                    | 15
                    | 16
                    | 21
                    | 56
                    | 73
                    | 74
                    | 82
                    | 17
                    | 18
                    | 31
                    | 32
                    | 37
                    | 38
                    | 39
                    | 40
                    | 81
                    | 83
                    | 86
                    | 8
                    | 9
                    | 10
                    | 11
                    | 4
                    | 48
                    | 52
                    | 54
                    | 49
                    | 78
            ) || (ours[i], java[i]) == (block::STONE, block::AIR);
            if ours[i] == java[i] {
                matched += 1;
            } else if decoration {
                explained += 1;
            } else if wrong.len() < 20 {
                wrong.push(format!(
                    "{key:?} x {} y {} z {}: ours {} java {}",
                    i >> 11,
                    i & 127,
                    (i >> 7) & 15,
                    ours[i],
                    java[i]
                ));
            }
        }
    }
    println!(
        "{checked} undecorated chunks of {} (seed {}): {matched} blocks equal, {explained} decoration differences",
        source.display(),
        save.seed()
    );
    drop(save);
    std::fs::remove_dir_all(dir)?;
    assert!(checked > 0, "no undecorated chunks");
    assert!(
        wrong.is_empty(),
        "unexplained differences:
{}",
        wrong.join(
            "
"
        )
    );
    Ok(())
}
