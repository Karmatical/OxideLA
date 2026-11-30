use super::*;
#[test]
fn gains_match_measured_openal_soft_1151() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../data/vanilla-openal-panning.json"
    ))
    .unwrap();
    for case in oracle["cases"].as_array().unwrap() {
        let p = DVec3::from_array(std::array::from_fn(|i| {
            case["position"][i].as_f64().unwrap()
        }));
        for yaw in [0_f32, 35., 90., 180., 270.] {
            let radians = f64::from(yaw.to_radians());
            let rotated = DVec3::new(
                p.x * radians.cos() - p.z * radians.sin(),
                p.y,
                p.x * radians.sin() + p.z * radians.cos(),
            );
            let g = gains();
            update(&g, rotated, DVec3::ZERO, yaw);
            for i in 0..2 {
                let actual = f32::from_bits(g[i].load(Ordering::Relaxed));
                let expected = case["gains"][i].as_f64().unwrap() as f32;
                assert!(
                    (actual - expected).abs() < 0.0005,
                    "{p:?} yaw={yaw}, channel {i}: {actual} vs {expected}"
                );
            }
        }
    }
}

#[test]
fn stereo_keeps_channels() {
    let source = rodio::buffer::SamplesBuffer::new(2, 44100, vec![0.25, -0.5, 0.75, 1.]);
    let g = gains();
    update(&g, DVec3::X, DVec3::ZERO, 0.);
    assert_eq!(
        Stereo::new(source, g).collect::<Vec<_>>(),
        vec![0.25, -0.5, 0.75, 1.]
    );
}
#[test]
fn yaw_keeps_distance_gain() {
    let g = gains();
    update(&g, DVec3::NEG_X, DVec3::ZERO, 0.);
    assert_eq!(f32::from_bits(g[1].load(Ordering::Relaxed)), 1.);
    assert_eq!(f32::from_bits(g[0].load(Ordering::Relaxed)), 0.);
    update(&g, DVec3::NEG_X, DVec3::ZERO, 180.);
    assert!(f32::from_bits(g[0].load(Ordering::Relaxed)) > 0.999);
}
