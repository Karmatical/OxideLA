//! Beta's 16x16 water cellular animation. The stochastic seed is local.
pub struct Water {
    cells: [[f32; 256]; 2],
    next: [[f32; 256]; 2],
    heat: [[f32; 256]; 2],
    impulse: [[f32; 256]; 2],
    random: u32,
    pub tick: u32,
}
impl Default for Water {
    fn default() -> Self {
        let mut water = Self {
            cells: [[0.; 256]; 2],
            next: [[0.; 256]; 2],
            heat: [[0.; 256]; 2],
            impulse: [[0.; 256]; 2],
            random: 173,
            tick: 0,
        };
        for _ in 0..128 {
            water.advance();
        }
        water
    }
}
impl Water {
    fn random(&mut self) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        self.random as f32 / u32::MAX as f32
    }
    pub fn advance(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        for layer in 0..2 {
            for y in 0..16 {
                for x in 0..16 {
                    let sum = if layer == 0 {
                        (-1..=1)
                            .map(|dx| self.cells[layer][((x + dx) & 15) as usize + y as usize * 16])
                            .sum::<f32>()
                    } else {
                        (-2..=0)
                            .map(|dy| self.cells[layer][x as usize + ((y + dy) & 15) as usize * 16])
                            .sum::<f32>()
                    };
                    let i = x as usize + y as usize * 16;
                    self.next[layer][i] =
                        sum / if layer == 0 { 3.3 } else { 3.2 } + self.heat[layer][i] * 0.8;
                }
            }
            for i in 0..256 {
                self.heat[layer][i] = (self.heat[layer][i] + self.impulse[layer][i] * 0.05).max(0.);
                self.impulse[layer][i] -= if layer == 0 { 0.1 } else { 0.3 };
                if self.random() < if layer == 0 { 0.05 } else { 0.2 } {
                    self.impulse[layer][i] = 0.5;
                }
            }
            std::mem::swap(&mut self.cells[layer], &mut self.next[layer]);
        }
    }
    pub fn pixels(&self, flow: bool, size: u32) -> Vec<u8> {
        let layer = usize::from(flow);
        let mut pixels = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let i = ((x * 16 / size) + (y * 16 / size) * 16).wrapping_sub(if flow {
                    self.tick.wrapping_mul(16)
                } else {
                    0
                }) as usize
                    & 255;
                let n = self.cells[layer][i].clamp(0., 1.).powi(2);
                pixels.extend([
                    (32. + n * 32.) as u8,
                    (50. + n * 64.) as u8,
                    255,
                    (146. + n * 50.) as u8,
                ]);
            }
        }
        pixels
    }
}
#[cfg(test)]
mod tests;
