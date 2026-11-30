use super::*;
#[test]
fn chunks_grow_without_overlap() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("oxide-region-{}", std::process::id()));
    let file = path(&dir, (-1, 33));
    assert!(file.ends_with("region/r.-1.1.mcr"));
    let mut region = RegionFile::open(&file)?;
    assert_eq!(region.read((-1, 33))?, None);
    let small = vec![7; 100];
    // Incompressible data forces the second chunk to span several sectors.
    let large: Vec<u8> = (0..20_000u32)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    region.write((-1, 33), &small, 1)?;
    region.write((0, 32), &large, 2)?;
    region.write((-1, 33), &large, 3)?;
    drop(region);
    let mut region = RegionFile::open(&file)?;
    assert_eq!(region.read((-1, 33))?.as_deref(), Some(&large[..]));
    assert_eq!(region.read((0, 32))?.as_deref(), Some(&large[..]));
    std::fs::remove_dir_all(dir)?;
    Ok(())
}
