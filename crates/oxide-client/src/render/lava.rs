//! RetroMCP TextureLavaFX / TextureLavaFlowFX, at 20 Hz.
use crate::biome::JavaRandom;

pub struct Lava {
    cells: [[f32; 256]; 2],
    next: [[f32; 256]; 2],
    heat: [[f32; 256]; 2],
    impulse: [[f32; 256]; 2],
    random: JavaRandom,
    tick: u32,
}

impl Default for Lava {
    fn default() -> Self {
        let mut lava = Self::new();
        for _ in 0..128 {
            lava.advance();
        }
        lava
    }
}
impl Lava {
    fn new() -> Self {
        Self {
            cells: [[0.; 256]; 2],
            next: [[0.; 256]; 2],
            heat: [[0.; 256]; 2],
            impulse: [[0.; 256]; 2],
            random: JavaRandom::new(173),
            tick: 0,
        }
    }
    pub fn advance(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        for layer in 0..2 {
            for x in 0..16_i32 {
                for y in 0..16_i32 {
                    let offset = |n: i32| {
                        (crate::entities::animation_sin(n as f32 * std::f32::consts::PI * 2. / 16.)
                            * 1.2) as i32
                    };
                    let (dx, dy) = (offset(y), offset(x));
                    let mut sum = 0.;
                    for xx in x - 1..=x + 1 {
                        for yy in y - 1..=y + 1 {
                            sum += self.cells[layer]
                                [((xx + dx) & 15) as usize + ((yy + dy) & 15) as usize * 16];
                        }
                    }
                    let at = |xx: i32, yy: i32| (xx & 15) as usize + (yy & 15) as usize * 16;
                    let i = at(x, y);
                    self.next[layer][i] = sum / 10.
                        + (self.heat[layer][at(x, y)]
                            + self.heat[layer][at(x + 1, y)]
                            + self.heat[layer][at(x + 1, y + 1)]
                            + self.heat[layer][at(x, y + 1)])
                            / 4.
                            * 0.8;
                    // Java updates heat inside the x/y loop; later cells see it.
                    self.heat[layer][i] =
                        (self.heat[layer][i] + self.impulse[layer][i] * 0.01).max(0.);
                    self.impulse[layer][i] -= 0.06;
                    if self.random.double() < 0.005 {
                        self.impulse[layer][i] = 1.5;
                    }
                }
            }
            std::mem::swap(&mut self.cells[layer], &mut self.next[layer]);
        }
    }
    pub fn pixels(&self, flowing: bool, size: u32) -> Vec<u8> {
        let layer = usize::from(flowing);
        let scroll = if flowing { self.tick / 3 * 16 } else { 0 };
        let mut source = Vec::with_capacity(1024);
        for i in 0..256_u32 {
            let value =
                (self.cells[layer][i.wrapping_sub(scroll) as usize & 255] * 2.).clamp(0., 1.);
            source.extend([
                (value * 100. + 155.) as u8,
                (value * value * 255.) as u8,
                (value * value * value * value * 128.) as u8,
                255,
            ]);
        }
        let mut result = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let i = ((x * 16 / size) + (y * 16 / size) * 16) as usize * 4;
                result.extend_from_slice(&source[i..i + 4]);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests;
