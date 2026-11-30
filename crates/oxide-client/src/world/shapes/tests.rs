use super::*;
#[test]
fn selection_differs_from_collision() {
    let p = IVec3::new(-1, 64, 0);
    assert_eq!(selection(p, SLAB, 0).unwrap().size().y, 0.5);
    assert_ne!(selection(p, WOOD_DOOR, 0), selection(p, WOOD_DOOR, 4));
    assert_eq!(selection(p, WOOD_STAIR, 0).unwrap().size(), DVec3::ONE);
    assert_eq!(collision(p, WOOD_STAIR, 0).len(), 2);
    assert!(collision(p, TORCH, 5).next().is_none());
    assert!(selection(p, TORCH, 5).unwrap().size().x < 0.21);
    assert_eq!(selection(p, CACTUS, 0).unwrap().size().y, 1.);
    assert_eq!(collision(p, CACTUS, 0).next().unwrap().size().y, 0.9375);
    assert!(selection(p, FIRE, 0).is_none());
    assert!(selection(p, WATER_STILL, 0).is_none());
    assert_eq!(selection(p, LADDER, 2).unwrap().size().z, 0.125);
}
