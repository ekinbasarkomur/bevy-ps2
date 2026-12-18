//! The game's sound, out of this machine's speakers.
//!
//! The mixer makes one frame's worth of samples per frame, on the game's thread; the
//! sound device takes samples whenever it likes, on a thread of its own, at its own
//! steady pace. Between the two is a buffer ([`RING`]). As with the console's sound
//! driver (see `ps2_audio::Output::wanted`), the game does not hand over a fixed amount
//! per frame, which would slowly drain or overfill the buffer: each frame it tops the
//! buffer up to about three frames' worth, so a late frame is covered by what is
//! waiting, and the next one makes up for it.
//!
//! The mixer's samples come at 24,000 a second, for one speaker or (in a frame with a
//! panned sound) for two. The device is opened as it is already set up (asking it for
//! another rate would change it for every other program too), and the samples are
//! stretched to its rate on the way out. The buffer always holds pairs, left and right:
//! a frame for one speaker is put in as pairs of the same. The device's first channel
//! gets the left, its second the right, any further ones the two in turn; a device with
//! one channel gets their mean.
#![cfg_attr(test, allow(dead_code))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::collections::VecDeque;
use std::string::{String, ToString};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

/// The mixer's rate.
const RATE: u32 = ps2_audio::SAMPLE_RATE;
/// The most the buffer holds: a second. More than that is dropped.
const CAPACITY: usize = RATE as usize;

struct Ring {
    /// Pairs of samples: left, right.
    samples: VecDeque<[i16; 2]>,
    /// How full the game keeps the buffer, in samples (worked out in [`wanted`]).
    target: usize,
    /// Whether the device is being fed. Not until the buffer has first filled, and not
    /// after it ran dry until it has filled again: one gap instead of a rattle.
    playing: bool,
}

/// `None` until a device plays, and for good if none does.
static RING: Mutex<Option<Ring>> = Mutex::new(None);
/// Samples the game mixed, samples the device took, and how often it found none.
static QUEUED: AtomicU64 = AtomicU64::new(0);
static PLAYED: AtomicU64 = AtomicU64::new(0);
static UNDERRUNS: AtomicU64 = AtomicU64::new(0);
/// The most samples the device has taken in one go.
static LARGEST_TAKE: AtomicUsize = AtomicUsize::new(0);

/// What `ps2-audio` is given as the PC's sound device.
pub const DEVICE: ps2_audio::Device = ps2_audio::Device {
    wanted,
    queue,
    queue_stereo,
};

/// (mixed, taken by the device, underruns) so far.
pub fn counts() -> (u64, u64, u64) {
    (
        QUEUED.load(Relaxed),
        PLAYED.load(Relaxed),
        UNDERRUNS.load(Relaxed),
    )
}

/// The game's thread: how many samples to mix this frame.
fn wanted(nominal: usize) -> usize {
    let mut ring = RING.lock().unwrap();
    let Some(ring) = ring.as_mut() else {
        return nominal;
    };
    // Three frames' worth, or more if the device takes more than half a frame at a time.
    ring.target = nominal * 2 + nominal.max(LARGEST_TAKE.load(Relaxed) * 2);
    ring.target
        .saturating_sub(ring.samples.len())
        .min(nominal * 2)
}

/// The game's thread: the frame's samples, mixed for one speaker.
fn queue(samples: &[i16]) {
    put(samples.iter().map(|sample| [*sample, *sample]));
}

/// The game's thread: the frame's samples, mixed for two: left, right, left, right.
fn queue_stereo(pairs: &[i16]) {
    put(pairs.as_chunks::<2>().0.iter().copied());
}

fn put(pairs: impl ExactSizeIterator<Item = [i16; 2]>) {
    let mut ring = RING.lock().unwrap();
    let Some(ring) = ring.as_mut() else { return };
    let room = CAPACITY - ring.samples.len();
    QUEUED.fetch_add(pairs.len() as u64, Relaxed);
    // Within the room it was made with, the buffer never asks for memory.
    ring.samples.extend(pairs.take(room));
    if ring.samples.len() >= ring.target {
        ring.playing = true;
    }
}

