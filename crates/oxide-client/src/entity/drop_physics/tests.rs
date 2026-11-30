use super::*;
use glam::IVec3;
#[test]
fn webs_slow_and_cactus_touches() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), crate::chunk::Chunk::new());
    terrain.set_remote_block(IVec3::new(4, 10, 4), crate::block::COBWEB, 0);
    terrain.set_remote_block(IVec3::new(8, 10, 8), crate::block::CACTUS, 0);
    let mut motion = Motion::seeded(1);
    let mut at = DVec3::new(4.5, 10.5, 4.5);
    motion.tick(&mut at, &terrain, false);
    assert!(motion.in_web);
    motion.velocity = DVec3::new(0.4, 0., 0.);
    let start = at;
    motion.tick(&mut at, &terrain, false);
    assert!((at.x - start.x - 0.1).abs() < 1e-9);
    let mut cactus = Motion::seeded(2);
    let mut at = DVec3::new(8.5, 10.5, 8.5);
    assert_eq!(cactus.tick(&mut at, &terrain, false).cactus, 1);
}
#[test]
fn ticks_match_across_frame_rates() -> anyhow::Result<()> {
    use crate::entities::{Entities, Kind, Update};
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut t = Terrain::empty();
    t.chunks.insert((0, 0), crate::chunk::Chunk::new());
    let mut expected = None;
    for fps in [30, 60, 144] {
        let mut e = Entities::default();
        e.apply(
            Update::MovingSpawn {
                spawn: Box::new(Update::Spawn {
                    id: 1,
                    kind: Kind::Item {
                        id: 1,
                        damage: 0,
                        count: 1,
                    },
                    position: DVec3::new(8., 10., 8.),
                    yaw: 0.,
                    pitch: 0.,
                    metadata: Default::default(),
                }),
                velocity: DVec3::new(0.1, 0.2, 0.),
            },
            start,
        )?;
        for frame in 1..=fps {
            e.advance(
                start + Duration::from_secs_f64(f64::from(frame) / f64::from(fps)),
                &t,
            );
        }
        let position = e.tracked[&1].current_position();
        if let Some(want) = expected {
            assert!(position.abs_diff_eq(want, 1e-12));
        } else {
            expected = Some(position);
        }
        let now = start + Duration::from_secs(1);
        e.apply(
            Update::Relative {
                id: 1,
                delta: DVec3::X,
                look: None,
            },
            now,
        )?;
        assert_eq!(e.tracked[&1].current_position(), DVec3::new(9., 10., 8.));
        e.apply(
            Update::Velocity {
                id: 1,
                velocity: DVec3::ZERO,
            },
            now,
        )?;
        e.advance(now + Duration::from_millis(50), &t);
        assert_eq!(e.tracked[&1].current_position().x, 9.);
        assert!(e.tracked[&1].current_position().y < 10.);
        e.apply(Update::Remove(1), now)?;
        assert!(e.tracked.is_empty());
    }
    Ok(())
}
#[test]
fn item_and_sand_ticks_match_java() {
    let mut scenario = "";
    let mut terrain = Terrain::empty();
    let mut position = DVec3::ZERO;
    let mut motion = Motion::default();
    let mut sand = false;
    for line in include_str!("../../../../../data/vanilla-drops.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split(',').collect();
        if scenario != fields[0] {
            scenario = fields[0];
            terrain = Terrain::empty();
            terrain.chunks.insert((0, 0), crate::chunk::Chunk::new());
            if !scenario.ends_with("air") {
                for x in 0..16 {
                    for z in 0..16 {
                        terrain.set_remote_block(
                            IVec3::new(x, 0, z),
                            if scenario.ends_with("ice") { 79 } else { 1 },
                            0,
                        );
                    }
                }
            }
            position = DVec3::new(8.5, 3., 8.5);
            motion = Motion {
                velocity: DVec3::new(0.125, 0.2_f32 as f64, -0.0625),
                ..Default::default()
            };
            sand = scenario.starts_with("sand");
        }
        motion.tick(&mut position, &terrain, sand);
        let expected: Vec<f64> = fields[2..].iter().map(|f| f.parse().unwrap()).collect();
        for (got, want) in position
            .to_array()
            .into_iter()
            .chain(motion.velocity.to_array())
            .zip(expected)
        {
            assert!(
                (got - want).abs() < 1e-10,
                "{scenario} tick {}: {got} != {want}",
                fields[1]
            );
        }
    }
}
