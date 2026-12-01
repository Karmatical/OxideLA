//! TextureCompassFX / TextureWatchFX. One shared item atlas drives every view.
use glam::{DVec3, IVec3};
use image::RgbaImage;
#[derive(Default)]
struct Spring {
    angle: f64,
    velocity: f64,
}
impl Spring {
    fn tick(&mut self, target: f64) {
        let delta = (target - self.angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        self.velocity = (self.velocity + delta.clamp(-1., 1.) * 0.1) * 0.8;
        self.angle += self.velocity;
    }
}
pub struct Instruments {
    compass: Spring,
    clock: Spring,
    /// The selected pack's compass and clock sprites, at its native item resolution.
    base: [RgbaImage; 2],
    /// The selected pack's dial, resampled to one item tile.
    dial: RgbaImage,
    accumulator: f64,
    random: crate::biome::JavaRandom,
}
impl Instruments {
    pub fn new(ui: &crate::assets::UiAssets) -> Self {
        let (base, dial) = Self::sprites(ui);
        Self {
            compass: Default::default(),
            clock: Default::default(),
            base,
            dial,
            accumulator: 0.,
            random: crate::biome::JavaRandom::new(173),
        }
    }
    /// A texture pack change: new sprites, the needles keep their positions.
    pub fn reload(&mut self, ui: &crate::assets::UiAssets) {
        (self.base, self.dial) = Self::sprites(ui);
    }
    /// The side of one frame in texels (16 for vanilla, more for HD packs).
    pub fn tile_size(&self) -> u32 {
        self.base[0].width()
    }
    /// Unlike Beta, which drew from the jar's own sprites whatever the pack, both instruments
    /// use the selected pack's items.png and misc/dial.png, at the pack's item resolution.
    /// The array layer has been upscaled to the largest UI image, so it is brought back to the
    /// native size first: HD needles stay as fine as the pack's own art, no finer.
    fn sprites(ui: &crate::assets::UiAssets) -> ([RgbaImage; 2], RgbaImage) {
        use image::imageops::{FilterType, crop_imm, resize};
        let side = (ui.item_size[0] / 16).max(16);
        let items = &ui.layers[2];
        let items = if items.dimensions() == (side * 16, side * 16) {
            items.clone()
        } else {
            resize(items, side * 16, side * 16, FilterType::Nearest)
        };
        let base = [54, 70].map(|tile| {
            crop_imm(&items, tile % 16 * side, tile / 16 * side, side, side).to_image()
        });
        let dial = resize(&ui.layers[13], side, side, FilterType::Nearest);
        (base, dial)
    }
    pub fn advance(
        &mut self,
        dt: f64,
        feet: DVec3,
        yaw: f32,
        spawn: IVec3,
        time: i64,
        dimension: i8,
    ) -> Option<[(u32, Vec<u8>); 2]> {
        self.accumulator += dt.clamp(0., 0.5);
        if self.accumulator < 0.05 {
            return None;
        }
        while self.accumulator >= 0.05 {
            self.accumulator -= 0.05;
            let target = f64::from(yaw - 90.).to_radians()
                - (f64::from(spawn.z) - feet.z).atan2(f64::from(spawn.x) - feet.x);
            let clock =
                -f64::from(crate::lighting::celestial_angle(time, 0)) * std::f64::consts::TAU;
            self.compass.tick(if dimension == -1 {
                self.random.double() * std::f64::consts::TAU
            } else {
                target
            });
            self.clock.tick(if dimension == -1 {
                self.random.double() * std::f64::consts::TAU
            } else {
                clock
            });
        }
        let side = self.tile_size();
        // Texels per vanilla texel; packs need not be a multiple of 16 (24x, 48x).
        let scale = f64::from(side) / 16.;
        let mut compass = self.base[0].clone();
        let (sin, cos) = self.compass.angle.sin_cos();
        // TextureCompassFX, with the needle's length, centre and width scaled to the tile:
        // the same number of steps per vanilla texel, so an HD needle stays solid.
        let (cx, cy) = ((8. * scale).floor() + 0.5, (7. * scale).floor() + 0.5);
        let width = ((scale / 2.).round() as u32).max(1);
        let mut plot = |x: f64, y: f64, colour: [u8; 4]| {
            let (x, y) = (x as u32, y as u32);
            for py in y.saturating_sub((width - 1) / 2)..(y + width / 2 + 1).min(side) {
                for px in x.saturating_sub((width - 1) / 2)..(x + width / 2 + 1).min(side) {
                    compass.put_pixel(px, py, image::Rgba(colour));
                }
            }
        };
        let steps = (scale.round() as i32).max(1);
        let stride = scale / f64::from(steps);
        for i in -4 * steps..=4 * steps {
            let i = f64::from(i);
            plot(
                cx + cos * i * 0.3 * stride,
                cy - sin * i * 0.15 * stride,
                [100, 100, 100, 255],
            );
        }
        for i in -8 * steps..=16 * steps {
            let colour = if i >= 0 {
                [255, 20, 20, 255]
            } else {
                [100, 100, 100, 255]
            };
            let i = f64::from(i);
            plot(
                cx + sin * i * 0.3 * stride,
                cy + cos * i * 0.15 * stride,
                colour,
            );
        }
        let mut clock = self.base[1].clone();
        let (sin, cos) = self.clock.angle.sin_cos();
        // TextureWatchFX: the pack's magenta face shows the dial turned to the time of day.
        let last = f64::from(side - 1);
        let size = f64::from(side);
        for (x, y, pixel) in clock.enumerate_pixels_mut() {
            let [r, g, b, _] = pixel.0;
            if r == b && g == 0 && b > 0 {
                let dx = -(f64::from(x) / last - 0.5);
                let dy = f64::from(y) / last - 0.5;
                let u = (((dx * cos + dy * sin + 0.5) * size) as i32).rem_euclid(side as i32);
                let v = (((dy * cos - dx * sin + 0.5) * size) as i32).rem_euclid(side as i32);
                let p = self.dial.get_pixel(u as u32, v as u32);
                *pixel = image::Rgba([
                    ((u16::from(p[0]) * u16::from(r)) / 255) as u8,
                    ((u16::from(p[1]) * u16::from(r)) / 255) as u8,
                    ((u16::from(p[2]) * u16::from(r)) / 255) as u8,
                    p[3],
                ]);
            }
        }
        Some([(54, compass.into_raw()), (70, clock.into_raw())])
    }
}

#[cfg(test)]
mod tests;
