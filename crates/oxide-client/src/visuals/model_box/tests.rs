use super::*;
#[test]
fn vertices_and_uvs_match_java() {
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../data/vanilla-model-boxes.json")).unwrap();
    for case in reference["cases"].as_array().unwrap() {
        let vec = |key: &str| {
            Vec3::from_array(std::array::from_fn(|i| {
                case[key][i].as_f64().unwrap() as f32
            }))
        };
        let texture = std::array::from_fn(|i| case["texture"][i].as_u64().unwrap() as u8);
        let faces = cuboid(
            vec("min"),
            vec("size"),
            texture,
            case["inflation"].as_f64().unwrap() as f32,
            case["mirror"].as_bool().unwrap(),
        );
        for (i, face) in faces.iter().enumerate() {
            for j in 0..4 {
                let want = &case["faces"][i][j];
                let position = face.corners[j].to_array();
                for k in 0..3 {
                    assert!((f64::from(position[k]) - want[k].as_f64().unwrap()).abs() < 1e-6);
                }
                let [u, v, w, h] = face.rect.map(f32::from);
                let uv = [(u + face.uv[j][0] * w) / 64., (v + face.uv[j][1] * h) / 32.];
                for k in 0..2 {
                    assert!(
                        (f64::from(uv[k]) - want[k + 3].as_f64().unwrap()).abs() < 1e-7,
                        "UV mismatch: face {i}, corner {j}"
                    );
                }
            }
        }
    }
}
