//! Paulscode CodecJOrbis-compatible PCM conversion and end granule handling.
//! Keep Vorbis synthesis in Lewton; do not require Java at runtime.
use lewton::{inside_ogg::OggStreamReader, samples::InterleavedSamples};
use rodio::Source;
use std::io::{Read, Seek};

pub struct Vorbis<R: Read + Seek> {
    reader: OggStreamReader<R>,
    pending: Option<(Vec<f32>, bool)>,
    samples: std::vec::IntoIter<f32>,
    emitted: usize,
    channels: u16,
    rate: u32,
}

impl<R: Read + Seek> Vorbis<R> {
    pub fn new(input: R) -> Result<Self, lewton::VorbisError> {
        let mut reader = OggStreamReader::new(input)?;
        let channels = u16::from(reader.ident_hdr.audio_channels);
        let rate = reader.ident_hdr.audio_sample_rate;
        let pending = reader
            .read_dec_packet_generic::<InterleavedSamples<f32>>()?
            .map(|p| (p.samples, false));
        Ok(Self {
            reader,
            pending,
            samples: Vec::new().into_iter(),
            emitted: 0,
            channels,
            rate,
        })
    }

    fn refill(&mut self) -> Option<()> {
        loop {
            let (mut samples, anchored) = self.pending.take()?;
            // One packet of lookahead lets us enforce the final absolute sample
            // count even for streams where Lewton's first-page bookkeeping adds
            // padding. JOrbis only applies this correction after an earlier
            // audio page established a granule position; single-page sounds
            // retain their packet padding. Never trim a fixed duration.
            let next_anchored = self.reader.get_last_absgp().is_some();
            let granule = self.reader.get_last_absgp();
            let serial = self.reader.stream_serial();
            self.pending = self
                .reader
                .read_dec_packet_generic::<InterleavedSamples<f32>>()
                .ok()
                .flatten()
                .map(|p| (p.samples, next_anchored));
            // CodecJOrbis stops at the first logical stream's EOS page.
            if self.reader.stream_serial() != serial {
                self.pending = None;
            }
            if self.pending.is_none()
                && anchored
                && let Some(frames) = granule
            {
                let length = (frames as usize).saturating_mul(usize::from(self.channels));
                samples.truncate(length.saturating_sub(self.emitted));
            }
            self.samples = samples.into_iter();
            if self.samples.len() != 0 {
                return Some(());
            }
        }
    }
}

fn pcm16(sample: f32) -> f32 {
    // CodecJOrbis multiplies in double precision and casts toward zero.
    let pcm = (f64::from(sample) * 32767.) as i32;
    pcm.clamp(-32768, 32767) as f32 / 32768.
}

impl<R: Read + Seek> Iterator for Vorbis<R> {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.samples.len() == 0 {
            self.refill()?;
        }
        let sample = self.samples.next()?;
        self.emitted += 1;
        Some(pcm16(sample))
    }
}

impl<R: Read + Seek> Source for Vorbis<R> {
    // Format is fixed; Vorbis packet boundaries must not reset resampling.
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        self.channels
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

#[cfg(test)]
mod tests;
