#[test]
#[ignore = "Requires OXIDE_RELEASE_ROOT containing a prepared/extracted release"]
fn bundled_audio_loads_standalone() -> anyhow::Result<()> {
    let root = PathBuf::from(std::env::var_os("OXIDE_RELEASE_ROOT").expect("OXIDE_RELEASE_ROOT"));
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("RESOURCE_MANIFEST.json"))?)?;
    let audio = manifest["audioFiles"]
        .as_object()
        .expect("audioFiles manifest");
    assert_eq!(audio.len(), 224);
    let portable = root.join("audio/resources");
    let roots =
        preferred_roots(Some(&portable), None).expect("bundled resources must be discovered");
    assert_eq!(roots, vec![portable.clone()]);
    assert!(!clips(&roots, "random.click").is_empty());
    assert!(!clips(&roots, "step.stone").is_empty());
    assert_eq!(music(&portable).len(), 12);
    assert!(record(&roots, "13").is_some());
    assert!(record(&roots, "cat").is_some());
    for name in audio.keys() {
        let mut decoder = crate::legacy_vorbis::Vorbis::new(std::io::BufReader::new(
            std::fs::File::open(root.join(name))?,
        ))?;
        assert!(decoder.next().is_some(), "Bundled clip must decode: {name}");
    }
    Ok(())
}
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
#[test]
fn supplied_pack_is_exclusive() {
    let portable = Fixture::new();
    let saved = Fixture::new();
    portable.file("newsound/random/click.ogg", b"supplied");
    saved.file("newsound/random/click.ogg", b"other");
    saved.file("newsound/random/bow.ogg", b"wrong fallback");
    let roots = preferred_roots(Some(&portable.0), Some(&saved.0)).unwrap();
    assert_eq!(clips(&roots, "random.click"), vec![b"supplied".to_vec()]);
    assert!(clips(&roots, "random.bow").is_empty());
}

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "oxide-audio-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn resource_routes_and_variants_match_java() {
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../data/vanilla-block-audio.json")).unwrap();
    let f = Fixture::new();
    for folder in ["newsound", "sound", "sounds", "sound3"] {
        for group in ["gravel", "wood", "grass"] {
            for variant in 1..=4 {
                let relative = format!("{folder}/step/{group}{variant}.ogg");
                f.file(&relative, relative.as_bytes());
            }
        }
    }
    for group in oracle["groups"].as_array().unwrap() {
        let pool = clips(std::slice::from_ref(&f.0), group["name"].as_str().unwrap());
        assert_eq!(pool.len(), group["size"].as_u64().unwrap() as usize);
        let mut random = crate::biome::JavaRandom::new(173);
        for expected in group["sequence"].as_array().unwrap() {
            assert_eq!(
                pool[random.int(pool.len() as u32)],
                expected.as_str().unwrap().as_bytes()
            );
        }
    }
    f.file("sound3/step/onlymodern1.ogg", b"wrong era");
    assert!(clips(std::slice::from_ref(&f.0), "step.onlymodern").is_empty());
}

#[test]
fn pool_accepts_numbered_variants_and_wav() {
    let f = Fixture::new();
    for name in [
        "sound/mob/test.ogg",
        "sound/mob/test5.ogg",
        "sound/mob/test12.wav",
    ] {
        f.file(name, name.as_bytes());
    }
    f.file("sound/mob/testing1.ogg", b"wrong group");
    let roots = vec![f.0.clone()];
    assert_eq!(clips(&roots, "mob.test").len(), 3);
    f.file("streaming/cat.ogg", b"record");
    assert_eq!(record(&roots, "cat"), Some(f.0.join("streaming/cat.ogg")));
}

#[test]
fn windows_appdata_works_without_home() {
    let f = Fixture::new();
    f.file(
        "Roaming/.minecraft/resources/newsound/random/click.ogg",
        b"click",
    );
    let track = f.file("Roaming/.minecraft/resources/newmusic/piano1.ogg", b"music");
    let roots = discover_with(None, None, |key| {
        (key == "APPDATA").then(|| f.0.join("Roaming").into_os_string())
    });
    assert_eq!(clips(&roots, "random.click"), vec![b"click".to_vec()]);
    assert_eq!(music(&roots[0]), vec![track]);
}

#[test]
fn portable_multimc_finds_resources() {
    let f = Fixture::new();
    // A music folder beside the launcher is unrelated to Minecraft.
    f.file("music/unrelated.ogg", b"unrelated");
    let game = f.0.join("MultiMC/instances/Vanilla 173/.minecraft");
    f.file(
        "MultiMC/instances/Vanilla 173/.minecraft/resources/newsound/step/stone1.ogg",
        b"instance",
    );
    f.file(
        "MultiMC/assets/virtual/legacy/sound/step/stone1.ogg",
        b"shared",
    );
    f.file(
        "MultiMC/assets/virtual/legacy/sound/random/click.ogg",
        b"fallback",
    );
    let track = f.file("MultiMC/assets/virtual/legacy/music/calm1.ogg", b"music");
    let roots = discover_with(None, Some(&game), |_| None);
    assert_eq!(clips(&roots, "step.stone"), vec![b"instance".to_vec()]);
    assert_eq!(clips(&roots, "random.click"), vec![b"fallback".to_vec()]);
    assert!(roots.iter().any(|root| music(root) == vec![track.clone()]));
    assert!(!roots.contains(&f.0));
}

#[test]
fn explicit_resources_beat_windows_defaults() {
    let f = Fixture::new();
    f.file("explicit/sounds/step/grass1.ogg", b"explicit");
    f.file(
        "Roaming/.minecraft/resources/sound/step/grass1.ogg",
        b"default",
    );
    let explicit = f.0.join("explicit");
    let roots = discover_with(Some(&explicit), None, |key| {
        (key == "APPDATA").then(|| f.0.join("Roaming").into_os_string())
    });
    assert_eq!(clips(&roots, "step.grass"), vec![b"explicit".to_vec()]);
}

#[test]
fn missing_sounds_come_from_launchers() {
    let f = Fixture::new();
    f.file(
        "Roaming/.minecraft/resources/newsound/random/click.ogg",
        b"click",
    );
    f.file(
        "Roaming/PrismLauncher/instances/a1.2.1/minecraft/resources/newsound/tile/piston/out.ogg",
        b"alpha",
    );
    f.file(
        "Roaming/PrismLauncher/instances/b1.7.3/minecraft/resources/newsound/tile/piston/out.ogg",
        b"beta",
    );
    f.file(
        "Roaming/.betacraft/default instance/resources/newsound/note/harp.ogg",
        b"harp",
    );
    let roots = discover_with(None, None, |key| {
        (key == "APPDATA").then(|| f.0.join("Roaming").into_os_string())
    });
    assert_eq!(clips(&roots, "random.click"), vec![b"click".to_vec()]);
    assert_eq!(clips(&roots, "tile.piston.out"), vec![b"beta".to_vec()]);
    assert_eq!(clips(&roots, "note.harp"), vec![b"harp".to_vec()]);
}

#[test]
fn linux_legacy_paths_and_missing_resources() {
    let f = Fixture::new();
    assert!(discover_with(None, None, |_| None).is_empty());
    f.file(
        ".local/share/PrismLauncher/assets/virtual/legacy/sound/dig/stone1.ogg",
        b"linux",
    );
    let roots = discover_with(None, None, |key| {
        (key == "HOME").then(|| f.0.clone().into_os_string())
    });
    assert_eq!(clips(&roots, "dig.stone"), vec![b"linux".to_vec()]);
    assert!(clips(&roots, "missing.sound").is_empty());
}
