use super::*;
use crate::{block, decoration::tests::Area, generation::Generator};

fn set(area: &mut Area, p: IVec3, id: u8) {
    let old = column_height(area.chunk(key(p)), p);
    area.chunk_mut(key(p)).set_block(p, id, 0);
    block_changed(area, p, id, old);
}

#[test]
fn light_spreads_under_roofs() {
    let generator = Generator::new(173);
    let mut area = Area::new(&generator);
    for x in -1..=1 {
        for z in -1..=1 {
            area.load((x, z));
        }
    }
    let ground = (4..=12)
        .flat_map(|x| (4..=12).map(move |z| IVec3::new(x, 0, z)))
        .map(|p| column_height(area.chunk((0, 0)), p))
        .max()
        .unwrap();
    let roof = ground + 2;
    for x in 7..=9 {
        for z in 7..=9 {
            set(&mut area, IVec3::new(x, roof, z), block::STONE);
        }
    }
    let under = IVec3::new(8, roof - 1, 8);
    assert_eq!(
        area.chunk((0, 0)).get_sky_light(under),
        0,
        "only the column is relit at once"
    );
    set(&mut area, IVec3::new(8, roof + 1, 8), block::GLOWSTONE);
    drain(&mut area);
    // Open sky two blocks to the side gives 15, then one less per block inward.
    assert_eq!(area.chunk((0, 0)).get_sky_light(under), 13);
    assert_eq!(area.chunk((0, 0)).get_sky_light(under - IVec3::X), 14);
    let above = IVec3::new(8, roof + 2, 8);
    assert_eq!(area.chunk((0, 0)).get_block_light(above), 14);
    // Four blocks from the glowstone.
    assert_eq!(
        area.chunk((0, 0))
            .get_block_light(above + IVec3::new(2, 0, 1)),
        11
    );
    assert!(area.light_queue().0.is_empty());
}
