use super::*;
#[test]
fn portal_and_flame_bytes_match_java() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../data/vanilla-animated-textures.json"
    ))
    .unwrap();
    let portal: Vec<Vec<u8>> = serde_json::from_value(data["portal"].clone()).unwrap();
    for (i, (got, want)) in portal_frames().iter().zip(&portal).enumerate() {
        assert_eq!(got, want, "portal frame {i}");
    }
    for (i, sample) in data["fire"].as_array().unwrap().iter().enumerate() {
        let mut fire = Fire::new(173);
        fire.cells = serde_json::from_value::<Vec<f32>>(sample["initial"].clone())
            .unwrap()
            .try_into()
            .unwrap();
        fire.advance();
        let want: Vec<u8> = serde_json::from_value(sample["pixels"].clone()).unwrap();
        assert_eq!(fire.pixels(), want, "fire state {i}");
    }
}
#[test]
fn fire_and_portal_animate_and_scale() {
    let mut animation = Animated::default();
    for tile in [14, 31, 47] {
        let before = animation.pixels(tile, 16);
        for _ in 0..4 {
            animation.advance();
        }
        assert_ne!(before, animation.pixels(tile, 16));
        let scaled = animation.pixels(tile, 32);
        let native = animation.pixels(tile, 16);
        for y in 0..32 {
            for x in 0..32 {
                let i = (y * 32 + x) * 4;
                let j = (y / 2 * 16 + x / 2) * 4;
                assert_eq!(&scaled[i..i + 4], &native[j..j + 4]);
            }
        }
    }
}
