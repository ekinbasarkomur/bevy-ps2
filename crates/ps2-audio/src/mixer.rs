//! The mixer: several sounds playing at once, added into one stream.
use crate::Sound;
use alloc::vec::Vec;

/// How many sounds can play at the same time.
pub const VOICES: usize = 8;

/// A sound added to a [`Mixer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundId(usize);

/// A sound that is playing: use it to change or stop that one playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voice {
    slot: usize,
    /// Tells this playback apart from an earlier one that used the same slot.
    serial: u32,
}

struct Playing {
    sound: usize,
    serial: u32,
    /// Position in the sound, in 1/65536 samples.
    position: u64,
    /// How far the position moves per output sample: 65536 is the sound's own pitch.
    step: u32,
    volume: u8,
    looping: bool,
}

/// Plays sounds and adds them together.
pub struct Mixer {
    sounds: Vec<Sound>,
    voices: [Option<Playing>; VOICES],
    serial: u32,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    pub fn new() -> Self {
        Mixer {
            sounds: Vec::new(),
            voices: [const { None }; VOICES],
            serial: 0,
        }
    }

    /// Stores a sound for playing later.
    pub fn add(&mut self, sound: Sound) -> SoundId {
        self.sounds.push(sound);
        SoundId(self.sounds.len() - 1)
    }

    /// Starts a sound at `volume` (0..=255). If all voices are busy, the one that started
    /// earliest and is not looping gives way; if all are looping, nothing plays.
    pub fn play(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.start(sound, volume, false)
    }

    /// Starts a sound that repeats until stopped (an engine, music).
    pub fn play_looped(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.start(sound, volume, true)
    }

    fn start(&mut self, sound: SoundId, volume: u8, looping: bool) -> Option<Voice> {
        if self
            .sounds
            .get(sound.0)
            .is_none_or(|s| s.samples.is_empty())
        {
            return None;
        }
        let free = self.voices.iter().position(|v| v.is_none());
        let oldest = || {
            let one_shots = self
                .voices
                .iter()
                .enumerate()
                .filter(|(_, v)| v.as_ref().is_some_and(|v| !v.looping));
            one_shots
                .min_by_key(|(_, v)| v.as_ref().map(|v| v.serial))
                .map(|(slot, _)| slot)
        };
        let slot = free.or_else(oldest)?;
        self.serial += 1;
        self.voices[slot] = Some(Playing {
            sound: sound.0,
            serial: self.serial,
            position: 0,
            step: 65536,
            volume,
            looping,
        });
        Some(Voice {
            slot,
            serial: self.serial,
        })
    }

    fn voice(&mut self, voice: Voice) -> Option<&mut Playing> {
        self.voices[voice.slot]
            .as_mut()
            .filter(|v| v.serial == voice.serial)
    }

    /// True while that playback has not ended or been stopped.
    pub fn is_playing(&mut self, voice: Voice) -> bool {
        self.voice(voice).is_some()
    }

    pub fn set_volume(&mut self, voice: Voice, volume: u8) {
        if let Some(v) = self.voice(voice) {
            v.volume = volume;
        }
    }

    /// Changes the speed and with it the pitch: 1000 is as recorded, 2000 twice as fast and
    /// an octave higher, 500 half speed. Allowed range 50..=8000.
    pub fn set_pitch(&mut self, voice: Voice, per_mille: u32) {
        if let Some(v) = self.voice(voice) {
            v.step = (per_mille.clamp(50, 8000) as u64 * 65536 / 1000) as u32;
        }
    }

    pub fn stop(&mut self, voice: Voice) {
        if self.voice(voice).is_some() {
            self.voices[voice.slot] = None;
        }
    }

    pub fn stop_all(&mut self) {
        self.voices = [const { None }; VOICES];
    }

    /// Fills `out` with the next samples of everything that is playing. Sounds that are too
    /// loud together are limited, not wrapped around.
    pub fn mix(&mut self, out: &mut [i16]) {
        out.fill(0);
        for slot in &mut self.voices {
            let Some(voice) = slot else { continue };
            let samples = &self.sounds[voice.sound].samples;
            let length = (samples.len() as u64) << 16;
            for sample in out.iter_mut() {
                if voice.position >= length {
                    if !voice.looping {
                        break;
                    }
                    voice.position %= length;
                }
                let value =
                    samples[(voice.position >> 16) as usize] as i32 * voice.volume as i32 / 255;
                *sample = (*sample as i32 + value).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                voice.position += voice.step as u64;
            }
            if voice.position >= length && !voice.looping {
                *slot = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn steady(value: i16, count: usize) -> Sound {
        Sound {
            samples: vec![value; count],
        }
    }

    #[test]
    fn sounds_add_up_and_end() {
        let mut mixer = Mixer::new();
        let (a, b) = (mixer.add(steady(1000, 4)), mixer.add(steady(300, 2)));
        let first = mixer.play(a, 255).unwrap();
        mixer.play(b, 255);
        let mut out = [0i16; 6];
        mixer.mix(&mut out);
        assert_eq!(out, [1300, 1300, 1000, 1000, 0, 0]);
        assert!(!mixer.is_playing(first));
    }

    #[test]
    fn volume_scales_and_loud_sounds_are_limited() {
        let mut mixer = Mixer::new();
        let loud = mixer.add(steady(30_000, 2));
        mixer.play(loud, 255);
        mixer.play(loud, 255);
        let mut out = [0i16; 2];
        mixer.mix(&mut out);
        assert_eq!(out, [32_767, 32_767]);
        mixer.play(loud, 51); // one fifth
        mixer.mix(&mut out);
        assert_eq!(out, [6000, 6000]);
    }

    #[test]
    fn looping_and_pitch() {
        let mut mixer = Mixer::new();
        let ramp = mixer.add(Sound {
            samples: vec![0, 10, 20, 30],
        });
        let voice = mixer.play_looped(ramp, 255).unwrap();
        let mut out = [0i16; 6];
        mixer.mix(&mut out);
        assert_eq!(out, [0, 10, 20, 30, 0, 10]);
        mixer.set_pitch(voice, 2000); // twice as fast: every second sample
        mixer.mix(&mut out);
        assert_eq!(out, [20, 0, 20, 0, 20, 0]);
        mixer.stop(voice);
        mixer.mix(&mut out);
        assert_eq!(out, [0; 6]);
    }

    #[test]
    fn a_new_sound_replaces_the_oldest_when_all_voices_are_busy() {
        let mut mixer = Mixer::new();
        let long = mixer.add(steady(1, 1000));
        let first = mixer.play(long, 255).unwrap();
        for _ in 1..VOICES {
            mixer.play(long, 255);
        }
        let newest = mixer.play(long, 255).unwrap();
        assert!(!mixer.is_playing(first));
        assert!(mixer.is_playing(newest));
    }
}
