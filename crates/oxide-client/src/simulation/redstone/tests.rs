use super::*;
use crate::{
    biome::JavaRandom,
    block_update::tests::{floor, run},
    decoration::tests::Area,
    generation::Generator,
};

#[test]
fn components_respond_to_power() {
    let generator = Generator::new(0);
    let mut area = Area::new(&generator);
    floor(&mut area);
    let at = |x, z| IVec3::new(x, 64, z);
    {
        let mut w = Blocks::new(&mut area, JavaRandom::new(0), JavaRandom::new(0));
        // Lever, six wire into a block, a torch on its far side, two wire and an iron door.
        w.set_notify(at(7, 2), block::STONE);
        w.set_with_meta(at(11, 2), block::IRON_DOOR, 0);
        w.set_with_meta(at(11, 2) + IVec3::Y, block::IRON_DOOR, 8);
        w.set_with_meta_notify(at(0, 2), block::LEVER, 5);
        for x in (1..=6).chain(9..=10) {
            w.set_notify(at(x, 2), block::REDSTONE);
        }
        w.set_with_meta_notify(at(8, 2), block::REDSTONE_TORCH_LIT, 1);
        // The lit torch powers its wire, which opens the door.
        assert_eq!((w.meta(at(9, 2)), w.meta(at(10, 2))), (15, 14));
        assert_eq!(w.meta(at(11, 2)), 4);
        assert_eq!(w.meta(at(11, 2) + IVec3::Y), 12);
        w.use_block(at(0, 2));
        let strengths: Vec<u8> = (1..=6).map(|x| w.meta(at(x, 2))).collect();
        assert_eq!(strengths, [15, 14, 13, 12, 11, 10]);
        // A repeater set to two redstone ticks between a lever and wire.
        w.set_with_meta_notify(at(0, 6), block::LEVER, 5);
        w.set_with_meta_notify(at(1, 6), block::REPEATER, 1 | 1 << 2);
        w.set_notify(at(2, 6), block::REDSTONE);
        w.use_block(at(0, 6));
        // Powered TNT lights.
        w.set_with_meta_notify(at(0, 10), block::LEVER, 5);
        w.set_notify(at(1, 10), block::TNT);
        w.use_block(at(0, 10));
        assert_eq!(w.id(at(1, 10)), block::AIR);
    }
    // The torch goes out two ticks later, and the door shuts.
    run(&mut area, 1);
    assert_eq!(area.block(at(8, 2)).0, block::REDSTONE_TORCH_LIT);
    run(&mut area, 1);
    assert_eq!(area.block(at(8, 2)).0, block::REDSTONE_TORCH);
    assert_eq!(area.block(at(9, 2)), (block::REDSTONE, 0));
    assert_eq!(area.block(at(11, 2)), (block::IRON_DOOR, 0));
    // The repeater came on after four ticks.
    assert_eq!(area.block(at(2, 6)), (block::REDSTONE, 0));
    run(&mut area, 2);
    assert_eq!(area.block(at(1, 6)).0, block::REPEATER_LIT);
    assert_eq!(area.block(at(2, 6)), (block::REDSTONE, 15));
    // Off again: the wire empties and the torch relights.
    {
        let mut w = Blocks::new(&mut area, JavaRandom::new(0), JavaRandom::new(0));
        w.use_block(at(0, 2));
        assert!((1..=6).all(|x| w.meta(at(x, 2)) == 0));
    }
    run(&mut area, 2);
    assert_eq!(area.block(at(8, 2)).0, block::REDSTONE_TORCH_LIT);
    assert_eq!(area.block(at(11, 2)), (block::IRON_DOOR, 4));
}
