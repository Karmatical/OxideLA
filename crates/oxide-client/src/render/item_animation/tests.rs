use super::*;
#[test]
fn instrument_pixels_match_java() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../data/vanilla-instruments.json")).unwrap();
    let atlas = crate::assets::Atlas::load(None, false).unwrap();
    // The Java pixels come from the default pack, downloaded on first launch.
    if atlas.missing_textures {
        eprintln!("Skipped: the default textures have not been downloaded yet");
        return;
    }
    for sample in data["samples"].as_array().unwrap() {
        let mut instruments = Instruments::new(&atlas.ui);
        let kind = sample["kind"].as_u64().unwrap() as usize;
        let spring = if kind == 0 {
            &mut instruments.compass
        } else {
            &mut instruments.clock
        };
        spring.angle = sample["angle"].as_f64().unwrap();
        spring.velocity = sample["velocity"].as_f64().unwrap();
        let frames = instruments
            .advance(0.05, DVec3::ZERO, 90., IVec3::X * 100, 6000, 0)
            .unwrap();
        let expected: Vec<u8> = sample["pixels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u8)
            .collect();
        assert_eq!(
            frames[kind].1, expected,
            "kind {kind}, angle {}",
            sample["angle"]
        );
    }
}
#[test]
fn instruments_follow_spawn_and_time() {
    let atlas = crate::assets::Atlas::load(None, false).unwrap();
    // The Java pixels come from the default pack, downloaded on first launch.
    if atlas.missing_textures {
        eprintln!("Skipped: the default textures have not been downloaded yet");
        return;
    }
    let mut a = Instruments::new(&atlas.ui);
    let mut b = Instruments::new(&atlas.ui);
    let mut first = None;
    let mut second = None;
    for _ in 0..80 {
        first = a.advance(0.05, DVec3::ZERO, 0., IVec3::X * 100, 0, 0);
        second = b.advance(0.05, DVec3::ZERO, 180., IVec3::X * 100, 12000, 0);
    }
    let first = first.unwrap();
    let second = second.unwrap();
    assert_eq!(
        first[0].0,
        crate::hud::item_tile(crate::inventory::ItemStack {
            id: 345,
            count: 1,
            damage: 0
        })
        .unwrap()
    );
    assert_eq!(
        first[1].0,
        crate::hud::item_tile(crate::inventory::ItemStack {
            id: 347,
            count: 1,
            damage: 0
        })
        .unwrap()
    );
    assert_ne!(first[0].1, second[0].1);
    assert_ne!(first[1].1, second[1].1);
    for (index, p) in a.base[1].pixels().enumerate() {
        let [r, g, b, _] = p.0;
        if !(r == b && g == 0 && b > 0) {
            assert_eq!(&first[1].1[index * 4..index * 4 + 4], &p.0);
        }
    }
}

/// A synthetic HD pack: a grey compass, and a clock whose face is the magenta mask.
fn hd_ui(item_side: u32, ui_side: u32, dial_side: u32) -> crate::assets::UiAssets {
    let tile = item_side / 16;
    let mut ui = crate::assets::UiAssets::default();
    let items = image::RgbaImage::from_fn(item_side, item_side, |x, y| {
        let index = y / tile * 16 + x / tile;
        image::Rgba(match index {
            54 => [30, 30, 30, 255],
            70 => [255, 0, 255, 255],
            _ => [0, 0, 0, 0],
        })
    });
    ui.item_size = [item_side; 2];
    ui.layers[2] = image::imageops::resize(
        &items,
        ui_side,
        ui_side,
        image::imageops::FilterType::Nearest,
    );
    let dial = image::RgbaImage::from_fn(dial_side, dial_side, |x, _| {
        image::Rgba(if x < dial_side / 2 {
            [0, 200, 0, 255]
        } else {
            [0, 0, 200, 255]
        })
    });
    ui.layers[13] = image::imageops::resize(
        &dial,
        ui_side,
        ui_side,
        image::imageops::FilterType::Nearest,
    );
    ui
}

#[test]
fn hd_packs_keep_their_sprites_and_resolution() {
    // 32x (Legacypack), 128x (Sphax) and an odd 24x, with the UI array larger than the items.
    for (item_side, ui_side, dial_side) in [(512, 512, 64), (2048, 4096, 256), (384, 1024, 48)] {
        let ui = hd_ui(item_side, ui_side, dial_side);
        let mut instruments = Instruments::new(&ui);
        let side = item_side / 16;
        assert_eq!(instruments.tile_size(), side);
        let frames = instruments
            .advance(0.05, DVec3::ZERO, 0., IVec3::X * 100, 6000, 0)
            .unwrap();
        let [(_, compass), (_, clock)] = &frames;
        assert_eq!(compass.len() as u32, side * side * 4);
        assert_eq!(clock.len() as u32, side * side * 4);
        let count = |pixels: &[u8], colour: [u8; 4]| {
            pixels.chunks(4).filter(|p| *p == colour).count() as u32
        };
        // The pack's frame shows around a needle drawn at the pack's scale.
        assert!(count(compass, [30, 30, 30, 255]) > side * side / 2);
        // Vanilla's red half covers 3 rows at this angle; the pack's spans as many of its own.
        let red = count(compass, [255, 20, 20, 255]);
        assert!(red >= 3 * side / 16, "{side}x needle: {red} texels");
        // The whole magenta face is replaced by the pack's dial.
        assert_eq!(count(clock, [255, 0, 255, 255]), 0);
        assert!(count(clock, [0, 200, 0, 255]) > 0);
        assert!(count(clock, [0, 0, 200, 255]) > 0);
    }
}

#[test]
fn reload_switches_packs_and_keeps_the_needles() {
    let mut instruments = Instruments::new(&hd_ui(512, 512, 64));
    instruments.compass.angle = 1.25;
    instruments.reload(&hd_ui(2048, 2048, 256));
    assert_eq!(instruments.tile_size(), 128);
    assert_eq!(instruments.compass.angle, 1.25);
}
