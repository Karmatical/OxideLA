use super::*;
#[test]
fn lava_pixels_match_java() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../data/vanilla-lava-furnace.json"
    ))
    .unwrap();
    for sample in data["lava"].as_array().unwrap() {
        let mut lava = Lava::new();
        let n = sample["sample"].as_i64().unwrap() as i32;
        let flowing = sample["flow"].as_bool().unwrap();
        let layer = usize::from(flowing);
        lava.tick = sample["tick"].as_u64().unwrap() as u32;
        for i in 0..256_i32 {
            lava.cells[layer][i as usize] = ((i * 17 + n * 31) % 101) as f32 / 100.;
            lava.heat[layer][i as usize] = ((i * 13 + n * 7) % 31) as f32 / 100.;
            lava.impulse[layer][i as usize] = ((i + n) % 5 - 2) as f32 * 0.1;
        }
        lava.advance();
        let pixels: Vec<u8> = serde_json::from_value(sample["pixels"].clone()).unwrap();
        assert_eq!(
            lava.pixels(flowing, 16),
            pixels,
            "flow={flowing}, state={n}"
        );
    }
}
#[test]
fn layers_animate_and_scale_to_packs() {
    let mut lava = Lava::default();
    let before = [lava.pixels(false, 16), lava.pixels(true, 16)];
    for _ in 0..6 {
        lava.advance();
    }
    for (layer, old) in before.iter().enumerate() {
        let pixels = lava.pixels(layer == 1, 16);
        assert_ne!(*old, pixels);
        assert!(pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        let large = lava.pixels(layer == 1, 32);
        for y in 0..32 {
            for x in 0..32 {
                assert_eq!(
                    &large[(y * 32 + x) * 4..(y * 32 + x + 1) * 4],
                    &pixels[(y / 2 * 16 + x / 2) * 4..(y / 2 * 16 + x / 2 + 1) * 4]
                );
            }
        }
    }
}
