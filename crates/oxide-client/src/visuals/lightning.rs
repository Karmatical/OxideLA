//! EntityLightningBolt timing and RenderLightningBolt branch construction.
use crate::{biome::JavaRandom, mesh::Mesh, object_mesh};
use glam::{DVec3, IVec3, Vec3};
use web_time::Instant;
pub struct Strike {
    position: DVec3,
    seed: i64,
    random: JavaRandom,
    state: i32,
    remaining: usize,
    last: Instant,
    initial_fire: bool,
    ignitions: Vec<IVec3>,
}
impl Strike {
    pub fn new(position: DVec3, seed: i64, now: Instant) -> Self {
        let mut random = JavaRandom::new(seed);
        let seed = random.long();
        let remaining = random.int(3) + 1;
        Self {
            position,
            seed,
            random,
            state: 2,
            remaining,
            last: now,
            initial_fire: true,
            ignitions: Vec::new(),
        }
    }
    pub fn finished(&self) -> bool {
        self.state < 0 && self.remaining == 0
    }
    pub fn advance(&mut self, now: Instant) {
        while now.saturating_duration_since(self.last).as_secs_f64() >= 0.05 && !self.finished() {
            self.last += std::time::Duration::from_millis(50);
            self.state -= 1;
            if self.state < 0 && self.remaining > 0 && self.state < -(self.random.int(10) as i32) {
                self.remaining -= 1;
                self.state = 1;
                self.seed = self.random.long();
                self.ignitions.push(self.position.floor().as_ivec3());
            }
        }
    }
    pub fn fire_requests(
        &mut self,
        terrain: &crate::terrain::Terrain,
        difficulty: u8,
        now: Instant,
    ) -> Vec<IVec3> {
        let center = self.position.floor().as_ivec3();
        let loaded = terrain.area_loaded(
            center.as_dvec3() - DVec3::splat(10.),
            center.as_dvec3() + DVec3::splat(10.),
        );
        if self.initial_fire {
            self.initial_fire = false;
            if difficulty >= 2 && loaded {
                self.ignitions.push(center);
                for _ in 0..4 {
                    self.ignitions.push(
                        center
                            + IVec3::new(
                                self.random.int(3) as i32 - 1,
                                self.random.int(3) as i32 - 1,
                                self.random.int(3) as i32 - 1,
                            ),
                    );
                }
            }
        }
        self.advance(now);
        let requests = std::mem::take(&mut self.ignitions);
        if loaded { requests } else { Vec::new() }
    }
    pub fn append(&self, mesh: &mut Mesh, origin: DVec3) {
        if self.state < 0 {
            return;
        }
        let mut x = [0.; 8];
        let mut z = [0.; 8];
        let (mut dx, mut dz) = (0., 0.);
        let mut random = JavaRandom::new(self.seed);
        for i in (0..8).rev() {
            x[i] = dx;
            z[i] = dz;
            dx += random.int(11) as f32 - 5.;
            dz += random.int(11) as f32 - 5.;
        }
        let base = (self.position - origin).as_vec3();
        for layer in 0..4 {
            let mut random = JavaRandom::new(self.seed);
            for branch in 0..3 {
                let top = if branch == 0 { 7 } else { 7 - branch };
                let bottom = if branch == 0 { 0 } else { top - 2 };
                let (mut px, mut pz) = (x[top] - dx, z[top] - dz);
                for i in (bottom..=top).rev() {
                    let (ox, oz) = (px, pz);
                    let range = if branch == 0 { 11 } else { 31 };
                    px += random.int(range) as f32 - (range / 2) as f32;
                    pz += random.int(range) as f32 - (range / 2) as f32;
                    let radius = 0.1 + layer as f32 * 0.2;
                    let upper = radius * if branch == 0 { i as f32 * 0.1 + 1. } else { 1. };
                    let lower = radius
                        * if branch == 0 {
                            (i as f32 - 1.) * 0.1 + 1.
                        } else {
                            1.
                        };
                    let point = |corner: usize, r: f32, x: f32, z: f32, y: f32| {
                        base + Vec3::new(
                            x + 0.5 + if corner == 1 || corner == 2 { r } else { -r },
                            y,
                            z + 0.5 + if corner == 2 || corner == 3 { r } else { -r },
                        )
                    };
                    for corner in 0..4 {
                        object_mesh::quad(
                            mesh,
                            [
                                point(corner, lower, px, pz, i as f32 * 16.),
                                point(corner, upper, ox, oz, (i + 1) as f32 * 16.),
                                point((corner + 1) % 4, upper, ox, oz, (i + 1) as f32 * 16.),
                                point((corner + 1) % 4, lower, px, pz, i as f32 * 16.),
                            ],
                            [[0.; 2]; 4],
                            43.,
                            0,
                            [0.45, 0.45, 0.5],
                            0.3,
                        );
                    }
                }
            }
        }
    }
}
pub fn can_ignite(terrain: &crate::terrain::Terrain, pos: IVec3) -> bool {
    if !(0..128).contains(&pos.y) || terrain.block(pos) != 0 {
        return false;
    }
    crate::block::material::is_opaque_cube(terrain.block(pos - IVec3::Y))
        || [
            IVec3::X,
            IVec3::NEG_X,
            IVec3::Y,
            IVec3::NEG_Y,
            IVec3::Z,
            IVec3::NEG_Z,
        ]
        .into_iter()
        .any(|delta| {
            matches!(
                terrain.block(pos + delta),
                5 | 85 | 53 | 17 | 18 | 47 | 46 | 31 | 35
            )
        })
}
#[cfg(test)]
mod tests;
