use super::*;

#[test]
fn every_bundled_pack_replaces_missing_textures() -> Result<()> {
    for (i, bundled) in ALL.iter().enumerate() {
        let mut archive = zip::ZipArchive::new(Cursor::new(bundled.zip))?;
        for name in ["terrain.png", "pack.txt"] {
            assert!(
                archive.by_name(name).is_ok(),
                "{} misses {name}",
                bundled.name
            );
        }
        assert!(
            ALL[..i]
                .iter()
                .all(|other| other.file_name != bundled.file_name),
            "{} shares its file name",
            bundled.name
        );
        let path =
            std::env::temp_dir().join(format!("oxide-bundled-{}-{i}.zip", std::process::id()));
        std::fs::write(&path, bundled.zip)?;
        let mut missing = Atlas::preview();
        missing.missing_textures = true;
        let result = missing.with_pack(&path);
        std::fs::remove_file(&path)?;
        assert!(
            !result?.missing_textures,
            "{} has no usable terrain",
            bundled.name
        );
    }
    Ok(())
}

#[test]
fn bundled_packs_are_pinned_after_default() {
    let atlas = Atlas::preview();
    let other = TexturePack::custom("a.zip".into(), None, &atlas.pack_icons[1]);
    // A copy the folder scan found is replaced by the pinned entry.
    let mut installed = TexturePack::custom(LEGACYPACK.path(), None, &atlas.pack_icons[1]);
    installed.stamp = Some((1, std::time::SystemTime::UNIX_EPOCH));
    let mut packs = vec![TexturePack::default_pack(&atlas), other.clone(), installed];
    pin(&mut packs, &atlas, &[]);
    let names: Vec<_> = packs.iter().map(|p| p.name.as_str()).collect();
    let mut expected = vec!["Default"];
    expected.extend(ALL.iter().map(|bundled| bundled.file_name));
    expected.push("a.zip");
    assert_eq!(names, expected);
    assert!(packs[1..=ALL.len()].iter().all(|p| p.stamp.is_none()));
    // Without the default pack, the bundled packs lead the list.
    let mut packs = vec![other];
    pin(&mut packs, &atlas, &[]);
    assert_eq!(packs[0].name, ALL[0].file_name);
    assert_eq!(packs.len(), ALL.len() + 1);
}

#[test]
fn legacypack_entry() {
    let atlas = Atlas::preview();
    let pack = LEGACYPACK.entry(&atlas, &[]);
    assert_eq!(pack.name, "Legacypack 2026 32x.zip");
    assert_eq!(pack.description[0], "§3@Legacybeta on YouTube!");
    assert_eq!(pack.description[1], "§e2026 update 2.");
    assert!(find(&LEGACYPACK.path()).is_some_and(|found| std::ptr::eq(found, &LEGACYPACK)));
    assert!(find(Path::new("elsewhere.zip")).is_none());
}
