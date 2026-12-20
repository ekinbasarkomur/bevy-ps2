//! Sound for PS2 games.
//!
//! - [`Sound`]: a short recording in memory (16-bit, mono, [`SAMPLE_RATE`] samples a second),
//!   made in code ([`Sound::tone`], [`Sound::noise`]) or read from a WAV file ([`Sound::from_wav`]).
//! - [`Mixer`]: plays up to [`VOICES`] sounds at once, each with its own volume and pitch,
//!   and adds them into one stream. Plain integer code, the same on every platform.
//!   Sounds belong to a [`Group`] with its own volume control ([`Volumes`]), can fade in
//!   and out, and can be placed between two speakers ([`Playback`]); a mix in which
//!   nothing is off the middle is made for one speaker, as it always was.
//! - [`Output`]: where the stream goes: the console's sound chip (through PS2SDK's `audsrv`
//!   driver), the browser's audio, or on a PC a WAV file and whoever owns a sound device
//!   (`set_device`: the window of `bevy_ps2`).
//!
//! - [`Music`]: a long recording played from its file a little at a time, added to the mix.
//!
//! A game mixes one TV frame's worth of samples per frame and hands it to the output.
//! (In a Bevy game the `bevy_ps2` plugin does that: use its `Audio` resource.)
//!
//! ```
//! use ps2_audio::{Mixer, Sound, SAMPLE_RATE};
//!
//! let mut mixer = Mixer::new();
//! let ping = mixer.add(Sound::tone(880, 100, 200));       // 880 Hz for 100 ms
//! let voice = mixer.play(ping, 255).unwrap();
//! // One PAL frame's worth of samples: a fiftieth of a second.
//! let mut frame = vec![0i16; (SAMPLE_RATE / 50) as usize];
//! mixer.mix(&mut frame);
//! assert!(frame.iter().any(|sample| *sample != 0));
//! assert!(mixer.is_playing(voice));
//! ```
#![no_std]
extern crate alloc;
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
extern crate std;

mod mixer;
mod music;
mod output;
mod sound;

pub use mixer::{Group, Mixer, Playback, SoundId, VOICES, Voice, Volumes};
pub use music::{Music, MusicError};
pub use output::Output;
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
pub use output::{Device, set_device};
pub use sound::{Sound, WavError};

/// Samples per second of everything in this crate. Half the sound chip's own rate: plenty
/// for game sounds, and half the mixing work.
pub const SAMPLE_RATE: u32 = 24_000;
