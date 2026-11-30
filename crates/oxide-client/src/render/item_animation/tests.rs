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
