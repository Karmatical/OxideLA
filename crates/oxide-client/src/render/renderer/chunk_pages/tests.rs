use super::*;

fn free(space: &Space) -> Vec<(u32, u32)> {
    space.0.iter().map(|r| (r.start, r.end)).collect()
}

#[test]
fn first_fit_and_coalescing() {
    let mut space = Space::new(100);
    assert_eq!(space.allocate(10), Some(0));
    assert_eq!(space.allocate(20), Some(10));
    assert_eq!(space.allocate(30), Some(30));
    assert_eq!(space.allocate(41), None);
    space.release(10..30);
    assert_eq!(free(&space), [(10, 30), (60, 100)]);
    // The first hole that fits, not the best one.
    assert_eq!(space.allocate(5), Some(10));
    space.release(0..10);
    assert_eq!(free(&space), [(0, 10), (15, 30), (60, 100)]);
    space.release(10..15);
    assert_eq!(free(&space), [(0, 30), (60, 100)]);
    space.release(30..60);
    assert_eq!(free(&space), [(0, 100)]);
    assert_eq!(space.allocate(100), Some(0));
    assert!(free(&space).is_empty());
    assert_eq!(space.allocate(1), None);
    space.release(40..50);
    space.release(20..30);
    space.release(30..40);
    assert_eq!(free(&space), [(20, 50)]);
}

#[test]
fn pages_fit_16_bit_offsets() {
    // The most quads with 16-bit indices: 4 vertices and 6 indices each.
    let quads = (1 << 16) / 4;
    assert!(quads * 4 <= PAGE_VERTICES);
    assert!(quads * 6 / 2 <= PAGE_INDEX_WORDS);
    // Base vertices and u16 first indices stay in range anywhere in a page.
    assert!(i32::try_from(PAGE_VERTICES).is_ok());
    assert!(PAGE_INDEX_WORDS.checked_mul(2).is_some());
    assert_eq!(
        u64::from(PAGE_VERTICES) * VERTEX_BYTES + ORIGIN_TABLE,
        PAGE_VERTEX_BYTES
    );
}
