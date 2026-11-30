use glam::DVec3;
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BoundingBox {
    pub min: DVec3,
    pub max: DVec3,
}
impl BoundingBox {
    pub const CUBE: Self = Self {
        min: DVec3::ZERO,
        max: DVec3::ONE,
    };
    pub fn new(x: f64, y: f64, z: f64, a: f64, b: f64, c: f64) -> Self {
        Self {
            min: DVec3::new(x, y, z),
            max: DVec3::new(a, b, c),
        }
    }
    pub fn size(self) -> DVec3 {
        self.max - self.min
    }
    pub fn offset(self, d: DVec3) -> Self {
        Self {
            min: self.min + d,
            max: self.max + d,
        }
    }
    pub fn inflate(self, d: DVec3) -> Self {
        Self {
            min: self.min - d,
            max: self.max + d,
        }
    }
    pub fn expand(self, d: DVec3) -> Self {
        Self {
            min: self.min + d.min(DVec3::ZERO),
            max: self.max + d.max(DVec3::ZERO),
        }
    }
    pub fn intersects(self, b: Self) -> bool {
        (self.max.cmpgt(b.min) & self.min.cmplt(b.max)).all()
    }
    fn clip(self, b: Self, delta: f64, axis: usize) -> f64 {
        let a = (axis + 1) % 3;
        let c = (axis + 2) % 3;
        if b.max[a] <= self.min[a]
            || b.min[a] >= self.max[a]
            || b.max[c] <= self.min[c]
            || b.min[c] >= self.max[c]
        {
            return delta;
        }
        if delta > 0. && b.max[axis] <= self.min[axis] {
            delta.min(self.min[axis] - b.max[axis])
        } else if delta < 0. && b.min[axis] >= self.max[axis] {
            delta.max(self.max[axis] - b.min[axis])
        } else {
            delta
        }
    }
    pub fn calc_x_delta(self, b: Self, d: f64) -> f64 {
        self.clip(b, d, 0)
    }
    pub fn calc_y_delta(self, b: Self, d: f64) -> f64 {
        self.clip(b, d, 1)
    }
    pub fn calc_z_delta(self, b: Self, d: f64) -> f64 {
        self.clip(b, d, 2)
    }
}
pub fn mc_sin_cos(angle: f32) -> (f32, f32) {
    static SIN: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    let table = SIN.get_or_init(|| {
        (0..65536)
            .map(|i| (i as f64 * std::f64::consts::TAU / 65536.).sin() as f32)
            .collect()
    });
    (
        table[(angle * 10430.378) as i32 as usize & 65535],
        table[(angle * 10430.378 + 16384.) as i32 as usize & 65535],
    )
}
