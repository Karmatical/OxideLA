use super::*;
use crate::entities::Update;
#[test]
fn labels_obey_visibility_rules() -> anyhow::Result<()> {
    let now = Instant::now();
    let mut entities = Entities::default();
    entities.apply(
        Update::Spawn {
            id: 1,
            kind: Kind::Player("Test".into()),
            position: DVec3::ZERO,
            yaw: 0.,
            pitch: 0.,
            metadata: Default::default(),
        },
        now,
    )?;
    let build_at =
        |entities: &Entities, z| build(entities, now, DVec3::new(0., 0., z), -Vec3::Z, &[6; 256]);
    let (ghost, visible) = build_at(&entities, 4.);
    assert!(!ghost.indices.is_empty() && !visible.indices.is_empty());
    assert_eq!(ghost.indices.len(), visible.indices.len() + 6);
    assert!(
        visible
            .vertices
            .iter()
            .all(|v| v.position.iter().all(|x| x.is_finite()))
    );
    assert!(build_at(&entities, 64.).0.indices.is_empty());
    entities.tracked.get_mut(&1).unwrap().metadata.insert(0, 2);
    let (ghost, visible) = build_at(&entities, 4.);
    assert!(ghost.indices.is_empty());
    assert!(!visible.indices.is_empty());
    assert!(
        visible
            .vertices
            .iter()
            .filter(|v| v.mode == 13.)
            .all(|v| v.shade == 0.125)
    );
    assert!(build_at(&entities, 32.).1.indices.is_empty());
    entities
        .tracked
        .get_mut(&1)
        .unwrap()
        .metadata
        .insert(0, 0x20);
    assert!(build_at(&entities, 4.).1.indices.is_empty());
    Ok(())
}
