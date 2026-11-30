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
    base: [RgbaImage; 2],
    dial: RgbaImage,
    accumulator: f64,
    random: crate::biome::JavaRandom,
}
impl Instruments {
    pub fn new(ui: &crate::assets::UiAssets) -> Self {
        let (items, dial) = ui
            .instrument_source
            .as_ref()
            .map_or((&ui.layers[2], &ui.layers[13]), |source| {
                (&source[0], &source[1])
            });
        let items = image::imageops::resize(items, 256, 256, image::imageops::FilterType::Nearest);
        Self {
            compass: Default::default(),
            clock: Default::default(),
            base: [54, 70].map(|tile| {
                image::imageops::crop_imm(&items, tile % 16 * 16, tile / 16 * 16, 16, 16).to_image()
            }),
            dial: image::imageops::resize(dial, 16, 16, image::imageops::FilterType::Nearest),
            accumulator: 0.,
            random: crate::biome::JavaRandom::new(173),
        }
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
        let mut compass = self.base[0].clone();
        let (sin, cos) = self.compass.angle.sin_cos();
        for i in -4..=4 {
            let x = (8.5 + cos * f64::from(i) * 0.3) as u32;
            let y = (7.5 - sin * f64::from(i) * 0.15) as u32;
            compass.put_pixel(x, y, image::Rgba([100, 100, 100, 255]));
        }
        for i in -8..=16 {
            let x = (8.5 + sin * f64::from(i) * 0.3) as u32;
            let y = (7.5 + cos * f64::from(i) * 0.15) as u32;
            compass.put_pixel(
                x,
                y,
                image::Rgba(if i >= 0 {
                    [255, 20, 20, 255]
                } else {
                    [100, 100, 100, 255]
                }),
            );
        }
        let mut clock = self.base[1].clone();
        let (sin, cos) = self.clock.angle.sin_cos();
        for (x, y, pixel) in clock.enumerate_pixels_mut() {
            let [r, g, b, _] = pixel.0;
            if r == b && g == 0 && b > 0 {
                let dx = -(f64::from(x) / 15. - 0.5);
                let dy = f64::from(y) / 15. - 0.5;
                let u = ((dx * cos + dy * sin + 0.5) * 16.) as i32 & 15;
                let v = ((dy * cos - dx * sin + 0.5) * 16.) as i32 & 15;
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
