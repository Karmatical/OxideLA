use super::*;
use std::io::Write;

fn archive(names: &[&str]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for name in names {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"png").unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn manifest(zip: &[u8]) -> Vec<u8> {
    serde_json::json!({ "bundle_sha256": sha256(zip).to_uppercase() })
        .to_string()
        .into_bytes()
}

#[test]
fn sha256_matches_known_digest() {
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn matching_pack_with_terrain_passes() {
    let zip = archive(&["terrain.png", "gui/gui.png"]);
    assert!(check(&zip, &manifest(&zip)).is_ok());
}

#[test]
fn mismatched_or_incomplete_packs_fail() {
    let zip = archive(&["terrain.png"]);
    let other = archive(&["terrain.png", "extra.png"]);
    assert!(check(&other, &manifest(&zip)).is_err());
    let no_terrain = archive(&["gui/gui.png"]);
    assert!(check(&no_terrain, &manifest(&no_terrain)).is_err());
    assert!(check(&zip, b"{}").is_err());
    assert!(check(&zip, b"not json").is_err());
    assert!(check(b"not a zip", &manifest(b"not a zip")).is_err());
}
