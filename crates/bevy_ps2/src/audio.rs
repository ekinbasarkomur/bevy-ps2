//! Sound in a Bevy game.
//!
//! [`Audio`] is a resource: add sounds to it once, then play them from any system.
//!
//! ```ignore
//! fn setup(mut audio: ResMut<Audio>) {
//!     let ping = audio.add(Sound::tone(880, 120, 200));
//!     audio.play(ping, 255);
//! }
//! ```
//!
//! Every frame the plugin mixes one frame's worth of samples and sends it to the output:
//! the console's sound chip, the browser, or (on a PC, with `PS2_AUDIO_DUMP=file.wav`) a file.
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use ps2_audio::{Mixer, Output, SAMPLE_RATE, Sound, SoundId, Voice};

/// Plays sounds. See the module documentation.
#[derive(Resource)]
pub struct Audio {
    mixer: Mixer,
    /// `None` if the console's sound driver could not be loaded: the game runs silent.
    output: Option<Output>,
    /// Whether opening the output has been tried (it happens on first use).
    opened: bool,
    buffer: Vec<i16>,
}

impl Default for Audio {
    fn default() -> Self {
        Audio {
            mixer: Mixer::new(),
            output: None,
            opened: false,
            buffer: Vec::new(),
        }
    }
}

impl Audio {
    /// Stores a sound for playing later.
    pub fn add(&mut self, sound: Sound) -> SoundId {
        self.mixer.add(sound)
    }

    /// Loads one of the game's sound files (WAV) by name; see `ps2_rt::fs::asset`.
    /// `None` if the file is missing or not a WAV this crate can read.
    pub fn load_wav(&mut self, name: &str) -> Option<SoundId> {
        let file = ps2_rt::fs::asset(name).ok()?;
        Some(self.add(Sound::from_wav(&file).ok()?))
    }

    /// Plays a sound once at `volume` (0..=255).
    pub fn play(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.mixer.play(sound, volume)
    }

    /// Plays a sound over and over until stopped.
    pub fn play_looped(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.mixer.play_looped(sound, volume)
    }

    pub fn set_volume(&mut self, voice: Voice, volume: u8) {
        self.mixer.set_volume(voice, volume);
    }

    /// Speed and pitch of a playing sound: 1000 is as recorded, 2000 an octave higher.
    pub fn set_pitch(&mut self, voice: Voice, per_mille: u32) {
        self.mixer.set_pitch(voice, per_mille);
    }

    pub fn stop(&mut self, voice: Voice) {
        self.mixer.stop(voice);
    }

    pub fn is_playing(&mut self, voice: Voice) -> bool {
        self.mixer.is_playing(voice)
    }

    /// False if the console's sound driver is missing (the game then runs without sound).
    pub fn available(&self) -> bool {
        !self.opened || self.output.is_some()
    }
}

/// Mixes the next frame of sound and queues it. Runs once per frame.
pub(crate) fn play(mut audio: ResMut<Audio>, display: Res<crate::Display>) {
    let audio = &mut *audio;
    if !audio.opened {
        audio.opened = true;
        audio.output = Output::open();
        if audio.output.is_none() {
            ps2_rt::println!("no sound: the sound driver (audsrv.irx) could not be loaded");
        }
    }
    let Some(output) = &mut audio.output else {
        return;
    };
    let hz = if display.screen.height == 512 { 50 } else { 60 };
    let samples = output.wanted((SAMPLE_RATE / hz) as usize);
    audio.buffer.resize(samples, 0);
    audio.mixer.mix(&mut audio.buffer);
    output.queue(&audio.buffer);
}
