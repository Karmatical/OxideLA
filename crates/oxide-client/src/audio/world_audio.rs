//! Client-side randomDisplayTick and livingSoundTime, independent of particles.
use crate::{
    biome::JavaRandom,
    entities::{Entities, Kind},
    sound_rules::{self, Sound},
    terrain::Terrain,
};
use glam::{DVec3, IVec3};
use std::collections::BTreeMap;

pub struct WorldAudio {
    random: JavaRandom,
    accumulator: f64,
    living_time: BTreeMap<i32, i32>,
    rain_tick: i64,
    rain_sound_counter: usize,
}
impl Default for WorldAudio {
    fn default() -> Self {
        Self {
            random: JavaRandom::new(173),
            accumulator: 0.,
            living_time: BTreeMap::new(),
            rain_tick: 0,
            rain_sound_counter: 0,
        }
    }
}
impl WorldAudio {
    pub fn advance(
        &mut self,
        seconds: f64,
        terrain: &Terrain,
        entities: Option<&Entities>,
        viewer: DVec3,
        weather: (f32, bool),
    ) -> Vec<Sound> {
        let mut out = Vec::new();
        self.accumulator += seconds.clamp(0., 0.25);
        while self.accumulator + 1e-12 >= 0.05 {
            self.accumulator = (self.accumulator - 0.05).max(0.);
            self.rain_tick = self.rain_tick.wrapping_add(1);
            if let Some(sound) = self.rain(terrain, viewer, weather.0, weather.1) {
                out.push(sound);
            }
            let center = viewer.floor().as_ivec3();
            for _ in 0..1000 {
                let offset = IVec3::from_array(std::array::from_fn(|_| {
                    self.random.int(16) as i32 - self.random.int(16) as i32
                }));
                let pos = center + offset;
                let (id, meta) = terrain.block_state(pos);
                if let Some(sound) = self.display(id, meta, pos) {
                    out.push(sound);
                }
            }
            if let Some(entities) = entities {
                self.living_time
                    .retain(|id, _| entities.tracked.contains_key(id));
                for (&id, entity) in &entities.tracked {
                    let Kind::Mob(mob) = entity.kind else {
                        continue;
                    };
                    let timer = self.living_time.entry(id).or_default();
                    let speak = (self.random.int(1000) as i32) < *timer;
                    *timer += 1;
                    if speak {
                        *timer = -if mob >= 90 { 120 } else { 80 };
                        if let Some(mut sound) = sound_rules::entity(
                            &entity.kind,
                            0,
                            entity.current_position(),
                            &mut self.random,
                        ) {
                            if mob == 95 {
                                let flags = entity.metadata.get(&16).copied().unwrap_or(0);
                                sound.name = if flags & 2 != 0 {
                                    "mob.wolf.growl"
                                } else if self.random.int(3) != 0 {
                                    "mob.wolf.bark"
                                } else if flags & 4 != 0
                                    && entity.metadata.get(&18).copied().unwrap_or(20) < 10
                                {
                                    "mob.wolf.whine"
                                } else {
                                    "mob.wolf.panting"
                                }
                                .into();
                            }
                            out.push(sound);
                        }
                    }
                }
            }
        }
        out
    }
    // EntityRenderer.addRainParticles chooses one impact by reservoir sampling.
    // Keep audio independent of the optional particle simulation.
    fn rain(
        &mut self,
        terrain: &Terrain,
        viewer: DVec3,
        strength: f32,
        fancy: bool,
    ) -> Option<Sound> {
        if strength <= 0. || terrain.lighting.dimension != 0 {
            return None;
        }
        let strength = if fancy { strength } else { strength / 2. };
        let mut random = JavaRandom::new(self.rain_tick.wrapping_mul(312987231));
        let center = viewer.floor().as_ivec3();
        let mut hits = 0;
        let mut selected = DVec3::ZERO;
        for _ in 0..(100. * strength * strength) as usize {
            let x = center.x + random.int(10) as i32 - random.int(10) as i32;
            let z = center.z + random.int(10) as i32 - random.int(10) as i32;
            let Some(top) = crate::weather::surface(terrain, x, z) else {
                continue;
            };
            if (top - center.y).abs() > 10 || !crate::weather::rainy_column(terrain, x, z) {
                continue;
            }
            let dx = random.float();
            let dz = random.float();
            let (id, meta) = terrain.block_state(IVec3::new(x, top - 1, z));
            if id == 0 || matches!(id, 10 | 11) {
                continue;
            }
            hits += 1;
            if random.int(hits) == 0 {
                let min_y =
                    crate::registry::block(id).map_or(0., |b| b.bounds[usize::from(meta)].min.y);
                selected = DVec3::new(
                    f64::from(x as f32 + dx),
                    f64::from(top as f32 + 0.1) - min_y,
                    f64::from(z as f32 + dz),
                );
            }
        }
        if hits == 0 {
            return None;
        }
        let play = random.int(3) < self.rain_sound_counter;
        self.rain_sound_counter += 1;
        if !play {
            return None;
        }
        self.rain_sound_counter = 0;
        let sheltered = selected.y > viewer.y + 1.
            && crate::weather::surface(terrain, center.x, center.z).is_some_and(|y| y > center.y);
        Some(Sound::new(
            "ambient.weather.rain",
            if sheltered { 0.1 } else { 0.2 },
            if sheltered { 0.5 } else { 1. },
            selected,
        ))
    }
    fn display(&mut self, id: u8, meta: u8, pos: IVec3) -> Option<Sound> {
        let center = pos.as_dvec3() + DVec3::splat(0.5);
        match id {
            51 if self.random.int(24) == 0 => Some(Sound::new(
                "fire.fire",
                1. + self.random.float(),
                self.random.float() * 0.7 + 0.3,
                center,
            )),
            90 if self.random.int(100) == 0 => Some(Sound::new(
                "portal.portal",
                1.,
                self.random.float() * 0.4 + 0.8,
                center,
            )),
            8 | 9 if self.random.int(64) == 0 && meta > 0 && meta < 8 => Some(Sound::new(
                "liquid.water",
                self.random.float() * 0.25 + 0.75,
                self.random.float() + 0.5,
                center,
            )),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
