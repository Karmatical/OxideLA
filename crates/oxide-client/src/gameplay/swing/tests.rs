use super::*;
#[test]
fn held_clicks_follow_java_delays() {
    for (miss, expected) in [(false, vec![0, 5, 10, 15, 20]), (true, vec![0, 10, 20])] {
        let mut clicks = Clicks::default();
        assert!(clicks.left_click(miss));
        let mut actual = vec![0];
        for tick in 1..=20 {
            if clicks.tick(true, miss) {
                actual.push(tick);
            }
        }
        assert_eq!(actual, expected);
        clicks.tick(false, miss);
        assert!(clicks.can_mine());
    }
}
#[test]
fn swing_ticks_match_java() {
    let mut state = Swing::default();
    let mut scenario = "";
    let mut tick = 0;
    let mut count = 0;
    for line in include_str!("../../../../../data/vanilla-swing.csv")
        .lines()
        .skip(1)
    {
        let c: Vec<_> = line.split(',').collect();
        if c[0] != scenario {
            state = Swing::default();
            state.start();
            scenario = c[0];
            tick = 0;
        }
        let next: u32 = c[1].parse().unwrap();
        if tick != next {
            if (scenario == "restart" && next == 4)
                || (scenario == "held" && (next == 6 || next == 11))
            {
                state.start();
            }
            state.tick();
            tick = next;
        }
        assert_eq!(state.counter, c[2].parse::<i16>().unwrap());
        assert_eq!(state.active, c[3].parse::<bool>().unwrap());
        for (actual, column) in [
            (state.previous, 4),
            (state.current, 5),
            (state.sample(c[6].parse().unwrap()), 7),
        ] {
            assert!(
                (actual - c[column].parse::<f32>().unwrap()).abs() < 1e-7,
                "{line}: {actual}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 156);
}
