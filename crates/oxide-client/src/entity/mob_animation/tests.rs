use super::*;
#[test]
fn wet_wolf_shakes_and_tilts_head() {
    let mut wolf = MobAnimation::default();
    // Wet, it waits; the server's status 8 starts the shake once it's out.
    wolf.tick_wolf(true);
    wolf.start_shake();
    assert_eq!(wolf.wolf_shade(0.), Some(0.75));
    let mut swayed = 0_f32;
    let mut ticks = 0;
    while wolf.shaking {
        wolf.tick_wolf(false);
        swayed = swayed.max(wolf.shake_angle(1., 0.).abs());
        ticks += 1;
    }
    assert_eq!(
        ticks, 42,
        "prevTimeWolfIsShaking reaches 2 on the 42nd tick"
    );
    assert!(swayed > 0.3, "{swayed}");
    assert_eq!((wolf.wolf_shade(0.), wolf.shake_angle(1., 0.)), (None, 0.));
    // getInterestedAngle eases in by 0.4 a tick to 0.15 pi.
    wolf.mirror_wolf(true, (0., 0.), false);
    assert!((wolf.interest_angle(1.) - 0.4 * 0.15 * std::f32::consts::PI).abs() < 1e-6);
    for _ in 0..40 {
        wolf.mirror_wolf(true, (0., 0.), false);
    }
    assert!((wolf.interest_angle(1.) - 0.15 * std::f32::consts::PI).abs() < 1e-5);
}
#[test]
fn slime_squish_decays() {
    let mut state = MobAnimation::default();
    state.tick(55, DVec3::ZERO, false, true, 0.);
    state.tick(55, DVec3::Y * 0.1, false, false, 0.);
    assert!((state.squish(1.) - 0.6).abs() < 1e-6);
    state.tick(55, -DVec3::Y * 0.1, false, true, 0.);
    assert!((state.squish(1.) + 0.3).abs() < 1e-6);
    state.tick(55, DVec3::ZERO, false, true, 0.);
    assert!((state.squish(1.) + 0.18).abs() < 1e-6);
}
#[test]
fn squid_pulse_and_dry_pose() {
    let mut state = MobAnimation::default();
    let mut maximum = 0_f32;
    for _ in 0..31 {
        state.tick(94, DVec3::Z * 0.02, true, false, 0.);
        maximum = maximum.max(state.squid(1.)[0]);
    }
    assert!(maximum > 0.7);
    assert_eq!(state.squid(1.)[0], 0.);
    for _ in 0..200 {
        state.tick(94, DVec3::ZERO, false, false, 0.);
    }
    assert!(state.squid(1.)[1] < -1.5);
}
