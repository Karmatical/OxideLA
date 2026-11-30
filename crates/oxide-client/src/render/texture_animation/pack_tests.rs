use super::*;
use std::io::{Cursor, Write};

fn archive(entries: &[(&str, u32, u32)]) -> zip::ZipArchive<Cursor<Vec<u8>>> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, width, frames) in entries {
        let pixels = image::RgbaImage::from_fn(*width, width * frames, |x, y| {
            image::Rgba([x as u8, (y / width) as u8, 17, 255])
        });
        let mut png = Cursor::new(Vec::new());
        pixels.write_to(&mut png, image::ImageFormat::Png).unwrap();
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&png.into_inner()).unwrap();
    }
    zip::ZipArchive::new(Cursor::new(writer.finish().unwrap().into_inner())).unwrap()
}

#[test]
fn legacy_strips_animate_and_override() {
    let mut zip = archive(&[
        ("anim/custom_water_flowing.png", 16, 3),
        ("custom_terrain_206.png", 32, 2),
        ("anim/custom_item_54.png", 16, 2),
    ]);
    let animations = load_pack(&mut zip, 32, 64).unwrap();
    assert_eq!(animations.len(), 3);
    let flow = &animations[0];
    assert_eq!(flow.tiles, [206, 207, 222, 223]);
    assert_eq!(flow.size(), 32);
    assert_eq!(flow.frame(0).len(), 32 * 32 * 4);
    assert_eq!(&flow.frame(0)[..8], &[0, 0, 17, 255, 0, 0, 17, 255]);
    assert_eq!(flow.frame(1)[1], 1);
    assert_eq!(flow.frame(2)[1], 2);
    assert_eq!(flow.frame(3), flow.frame(0));
    assert_eq!(animations[1].tiles, [206]);
    assert!(animations[2].items);
    assert_eq!(animations[2].size(), 64);
}

#[test]
fn single_frame_strips_stay_still() {
    let mut zip = archive(&[("anim/custom_portal.png", 16, 1)]);
    // A valid single-frame strip is supported too.
    assert_eq!(load_pack(&mut zip, 16, 16).unwrap()[0].frame(99)[1], 0);
}
