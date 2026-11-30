//! Default non-HRTF stereo gains from OpenAL Soft 1.15.1.
use glam::DVec3;
use rodio::Source;
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};
pub type Gains = Arc<[AtomicU32; 2]>;
pub fn gains() -> Gains {
    Arc::new(std::array::from_fn(|_| AtomicU32::new(1_f32.to_bits())))
}
pub fn update(gains: &Gains, position: DVec3, listener: DVec3, yaw: f32) {
    let offset = position - listener;
    let right = DVec3::new(
        -f64::from(yaw.to_radians().cos()),
        0.,
        -f64::from(yaw.to_radians().sin()),
    );
    let forward = DVec3::new(right.z, 0., -right.x);
    let horizontal = offset.x.hypot(offset.z);
    let distance = offset.length();
    let direction = if distance > f64::from(f32::EPSILON) {
        (horizontal / distance) as f32
    } else {
        0.
    };
    // Speakers are at +/-90 degrees. Interpolate power by azimuth, rather
    // than by the source's x coordinate. Rear angles wrap between speakers.
    let angle = offset.dot(right).atan2(offset.dot(forward).abs()) as f32;
    let fraction = (0.5 + angle / std::f32::consts::PI).clamp(0., 1.);
    let ambient = std::f32::consts::FRAC_1_SQRT_2 * (1. - direction);
    for (value, gain) in [
        ((1. - fraction).sqrt() * direction).max(ambient),
        (fraction.sqrt() * direction).max(ambient),
    ]
    .into_iter()
    .zip(gains.iter())
    {
        gain.store(value.to_bits(), Ordering::Relaxed);
    }
}
pub struct Stereo<S> {
    source: S,
    gains: Gains,
    right: bool,
    sample: f32,
}
impl<S: Source> Stereo<S> {
    pub fn new(source: S, gains: Gains) -> Self {
        Self {
            source,
            gains,
            right: false,
            sample: 0.,
        }
    }
}
impl<S: Source> Iterator for Stereo<S> {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        // OpenAL stereo buffers retain their original channels; only mono
        // buffers are positioned. Downmixing stereo destroys their stereo image.
        if self.source.channels() == 2 {
            return self.source.next();
        }
        if !self.right {
            let channels = self.source.channels();
            let mut sample = 0.;
            for _ in 0..channels {
                sample += self.source.next()?;
            }
            self.sample = sample / f32::from(channels);
        }
        let result = self.sample
            * f32::from_bits(self.gains[usize::from(self.right)].load(Ordering::Relaxed));
        self.right = !self.right;
        Some(result)
    }
}
impl<S: Source> Source for Stereo<S> {
    fn current_span_len(&self) -> Option<usize> {
        if self.source.channels() == 2 {
            return self.source.current_span_len();
        }
        self.source
            .current_span_len()
            .map(|n| n / usize::from(self.source.channels()) * 2 + usize::from(self.right))
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        self.source.sample_rate()
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        self.source.total_duration()
    }
}
/// Resolve a lazy source's format before a mixer constructs its resampler.
pub struct Primed<S> {
    source: S,
    first: Option<f32>,
}
impl<S: Source> Primed<S> {
    pub fn new(mut source: S) -> Self {
        let first = source.next();
        Self { source, first }
    }
}
impl<S: Source> Iterator for Primed<S> {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        self.first.take().or_else(|| self.source.next())
    }
}
impl<S: Source> Source for Primed<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source
            .current_span_len()
            .map(|n| n + usize::from(self.first.is_some()))
    }
    fn channels(&self) -> u16 {
        self.source.channels()
    }
    fn sample_rate(&self) -> u32 {
        self.source.sample_rate()
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        self.source.total_duration()
    }
}

#[cfg(test)]
mod tests;
