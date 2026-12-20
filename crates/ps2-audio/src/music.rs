//! Music: a long recording played straight from its file, a little at a time.
//!
//! A sound effect is loaded whole into memory; three minutes of music would take 8 MB of
//! the console's 32. So music stays in its file, and each frame only the next frame's
//! worth of samples is read and added to the mix.
//!
//! The file must be a WAV with 16-bit mono samples at [`SAMPLE_RATE`](crate::SAMPLE_RATE)
//! (24,000 a second): 48 KB per second of music. `tools/assets.py` converts `.mp3`,
//! `.ogg` and `.flac` files in a game's `assets/` to exactly that.
use crate::mixer::{Fade, add};
use alloc::vec::Vec;
use ps2_rt::fs::File;

/// Why music could not be started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicError {
    /// The file could not be opened.
    File,
    /// Not a WAV file, or not 16-bit mono at 24,000 samples a second.
    Format,
}

/// Music being played from a file.
pub struct Music {
    file: File,
    /// Where the samples start in the file, and how many bytes of them there are.
    start: u32,
    length: u32,
    /// Bytes of samples played so far (in this pass, when repeating).
    position: u32,
    repeat: bool,
    /// 0 (silent) to 255.
    pub volume: u8,
    finished: bool,
    fade: Fade,
    bytes: Vec<u8>,
}

impl Music {
    /// Opens a WAV file and gets ready to play it from the start.
    pub fn open(mut file: File, repeat: bool) -> Result<Music, MusicError> {
        // The header: "RIFF", size, "WAVE", then chunks of (name, length, contents). The
        // "fmt " chunk describes the samples, the "data" chunk holds them. Headers are
        // small; 512 bytes is far more than any ordinary one.
        let mut head = [0u8; 512];
        let got = file.read(&mut head).map_err(|_| MusicError::File)?;
        let head = &head[..got];
        if got < 12 || &head[..4] != b"RIFF" || &head[8..12] != b"WAVE" {
            return Err(MusicError::Format);
        }
        let word = |at: usize| {
            head.get(at..at + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let half = |at: usize| {
            head.get(at..at + 2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
        };
        let (mut at, mut format_ok) = (12usize, false);
        loop {
            let (Some(name), Some(length)) = (head.get(at..at + 4), word(at + 4)) else {
                return Err(MusicError::Format);
            };
            let body = at + 8;
            if name == b"fmt " {
                // Plain samples (1), one channel, our rate, 16 bits.
                format_ok = half(body) == Some(1)
                    && half(body + 2) == Some(1)
                    && word(body + 4) == Some(crate::SAMPLE_RATE)
                    && half(body + 14) == Some(16);
            } else if name == b"data" {
                if !format_ok {
                    return Err(MusicError::Format);
                }
                file.seek(body as u32).map_err(|_| MusicError::File)?;
                return Ok(Music {
                    file,
                    start: body as u32,
                    length: length & !1,
                    position: 0,
                    repeat,
                    volume: 255,
                    finished: false,
                    fade: Fade::NONE,
                    bytes: Vec::new(),
                });
            }
            at = match body.checked_add(length as usize + (length as usize & 1)) {
                Some(next) if next < head.len() => next,
                _ => return Err(MusicError::Format),
            };
        }
    }

    /// Seconds played so far (of this pass, when repeating).
    pub fn seconds(&self) -> f32 {
        self.position as f32 / (2 * crate::SAMPLE_RATE) as f32
    }

    /// True once music that does not repeat has reached its end, or has faded out (or
    /// its file failed).
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Starts from silence and rises to its volume in `millis`.
    pub fn fade_in(&mut self, millis: u32) {
        self.fade.rise(millis);
    }

    /// Dies away in `millis` (from full; less from part of the way into a fade in), and
    /// is [`finished`](Music::finished) once silent. 0 ends it at once.
    pub fn fade_out(&mut self, millis: u32) {
        if millis == 0 {
            self.finished = true;
        }
        self.fade.fall(millis);
    }

    /// Adds the next `out.len()` samples of the music to `out`.
    pub fn mix_into(&mut self, out: &mut [i16]) {
        let filled = self.read(out.len());
        let volume = self.volume as i32;
        let samples = self.bytes[..filled].as_chunks::<2>().0;
        if self.fade.none() {
            for (sample, pair) in out.iter_mut().zip(samples) {
                let music = i16::from_le_bytes(*pair) as i32 * volume / 255;
                *sample = (*sample as i32 + music).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            }
        } else {
            for (sample, pair) in out.iter_mut().zip(samples) {
                let music = i16::from_le_bytes(*pair) as i32 * volume / 255;
                add(sample, (music * self.fade.next()) >> 16);
            }
            self.faded();
        }
    }

    /// Like [`mix_into`](Music::mix_into), for two speakers: `out` holds pairs of samples,
    /// left then right, and the music goes to both alike.
    pub fn mix_into_stereo(&mut self, out: &mut [i16]) {
        let filled = self.read(out.len() / 2);
        let volume = self.volume as i32;
        let fading = !self.fade.none();
        let (sides, samples) = (
            out.as_chunks_mut::<2>().0,
            self.bytes[..filled].as_chunks().0,
        );
        for (both, pair) in sides.iter_mut().zip(samples) {
            let mut music = i16::from_le_bytes(*pair) as i32 * volume / 255;
            if fading {
                music = (music * self.fade.next()) >> 16;
            }
            add(&mut both[0], music);
            add(&mut both[1], music);
        }
        self.faded();
    }

    /// After a block of a fade: music that has died away is over.
    fn faded(&mut self) {
        self.fade.settle();
        if self.fade.ended() {
            self.finished = true;
        }
    }

    /// Reads the next `count` samples from the file into `self.bytes`; returns how many
    /// bytes it got (fewer at the end of music that does not repeat).
    fn read(&mut self, count: usize) -> usize {
        if self.finished || count == 0 {
            return 0;
        }
        self.bytes.clear();
        self.bytes.resize(count * 2, 0);
        let mut filled = 0;
        while filled < self.bytes.len() {
            let left = (self.length - self.position) as usize;
            if left == 0 {
                if !self.repeat || self.length == 0 || self.file.seek(self.start).is_err() {
                    self.finished = true;
                    break;
                }
                self.position = 0;
                continue;
            }
            let want = (self.bytes.len() - filled).min(left);
            match self.file.read(&mut self.bytes[filled..filled + want]) {
                Ok(n) if n > 0 => {
                    filled += n;
                    self.position += n as u32;
                }
                // The file ended early or could not be read: stop rather than stutter.
                _ => {
                    self.finished = true;
                    break;
                }
            }
        }
        filled
    }
}
