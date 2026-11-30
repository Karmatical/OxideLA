use super::*;
fn reference() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../../../../../data/vanilla-visual-effects.json"
    ))
    .unwrap()
}
fn compare(mesh: &Mesh, vertices: &serde_json::Value, atlas_uv: bool) {
    let expected = vertices.as_array().unwrap();
    assert_eq!(mesh.vertices.len(), expected.len());
    for (index, (v, row)) in mesh.vertices.iter().zip(expected).enumerate() {
        for i in 0..3 {
            assert!(
                (f64::from(v.position[i]) - row[i].as_f64().unwrap()).abs() < 2e-6,
                "vertex {index}, component {i}"
            );
        }
        if atlas_uv {
            let uv = [
                ((v.tile % 16) as f32 + v.uv[0]) / 16.,
                ((v.tile / 16) as f32 + v.uv[1]) / 16.,
            ];
            for i in 0..2 {
                assert!(
                    (f64::from(uv[i]) - row[i + 3].as_f64().unwrap()).abs() < 2e-7,
                    "vertex {index}, UV {i}"
                );
            }
        }
    }
}
#[test]
fn fire_geometry_matches_java() {
    let data = reference();
    for sample in data["fire"].as_array().unwrap() {
        let yaw = (sample["yaw"].as_f64().unwrap() as f32).to_radians();
        let view = Vec3::new(-yaw.sin(), 0., yaw.cos());
        let mut mesh = Mesh::default();
        entity_fire(
            &mut mesh,
            Vec3::ZERO,
            sample["width"].as_f64().unwrap() as f32,
            sample["height"].as_f64().unwrap() as f32,
            view,
        );
        compare(&mesh, &sample["vertices"], true);
        assert!(mesh.vertices.iter().all(|v| v.shade == 1. && v.mode == 11.));
    }
    let mut overlay = Mesh::default();
    first_person_fire(&mut overlay);
    compare(&overlay, &data["first_person_fire"], true);
}
#[test]
fn pickup_curve_matches_java() {
    let data = reference();
    for sample in data["pickups"].as_array().unwrap() {
        let partial = sample["partial"].as_f64().unwrap() as f32;
        let target = DVec3::new(
            8. + 2. * f64::from(partial),
            3. + f64::from(partial),
            8. + 2. * f64::from(partial),
        );
        let actual = pickup_position(
            DVec3::splat(2.),
            target,
            sample["age"].as_f64().unwrap() as f32 + partial,
        );
        for i in 0..3 {
            assert!((actual[i] - sample["position"][i].as_f64().unwrap()).abs() < 1e-6);
        }
    }
    for sample in data["hud"].as_array().unwrap() {
        let remaining =
            sample["ticks"].as_f64().unwrap() as f32 - sample["partial"].as_f64().unwrap() as f32;
        let [sx, sy] = hotbar_scale(remaining);
        for (i, [x, y]) in [[10., 36.], [26., 36.], [26., 20.], [10., 20.]]
            .into_iter()
            .enumerate()
        {
            let p = [18. + (x - 18.) * sx, 32. + (y - 32.) * sy];
            for (axis, value) in p.into_iter().enumerate() {
                assert!(
                    (f64::from(value) - sample["vertices"][i][axis].as_f64().unwrap()).abs() < 3e-6
                );
            }
        }
    }
}
