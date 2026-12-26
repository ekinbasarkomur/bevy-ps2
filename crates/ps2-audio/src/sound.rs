//! Sounds: made in code or read from WAV files.
use crate::SAMPLE_RATE;
use alloc::vec::Vec;

/// A recording: 16-bit samples, mono, at [`SAMPLE_RATE`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sound {
    /// The samples, one after another, [`SAMPLE_RATE`] of them a second.
    pub samples: Vec<i16>,
}

/// Why a file could not be read as a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WavError {
    /// Not a RIFF/WAVE file, or its chunks are damaged.
    NotWav,
    /// A WAV file, but not uncompressed 8- or 16-bit PCM with 1 or 2 channels.
    Unsupported,
}

/// A sine wave from integers: `phase` 0..65536 is one full turn, the result is −32767..=32767.
///
/// A parabola through the zeros and peaks of a sine is already close; blending it with its
/// own square (the 0.225 below) brings it within 0.1% of a true sine.
fn sine(phase: u32) -> i32 {
    let x = (phase & 0xFFFF) as i64 - 32768; // −32768..32767 stands for −π..π
    let parabola = 4 * x * (32768 - x.abs()) / 32768; // ±32768 at the peaks
    let refined = parabola + 225 * (parabola * parabola.abs() / 32768 - parabola) / 1000;
    // x = −π is phase 0, where the wave should start upwards: flip the sign.
    (-refined).clamp(-32767, 32767) as i32
}

impl Sound {
    /// A steady tone of `frequency` Hz lasting `millis`, at `volume` (0..=255), with a short
    /// fade at both ends so it does not click.
    pub fn tone(frequency: u32, millis: u32, volume: u8) -> Sound {
        let count = (SAMPLE_RATE * millis / 1000) as usize;
        let step = (frequency as u64 * 65536 / SAMPLE_RATE as u64) as u32;
        let fade = (SAMPLE_RATE / 200) as usize; // 5 ms
        let samples = (0..count)
            .map(|i| {
                let edge = i.min(count - 1 - i).min(fade) as i32;
                let value = sine(step.wrapping_mul(i as u32)) * volume as i32 / 255;
                (value * edge / fade as i32) as i16
            })
            .collect();
        Sound { samples }
    }

    /// A burst of noise lasting `millis` that dies away: a thud, a crash, a hiss.
    pub fn noise(millis: u32, volume: u8) -> Sound {
        let count = (SAMPLE_RATE * millis / 1000) as usize;
        let mut state = 0xACE1u32;
        let samples = (0..count)
            .map(|i| {
                // A 16-bit shift register that cycles through every value: steady hiss.
                let bit = (state ^ state >> 2 ^ state >> 3 ^ state >> 5) & 1;
                state = state >> 1 | bit << 15;
                let level = (state as i32 & 0xFFFF) - 32768;
                let fading = (count - i) as i32;
                (level * volume as i32 / 255 * fading / count as i32) as i16
            })
            .collect();
        Sound { samples }
    }