/// Opens the default sound device and starts it. Without one the game runs silent, and
/// one line says why. The stream plays for as long as the value returned is kept.
pub fn open() -> Option<Stream> {
    match start() {
        Ok(stream) => Some(stream),
        Err(reason) => {
            *RING.lock().unwrap() = None;
            ps2_rt::println!("no sound ({reason}): the game runs silent");
            None
        }
    }
}

fn start() -> Result<Stream, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("there is no sound device")?;
    let config = device
        .default_output_config()
        .map_err(|error| error.to_string())?;
    *RING.lock().unwrap() = Some(Ring {
        samples: VecDeque::with_capacity(CAPACITY),
        target: 0,
        playing: false,
    });
    let format = config.sample_format();
    let config: StreamConfig = config.into();
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, config),
        SampleFormat::I16 => build::<i16>(&device, config),
        SampleFormat::U16 => build::<u16>(&device, config),
        SampleFormat::I32 => build::<i32>(&device, config),
        SampleFormat::U8 => build::<u8>(&device, config),
        other => return Err(std::format!("its sample format {other} is not one of ours")),
    }?;
    stream.play().map_err(|error| error.to_string())?;
    Ok(stream)
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
) -> Result<Stream, String> {
    let channels = config.channels as usize;
    let rate = config.sample_rate;
    // Between two of the mixer's samples: how far (in `rate`ths), the one behind, the
    // one ahead.
    let (mut step, mut behind, mut ahead) = (0u32, [0f32; 2], [0f32; 2]);
    let fill = move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
        // The device's thread is not the game's (see `ps2_rt::heap::uncounted_thread`).
        ps2_rt::heap::uncounted_thread();
        let mut ring = RING.lock().unwrap();
        let mut taken = 0;
        for frame in out.chunks_mut(channels.max(1)) {
            step += RATE;
            while step >= rate {
                step -= rate;
                behind = ahead;
                ahead = match ring.as_mut() {
                    Some(ring) if ring.playing => match ring.samples.pop_front() {
                        Some(pair) => {
                            taken += 1;
                            pair.map(|sample| sample as f32 / 32768.0)
                        }
                        None => {
                            ring.playing = false;
                            UNDERRUNS.fetch_add(1, Relaxed);
                            [0.0; 2]
                        }
                    },
                    _ => [0.0; 2],
                };
            }
            let along = step as f32 / rate as f32;
            let side = |side: usize| behind[side] + (ahead[side] - behind[side]) * along;
            let (left, right) = (side(0), side(1));
            if let [only] = frame {
                *only = T::from_sample((left + right) * 0.5);
            } else {
                for (channel, value) in frame.iter_mut().zip([left, right].into_iter().cycle()) {
                    *channel = T::from_sample(value);
                }
            }
        }
        PLAYED.fetch_add(taken as u64, Relaxed);
        LARGEST_TAKE.fetch_max(taken, Relaxed);
    };
    device
        .build_output_stream(config, fill, |_| {}, None)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_for_one_speaker_and_for_two_share_the_buffer() {
        *RING.lock().unwrap() = Some(Ring {
            samples: VecDeque::with_capacity(CAPACITY),
            target: 0,
            playing: false,
        });
        let before = QUEUED.load(Relaxed);
        queue(&[1, -2]);
        queue_stereo(&[3, 4, -5, 6]);
        let ring = RING.lock().unwrap().take().unwrap();
        // One speaker's samples go to both sides; two speakers' pairs stay as they are.
        assert_eq!(ring.samples, [[1, 1], [-2, -2], [3, 4], [-5, 6]]);
        assert_eq!(QUEUED.load(Relaxed) - before, 4);
        assert_eq!(wanted(480), 480); // no device: one frame's worth
    }
}
