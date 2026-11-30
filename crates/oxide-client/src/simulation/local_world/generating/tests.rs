use super::*;

#[test]
fn worker_matches_game_thread() {
    let generator = Arc::new(Generator::new(173));
    let mut generating = Generating::new();
    assert!(generating.ask(&generator, (3, -2)));
    assert!(generating.waiting((3, -2)));
    let start = Instant::now();
    while !generating.made_by(&generator, (3, -2)) {
        assert!(start.elapsed() < Duration::from_secs(60), "never made");
        std::thread::yield_now();
        generating.collect();
    }
    let made = generating.take(&generator, (3, -2)).expect("made");
    let here = generator.chunk(3, -2);
    assert!(made.block[..] == here.block[..] && made.metadata.inner == here.metadata.inner);
    // A chunk made for another dimension's generator isn't used.
    let nether = Arc::new(Generator::nether(173));
    assert!(generating.ask(&generator, (0, 0)));
    while generating.waiting((0, 0)) {
        std::thread::yield_now();
        generating.collect();
    }
    assert!(generating.take(&nether, (0, 0)).is_none());
}
