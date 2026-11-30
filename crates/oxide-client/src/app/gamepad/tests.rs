use super::*;

#[test]
fn taps_between_updates_count_once() {
    let mut state = State::default();
    state.set(A, true);
    state.set(A, false);
    assert_eq!(state.take_held(), A);
    assert_eq!(state.take_held(), 0);
    // A trigger's travel reports again and again while it is held, then lets go.
    state.set(RT, true);
    assert_eq!(state.take_held(), RT);
    state.set(RT, true);
    state.set(RT, false);
    assert_eq!(state.take_held(), 0);
}

#[test]
fn dead_zone_hides_a_worn_stick_and_keeps_full_travel() {
    assert_eq!(past_dead_zone([0.23, -0.2], LEFT_DEAD_ZONE), [0.; 2]);
    assert_eq!(past_dead_zone([1., -1.], RIGHT_DEAD_ZONE), [1., -1.]);
    let half = RIGHT_DEAD_ZONE + (1. - RIGHT_DEAD_ZONE) / 2.;
    let [x, y] = past_dead_zone([half, -half], RIGHT_DEAD_ZONE);
    assert!((x - 0.5).abs() < 1e-6 && (y + 0.5).abs() < 1e-6);
}

#[test]
fn held_direction_steps_five_times_in_a_second() {
    let start = Instant::now();
    let mut repeat = Repeat { held: None };
    let steps = (0..100)
        .filter(|i| {
            repeat
                .update(Some(1_i8), start + Duration::from_millis(i * 10))
                .is_some()
        })
        .count();
    assert_eq!(steps, 5);
    assert_eq!(repeat.update(None, start), None);
    assert_eq!(repeat.update(Some(1), start), Some(1));
}

#[test]
fn dpad_steps_to_the_nearest_target_ahead() {
    let targets = [[10., 10.], [28., 10.], [46., 10.], [10., 28.], [200., 14.]];
    let right = [1., 0.];
    assert_eq!(step([10., 10.], right, &targets), Some([28., 10.]));
    assert_eq!(step([11., 10.], [0., 1.], &targets), Some([10., 28.]));
    assert_eq!(step([46., 10.], right, &targets), Some([200., 14.]));
    // Nothing lies behind the first column.
    assert_eq!(step([10., 10.], [-1., 0.], &targets), None);
}
