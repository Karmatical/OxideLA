use super::*;

fn builder(widths: &[u8; 256]) -> Builder<'_> {
    Builder {
        mesh: Mesh::default(),
        scale: 1.,
        glyph_widths: widths,
    }
}

#[test]
fn list_centers_or_scrolls() {
    // The world list fills the Options panel on a 320x240 screen: panel at
    // 108 wide 96 (nav 96 + insets), list 194 wide from the panel's top edge
    // (no header), 48px cards. One card in a 224px view: content 48, overrun
    // -176, bind -88.
    let l = Layout::worlds(320., 240., 1);
    assert_eq!(l.bind(0.), -88.);
    assert_eq!(l.row_at([200., 6. + 4. + 88. + 10.], 0.), Some(0));
    assert_eq!(l.row_at([200., 40.], 0.), None);
    assert_eq!(
        l.row_at([40., 100.], 0.),
        None,
        "outside the 220 wide column"
    );
    let l = Layout::worlds(320., 240., 10);
    assert_eq!(l.bind(1000.), 256.);
    let mut slots = Slots::default();
    assert!(matches!(
        slots.press(&l, [200., 46.]),
        Press::Slot(0, false)
    ));
    assert!(matches!(slots.press(&l, [200., 46.]), Press::Slot(0, true)));
    // Dragging the list up by 50 scrolls 50 on; dragging the thumb moves it faster.
    slots.drag(&l, 10.);
    assert_eq!(slots.scrolled, 36.);
    slots.release();
    slots.press(&l, [l.middle() + 126., 60.]);
    slots.drag(&l, 70.);
    assert!(slots.scrolled > 36.);
}

#[test]
fn statistics_formatted_like_beta() {
    assert_eq!(grouped(1234567), "1,234,567");
    assert_eq!(grouped(999), "999");
    assert_eq!(time(100), "5.0 s");
    assert_eq!(time(20 * 90), "1.50 m");
    assert_eq!(time(20 * 3600 * 36), "1.50 d");
    assert_eq!(distance(40), "40 cm");
    assert_eq!(distance(12345), "123.45 m");
    assert_eq!(distance(250_000), "2.50 km");
    assert_eq!(date(0).len(), date(0).trim().len());
    assert_eq!(
        civil(951_782_400 + 3600 * 13 + 60 * 7),
        (2000, 2, 29, 13, 7)
    );
}

#[test]
fn item_stats_sort_by_column() {
    let mut values = BTreeMap::new();
    // Mined dirt (grass counts as dirt), stone and logs; a crafted and used pickaxe.
    values.insert(MINED + 3, 7);
    values.insert(MINED + 1, 40);
    values.insert(MINED + 17, 12);
    values.insert(CRAFTED + 270, 2);
    values.insert(USED + 270, 31);
    values.insert(CRAFTED + 91, 3);
    let mut stats = Stats::new(&values);
    let ids = |rows: &[Row]| rows.iter().map(|r| r.id).collect::<Vec<_>>();
    assert_eq!(
        ids(&stats.blocks),
        [1, 3, 17, 86],
        "the lantern's crafting shows by the pumpkin"
    );
    assert_eq!(
        stats.blocks[0].values,
        [Some(0), Some(0), Some(40)],
        "a furnace makes stone"
    );
    assert_eq!(
        stats.blocks[1].values,
        [None, Some(0), Some(7)],
        "nothing makes dirt"
    );
    assert_eq!(stats.blocks[3].values[0], Some(3));
    assert_eq!(ids(&stats.items), [270]);
    assert_eq!(stats.items[0].values, [Some(0), Some(2), Some(31)]);
    assert_eq!(counted_as(2), 3);
    // Blocks, by times mined: most first, then least first, then by id again.
    stats.tab = 1;
    assert!(stats.header(190.));
    assert_eq!(ids(&stats.blocks), [1, 17, 3, 86]);
    assert!(stats.header(190.));
    assert_eq!(ids(&stats.blocks), [86, 3, 17, 1]);
    assert!(stats.header(190.));
    assert_eq!(ids(&stats.blocks), [1, 3, 17, 86]);
    assert!(!stats.header(120.), "between the columns");
    // By times crafted, blocks nothing crafts go last.
    assert!(stats.header(80.));
    assert_eq!(ids(&stats.blocks), [86, 1, 3, 17]);
    let widths = [6; 256];
    let mut b = builder(&widths);
    stats.draw(&mut b, 320., 240., [0.; 2]);
    // The stats header slots name their layer in the tile field (mode 48).
    assert!(b
        .mesh
        .vertices
        .iter()
        .any(|v| v.mode == 48. && v.tile == SLOT_LAYER));
}

#[test]
fn achievement_map_drags_to_edges() {
    let widths = [6; 256];
    let mut done = [false; 16];
    done[0] = true;
    let mut map = Map::new(done);
    let mut b = builder(&widths);
    let (x0, y0) = Map::corner(427., 240.);
    // The first achievement opens at the middle of the view: point at it.
    let on_first = [x0 + 16. + 82. + 10., y0 + 17. + 70. + 10.];
    assert_eq!(map.draw(&mut b, 427., 240., on_first), Some(0));
    // Everything drawn before the frame's four corners was cut to the opening.
    let frame = b.mesh.vertices.len() - 4;
    for &i in b.mesh.indices.iter().filter(|&&i| (i as usize) < frame) {
        let v = &b.mesh.vertices[i as usize];
        assert!(v.position[0] >= x0 + 16. - 1e-3 && v.position[0] <= x0 + 240. + 1e-3);
        assert!(v.position[1] >= y0 + 17. - 1e-3 && v.position[1] <= y0 + 172. + 1e-3);
    }
    map.draw_over(&mut b, 427., 240., on_first, Some(0), "E");
    // Dragged far down and right, the map stops at its least corner.
    map.press(on_first, 427., 240.);
    for step in 1..40 {
        map.drag(
            [
                on_first[0] + step as f32 * 5.,
                on_first[1] + step as f32 * 3.,
            ],
            427.,
            240.,
        );
    }
    map.release();
    assert_eq!(map.at[0], MAP_LEAST[0]);
    assert!(
        map.at[1] > MAP_LEAST[1],
        "the pointer left the opening first"
    );
    assert!(map.open(1) && !map.open(2));
    assert_eq!(
        wrapped(&b, "Attack a tree until a block of wood pops out", 120.).len(),
        3
    );
}
