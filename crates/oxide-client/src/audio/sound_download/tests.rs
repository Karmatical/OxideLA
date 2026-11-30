use super::*;

fn item(key: &str, size: &str) -> String {
    format!(
        "<Contents><Key>{key}</Key><LastModified>2011-07-08T20:25:08.000Z</LastModified>\
         <Size>{size}</Size><MD5>f04c3aa89e0a6fe3e3b7ab89ff871288</MD5></Contents>"
    )
}

#[test]
fn listing_keeps_only_playable_audio() {
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ListBucketResult><Name>MinecraftResources</Name>\
         <IsTruncated>false</IsTruncated>{}{}{}{}{}{}</ListBucketResult>",
        item("newmusic/hal4.ogg", "2558252"),
        item("newsound/mob/wolf/howl1.ogg", "16994"),
        item("streaming/13.ogg", "100"),
        item("streaming/where are we now.mus", "100"),
        item("pe/terrain.png", "100"),
        item("sound/step/wood3.ogg", "0"),
    );
    let keys: Vec<_> = parse_listing(&xml)
        .into_iter()
        .map(|entry| (entry.key, entry.size))
        .collect();
    assert_eq!(
        keys,
        vec![
            ("newmusic/hal4.ogg".to_owned(), 2558252),
            ("newsound/mob/wolf/howl1.ogg".to_owned(), 16994),
            ("streaming/13.ogg".to_owned(), 100),
        ]
    );
}

#[test]
fn listing_cannot_write_outside_the_cache() {
    for key in [
        "../evil.ogg",
        "sound/../../evil.ogg",
        "sound/..\\evil.ogg",
        "sound//evil.ogg",
        "sound/.hidden.ogg",
        "/sound/evil.ogg",
        "C:/sound/evil.ogg",
        "sound/C:evil.ogg",
        "sound/a?b.ogg",
        "sound/a%2e%2e.ogg",
        "sound.ogg",
        "sound/",
    ] {
        assert!(!wanted(key, 10), "{key}");
    }
    assert!(!wanted("sound/big.ogg", MAX_FILE + 1));
    assert!(wanted("music/calm1.ogg", MAX_FILE));
    assert!(wanted("newsound/step/grass 1.ogg", 10));
}

#[test]
fn effects_are_told_apart_from_music() {
    assert!(is_effect("sound/step/wood3.ogg"));
    assert!(is_effect("newsound/random/click.ogg"));
    assert!(!is_effect("newmusic/hal4.ogg"));
    assert!(!is_effect("streaming/cat.ogg"));
}

#[test]
fn present_files_are_not_fetched_again() {
    let root = std::env::temp_dir().join(format!("oxide-sound-download-{}", std::process::id()));
    std::fs::create_dir_all(root.join("sound/step")).unwrap();
    std::fs::write(root.join("sound/step/wood3.ogg"), b"clip").unwrap();
    let entry = Entry {
        key: "sound/step/wood3.ogg".into(),
        size: 4,
    };
    // A matching file is settled without touching the network.
    assert!(!fetch(&root, &agent(), &entry).unwrap());
    std::fs::write(root.join(COMPLETE), SOURCE).unwrap();
    assert!(start(root.clone()).is_none());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "Downloads about 26 MB from the live sound source"]
fn live_download_fills_a_playable_cache() -> anyhow::Result<()> {
    let root =
        std::env::temp_dir().join(format!("oxide-sound-download-live-{}", std::process::id()));
    let (tx, rx) = mpsc::channel();
    let count = download(&root, &tx)?;
    assert!(count > 200, "{count}");
    assert!(rx.try_iter().count() > 1);
    assert!(root.join(COMPLETE).is_file());
    let roots = vec![root.clone()];
    for name in ["random.click", "step.stone", "mob.wolf.howl"] {
        let clips = crate::audio_assets::clips(&roots, name);
        assert!(!clips.is_empty(), "{name}");
        for clip in clips {
            let mut decoder = crate::legacy_vorbis::Vorbis::new(std::io::Cursor::new(clip))?;
            assert!(decoder.next().is_some(), "{name}");
        }
    }
    assert!(crate::audio_assets::music(&root).len() >= 12);
    assert!(crate::audio_assets::record(&roots, "13").is_some());
    assert!(crate::audio_assets::record(&roots, "cat").is_some());
    // A second pass finds everything present.
    assert_eq!(download(&root, &tx)?, count);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
