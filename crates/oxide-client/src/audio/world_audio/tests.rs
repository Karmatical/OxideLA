use super::*;
#[test]
fn rain_audio_obeys_roofs_and_weather() {
    let mut terrain = crate::weather::test_world();
    let viewer = DVec3::new(8., 67., 8.);
    let collect = |frames, dt| {
        let mut audio = WorldAudio::default();
        (0..frames)
            .flat_map(|_| audio.advance(dt, &terrain, None, viewer, (1., true)))
            .filter(|s| s.name == "ambient.weather.rain")
            .collect::<Vec<_>>()
    };
    let rain = collect(20, 0.05);
    assert!(!rain.is_empty());
    assert_eq!(rain, collect(60, 1. / 60.));
    assert!(rain.iter().all(|s| s.volume == 0.2 && s.pitch == 1.));
    let mut audio = WorldAudio::default();
    assert!(
        audio
            .advance(0.25, &terrain, None, viewer, (0., true))
            .is_empty()
    );
    for x in -8..24 {
        for z in -8..24 {
            terrain.set_remote_block(IVec3::new(x, 70, z), 1, 0);
        }
    }
    let sheltered: Vec<_> = (0..20)
        .flat_map(|_| audio.advance(0.05, &terrain, None, viewer, (1., true)))
        .collect();
    assert!(!sheltered.is_empty());
    assert!(
        sheltered
            .iter()
            .all(|s| s.name == "ambient.weather.rain" && s.volume == 0.1 && s.pitch == 0.5)
    );
    terrain.lighting.dimension = -1;
    assert!(
        audio
            .advance(0.25, &terrain, None, viewer, (1., true))
            .is_empty()
    );
}
#[test]
fn ambient_sounds_follow_retromcp() {
    let mut audio = WorldAudio::default();
    for (id, meta, name, v, p) in [
        (51, 0, "fire.fire", 1.0..2.0, 0.3..1.0),
        (90, 0, "portal.portal", 1.0..1.01, 0.8..1.2),
        (8, 1, "liquid.water", 0.75..1.0, 0.5..1.5),
    ] {
        let mut count = 0;
        for _ in 0..10000 {
            if let Some(sound) = audio.display(id, meta, IVec3::ZERO) {
                assert_eq!(sound.name, name);
                assert!(v.contains(&sound.volume));
                assert!(p.contains(&sound.pitch));
                count += 1;
            }
        }
        assert!(count > 50);
    }
    for _ in 0..1000 {
        assert!(audio.display(9, 0, IVec3::ZERO).is_none());
        assert!(audio.display(9, 8, IVec3::ZERO).is_none());
        assert!(audio.display(10, 0, IVec3::ZERO).is_none());
    }
}