    /// Reads a WAV file: uncompressed PCM, 8 or 16 bits, mono or stereo, any sample rate.
    /// Stereo is mixed down and the rate converted to [`SAMPLE_RATE`].
    pub fn from_wav(file: &[u8]) -> Result<Sound, WavError> {
        let word = |at: usize| {
            file.get(at..at + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let half = |at: usize| {
            file.get(at..at + 2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
        };
        if file.get(0..4) != Some(b"RIFF") || file.get(8..12) != Some(b"WAVE") {
            return Err(WavError::NotWav);
        }
        // The file is a list of chunks: a 4-letter name, a length, then that many bytes.
        let (mut format, mut data) = (None, None);
        let mut at: usize = 12;
        // (Lengths come from the file and can be anything: no sum here may overflow, or a
        // console, where sizes are 32 bits, would behave differently from a PC.)
        while let (Some(name), Some(length)) = (
            at.checked_add(4).and_then(|end| file.get(at..end)),
            word(at.saturating_add(4)),
        ) {
            let body = at + 8;
            match name {
                b"fmt " => format = Some(body),
                b"data" => {
                    data = Some((body, (length as usize).min(file.len().saturating_sub(body))))
                }
                _ => {}
            }
            // Chunks are padded to even sizes. A length that runs past the end ends the walk.
            at = match body
                .checked_add(length as usize)
                .and_then(|end| end.checked_add(length as usize & 1))
            {
                Some(next) if next <= file.len() => next,
                _ => break,
            };
        }
        let (Some(format), Some((start, length))) = (format, data) else {
            return Err(WavError::NotWav);
        };
        let (Some(kind), Some(channels), Some(rate), Some(bits)) = (
            half(format),
            half(format + 2),
            word(format + 4),
            half(format + 14),
        ) else {
            return Err(WavError::NotWav);
        };
        if kind != 1 || !(1..=2).contains(&channels) || !(bits == 8 || bits == 16) || rate == 0 {
            return Err(WavError::Unsupported);
        }

        // One mono 16-bit sample per frame of the file.
        let bytes_per_sample = bits as usize / 8;
        let frame = bytes_per_sample * channels as usize;
        let mono: Vec<i32> = file[start..start + length]
            .chunks_exact(frame)
            .map(|f| {
                let one = |c: usize| match bits {
                    8 => (f[c] as i32 - 128) * 256, // 8-bit WAV is unsigned
                    _ => i16::from_le_bytes([f[c * 2], f[c * 2 + 1]]) as i32,
                };
                (0..channels as usize).map(one).sum::<i32>() / channels as i32
            })
            .collect();
        if mono.is_empty() {
            return Ok(Sound {
                samples: Vec::new(),
            });
        }
        // Convert the rate by reading between samples (straight lines between neighbours).
        let count = (mono.len() as u64 * SAMPLE_RATE as u64 / rate as u64) as usize;
        let samples = (0..count)
            .map(|i| {
                let position = i as u64 * rate as u64 * 256 / SAMPLE_RATE as u64; // in 1/256 samples
                let (index, part) = ((position / 256) as usize, (position % 256) as i32);
                let (a, b) = (mono[index], mono[(index + 1).min(mono.len() - 1)]);
                (a + (b - a) * part / 256) as i16
            })
            .collect();
        Ok(Sound { samples })
    }

    /// Length in milliseconds.
    pub fn millis(&self) -> u32 {
        (self.samples.len() as u64 * 1000 / SAMPLE_RATE as u64) as u32
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    #[test]
    fn sine_has_the_right_shape() {
        assert_eq!(sine(0), 0);
        assert!(
            (sine(16384) - 32767).abs() < 40,
            "quarter turn is the peak: {}",
            sine(16384)
        );
        assert!(sine(32768).abs() < 40);
        assert!((sine(49152) + 32767).abs() < 40);
        // One sixth of a quarter turn past zero: sin(30°) = 0.5.
        assert!(
            (sine(65536 / 12) - 16384).abs() < 100,
            "{}",
            sine(65536 / 12)
        );
    }

    #[test]
    fn tone_has_the_requested_pitch_and_length() {
        let sound = Sound::tone(1000, 500, 255);
        assert_eq!(sound.samples.len(), 12_000);
        assert_eq!(sound.millis(), 500);
        // Count upward zero crossings in the middle second-half: 1000 Hz → 1 per 24 samples.
        let middle = &sound.samples[2400..9600];
        let crossings = middle.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        assert_eq!(crossings, 300);
        assert_eq!(sound.samples[0], 0); // faded in
        assert!(middle.iter().any(|s| *s > 30_000));
    }

    /// A WAV file built by hand: header, then the samples.
    fn wav(rate: u32, channels: u16, bits: u16, data: &[u8]) -> Vec<u8> {
        let mut f = Vec::new();
        f.extend_from_slice(b"RIFF");
        f.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        f.extend_from_slice(b"WAVEfmt ");
        f.extend_from_slice(&16u32.to_le_bytes());
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&channels.to_le_bytes());
        f.extend_from_slice(&rate.to_le_bytes());
        f.extend_from_slice(&(rate * channels as u32 * bits as u32 / 8).to_le_bytes());
        f.extend_from_slice(&(channels * bits / 8).to_le_bytes());
        f.extend_from_slice(&bits.to_le_bytes());
        f.extend_from_slice(b"data");
        f.extend_from_slice(&(data.len() as u32).to_le_bytes());
        f.extend_from_slice(data);
        f
    }

    #[test]
    fn wav_at_our_rate_is_read_as_it_is() {
        let samples = [0i16, 1000, -1000, 32767, -32768];
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        assert_eq!(
            Sound::from_wav(&wav(SAMPLE_RATE, 1, 16, &data))
                .unwrap()
                .samples,
            samples
        );
    }

    #[test]
    fn wav_stereo_is_mixed_down_and_rate_converted() {
        // 48 kHz stereo, left 1000 and right 3000 throughout: mono 2000 at half the count.
        let data: Vec<u8> = (0..100)
            .flat_map(|_| [1000i16.to_le_bytes(), 3000i16.to_le_bytes()].concat())
            .collect();
        let sound = Sound::from_wav(&wav(48_000, 2, 16, &data)).unwrap();
        assert_eq!(sound.samples.len(), 50);
        assert!(sound.samples.iter().all(|s| *s == 2000));
        // 8-bit: 128 is silence, 255 nearly full positive.
        let sound = Sound::from_wav(&wav(SAMPLE_RATE, 1, 8, &[128, 255, 0])).unwrap();
        assert_eq!(sound.samples, [0, 32512, -32768]);
    }

    #[test]
    fn bad_files_are_errors() {
        assert_eq!(Sound::from_wav(b"not a sound"), Err(WavError::NotWav));
        assert_eq!(
            Sound::from_wav(&wav(SAMPLE_RATE, 6, 16, &[])),
            Err(WavError::Unsupported)
        );
        assert_eq!(
            Sound::from_wav(&wav(SAMPLE_RATE, 1, 24, &[])),
            Err(WavError::Unsupported)
        );
        let mut cut = wav(SAMPLE_RATE, 1, 16, &[0; 64]);
        cut.truncate(30);
        assert_eq!(Sound::from_wav(&cut), Err(WavError::NotWav));
    }
}
