//! Where the mixed sound goes.
//!
//! [`Output::queue`] takes the next samples; call it once per frame with one frame's worth
//! (`SAMPLE_RATE / 50` on a PAL console). [`Output::queue_stereo`] takes a frame mixed for
//! two speakers instead: pairs of samples, left then right. A game may hand over either
//! from one frame to the next.
use alloc::vec::Vec;

/// The console: PS2SDK's `audsrv` driver, which runs on the I/O processor and feeds the
/// sound chip. `audsrv.irx` is loaded at run time from next to the program (`host:` under
/// ps2link, the disc otherwise); `./x` and the disc builder put it there.
#[cfg(target_arch = "mips64")]
mod imp {
    use alloc::vec::Vec;
    use core::ffi::{c_char, c_int};

    #[repr(C)]
    struct Format {
        freq: c_int,
        bits: c_int,
        channels: c_int,
    }

    // PS2SDK's client library for audsrv (libaudsrv, LGPL: see NOTICE.md).
    unsafe extern "C" {
        fn audsrv_init() -> c_int;
        fn audsrv_set_format(format: *mut Format) -> c_int;
        fn audsrv_set_volume(volume: c_int) -> c_int;
        fn audsrv_play_audio(chunk: *const c_char, bytes: c_int) -> c_int;
        /// Bytes waiting in the driver's buffer, not yet played.
        fn audsrv_queued() -> c_int;
        fn printf(format: *const c_char, ...) -> c_int;
    }

    /// Where mixed samples go: the console's sound driver.
    pub struct Output {
        /// The driver's format: how many of its samples last as long as one of ours (1, or
        /// 2 at twice our rate), and whether it takes one channel or two.
        faster: usize,
        channels: usize,
        /// Whether the driver has been asked for two channels (it is asked once).
        asked_for_stereo: bool,
        converted: Vec<i16>,
    }

    /// Samples of silence that start the driver: one of the blocks it feeds the sound
    /// chip with, a hundredth of a second.
    const START: usize = 256;

    /// Asks the driver for a format; true if it accepts.
    fn set_format(freq: c_int, channels: c_int) -> bool {
        let mut format = Format {
            freq,
            bits: 16,
            channels,
        };
        unsafe { audsrv_set_format(&mut format) == 0 }
    }

    impl Output {
        /// Loads the driver and sets the format. `None` if the driver is missing or refuses;
        /// the reason is printed, because a silent game is hard to diagnose otherwise.
        pub fn open() -> Option<Output> {
            use ps2_sys::sif::{SifInitRpc, SifLoadModule};
            unsafe {
                SifInitRpc(0);
                // The sound chip's low-level driver is in the console's ROM.
                if SifLoadModule(c"rom0:LIBSD".as_ptr(), 0, core::ptr::null()) < 0 {
                    printf(c"audio: rom0:LIBSD did not load\n".as_ptr());
                    return None;
                }
                let places = [
                    c"host:audsrv.irx",
                    c"cdrom0:\\AUDSRV.IRX;1",
                    c"mass:audsrv.irx",
                ];
                if !places
                    .iter()
                    .any(|p| SifLoadModule(p.as_ptr(), 0, core::ptr::null()) >= 0)
                {
                    printf(c"audio: audsrv.irx was not found next to the program\n".as_ptr());
                    return None;
                }
                let started = audsrv_init();
                if started != 0 {
                    printf(
                        c"audio: the sound driver did not start (audsrv_init = %d)\n".as_ptr(),
                        started,
                    );
                    return None;
                }
                // The driver accepts only some formats. Try ours first, then stereo, then the
                // sound chip's own rate; `queue` converts to whichever was accepted.
                let rate = crate::SAMPLE_RATE as c_int;
                for (freq, channels) in [(rate, 1), (rate, 2), (rate * 2, 2)] {
                    if set_format(freq, channels) {
                        audsrv_set_volume(100); // the driver's maximum
                        let mut output = Output {
                            faster: (freq / rate) as usize,
                            channels: channels as usize,
                            asked_for_stereo: channels == 2,
                            converted: Vec::new(),
                        };
                        // The driver begins to play, and so to empty its buffer, when it is
                        // first handed samples, but says from the start that half of the
                        // buffer (1280 of our samples) is waiting. That is more than the
                        // three frames `wanted` keeps queued at 60 frames a second (1200):
                        // without this block of silence nothing would ever be wanted, and
                        // the game would stay silent.
                        output.queue(&[0; START]);
                        return Some(output);
                    }
                }
                printf(c"audio: the sound driver accepted none of the formats tried\n".as_ptr());
                None
            }
        }

        /// How many samples to mix this frame, given that a frame nominally lasts `nominal`.
        ///
        /// The driver plays from a small buffer at its own steady pace, while frames come
        /// at the TV's pace, which is never exactly the same and stumbles when a frame
        /// takes too long. Handing over a fixed amount per frame would slowly overfill or
        /// drain that buffer (a click each time). So ask the driver how much it still
        /// holds and top it up to three frames' worth: a late frame is covered by what
        /// is queued, and the next one makes up for it.
        pub fn wanted(&self, nominal: usize) -> usize {
            let queued =
                unsafe { audsrv_queued() }.max(0) as usize / (2 * self.faster * self.channels);
            (nominal * 3).saturating_sub(queued).min(nominal * 2)
        }

        /// A frame of samples for one speaker, at [`SAMPLE_RATE`](crate::SAMPLE_RATE).
        pub fn queue(&mut self, samples: &[i16]) {
            // Mono at our rate becomes the driver's format by repeating each sample.
            self.converted.clear();
            for &sample in samples {
                self.converted
                    .extend(core::iter::repeat_n(sample, self.faster * self.channels));
            }
            self.play();
        }

        /// A frame mixed for two speakers: pairs of samples, left then right.
        ///
        /// The driver was opened with one channel if it took that (half the bytes to send
        /// for a game that never pans a sound). The first time a frame for two speakers
        /// arrives it is asked for two, and keeps them from then on. What was still
        /// waiting in its buffer in the old format (a few frames) is then played in the
        /// new one: a blip, once. If it refuses, both speakers get the mean.
        pub fn queue_stereo(&mut self, pairs: &[i16]) {
            if !self.asked_for_stereo {
                self.asked_for_stereo = true;
                let rate = crate::SAMPLE_RATE as c_int;
                if set_format(rate, 2) {
                    (self.faster, self.channels) = (1, 2);
                } else if set_format(rate * 2, 2) {
                    (self.faster, self.channels) = (2, 2);
                } else {
                    // As it was (a refused format should have changed nothing; make sure).
                    set_format(rate * self.faster as c_int, 1);
                }
            }
            self.converted.clear();
            for pair in pairs.as_chunks::<2>().0 {
                for _ in 0..self.faster {
                    if self.channels == 2 {
                        self.converted.extend_from_slice(pair);
                    } else {
                        self.converted
                            .push(((pair[0] as i32 + pair[1] as i32) / 2) as i16);
                    }
                }
            }
            self.play();
        }

        fn play(&mut self) {
            unsafe {
                audsrv_play_audio(
                    self.converted.as_ptr().cast(),
                    (self.converted.len() * 2) as c_int,
                )
            };
        }
    }
}

/// The web: the page's JavaScript plays the samples (see `web/ps2.js`).
#[cfg(target_arch = "wasm32")]
mod imp {
    use alloc::vec::Vec;
    use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};

    #[link(wasm_import_module = "ps2")]
    unsafe extern "C" {
        fn ps2_audio(samples: *const i16, count: usize, rate: u32);
    }

    /// The frame being handed over, as mixed for two speakers; null when it was mixed
    /// for one, and between frames.
    static PAIRS: AtomicPtr<i16> = AtomicPtr::new(core::ptr::null_mut());

    /// For the page to call from inside `ps2_audio`: where that frame's samples are as
    /// pairs (left, right), `count` of them, or 0 if the frame is for one speaker.
    ///
    /// A frame for two speakers is not a new import, which a page written before there
    /// was one would not have, and without which no game would load there. `ps2_audio`
    /// always gets what it always got, one sample per moment (for such a frame the mean
    /// of the two sides), and a page that knows of this function asks it for more.
    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_audio_pairs() -> *const i16 {
        PAIRS.load(Relaxed)
    }

    /// Where mixed samples go: the web page, which plays them.
    pub struct Output {
        /// A frame for two speakers, mixed down for a page that plays one.
        mean: Vec<i16>,
    }

    impl Output {
        /// Always there: the page plays what it is handed.
        pub fn open() -> Option<Output> {
            Some(Output { mean: Vec::new() })
        }

        /// How many samples to mix this frame: off-console, exactly one frame's worth.
        pub fn wanted(&self, nominal: usize) -> usize {
            nominal
        }

        /// A frame of samples for one speaker, at [`SAMPLE_RATE`](crate::SAMPLE_RATE).
        pub fn queue(&mut self, samples: &[i16]) {
            unsafe { ps2_audio(samples.as_ptr(), samples.len(), crate::SAMPLE_RATE) };
        }

        /// A frame mixed for two speakers: pairs of samples, left then right.
        pub fn queue_stereo(&mut self, pairs: &[i16]) {
            self.mean.clear();
            let means = pairs.as_chunks::<2>().0.iter();
            self.mean
                .extend(means.map(|pair| ((pair[0] as i32 + pair[1] as i32) / 2) as i16));
            PAIRS.store(pairs.as_ptr().cast_mut(), Relaxed);
            self.queue_mean();
            PAIRS.store(core::ptr::null_mut(), Relaxed);
        }

        fn queue_mean(&self) {
            unsafe { ps2_audio(self.mean.as_ptr(), self.mean.len(), crate::SAMPLE_RATE) };
        }
    }
}

/// A PC: this crate uses no sound device itself. With `PS2_AUDIO_DUMP=<file.wav>`
/// everything queued is written to that file, which is how to listen to (or test) a game's
/// sound without one. The file has one channel for as long as every frame was mixed for
/// one speaker (so a game that pans nothing writes the file it always wrote); at the
/// first frame for two it is rewritten with two channels and stays so. Whoever does own a sound device (the window of `bevy_ps2`) takes the
/// samples as well, through [`set_device`].
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
mod imp {
    use std::io::{Read, Seek, SeekFrom, Write};
    use std::sync::OnceLock;

    /// A sound device on a PC, as three functions.
    pub struct Device {
        /// How many samples it wants this frame, given that a frame nominally lasts
        /// `nominal` samples: what keeps its buffer topped up, as on the console.
        pub wanted: fn(nominal: usize) -> usize,
        /// Takes the frame's samples.
        pub queue: fn(samples: &[i16]),
        /// Takes a frame mixed for two speakers: pairs of samples, left then right.
        pub queue_stereo: fn(pairs: &[i16]),
    }

    static DEVICE: OnceLock<Device> = OnceLock::new();

    /// Sends everything queued from now on to `device` too. The first call wins.
    pub fn set_device(device: Device) {
        let _ = DEVICE.set(device);
    }

    /// Where mixed samples go: a sound device if one was set, and the file named by
    /// `PS2_AUDIO_DUMP` if that is set.
    pub struct Output {
        file: Option<std::fs::File>,
        /// Bytes of samples in the file, and how many channels it has (1 or 2).
        written: u32,
        channels: u32,
    }

    impl Output {
        /// Always there. Starts the file named by `PS2_AUDIO_DUMP`, if that is set.
        pub fn open() -> Option<Output> {
            // Read as well as written: going over to two channels reads it back.
            let file = std::env::var_os("PS2_AUDIO_DUMP").and_then(|path| {
                let mut options = std::fs::OpenOptions::new();
                options.read(true).write(true).create(true).truncate(true);
                options.open(path).ok()
            });
            Some(Output {
                file,
                written: 0,
                channels: 1,
            })
        }

        /// How many samples to mix this frame: exactly one frame's worth, unless a sound
        /// device asks for more or fewer.
        pub fn wanted(&self, nominal: usize) -> usize {
            match DEVICE.get() {
                Some(device) => (device.wanted)(nominal),
                None => nominal,
            }
        }

        /// A frame of samples for one speaker, at [`SAMPLE_RATE`](crate::SAMPLE_RATE).
        pub fn queue(&mut self, samples: &[i16]) {
            if let Some(device) = DEVICE.get() {
                (device.queue)(samples);
            }
            if self.file.is_none() {
                return;
            }
            if self.channels == 2 {
                // The file has two channels by now: the same in both.
                let pairs: super::Vec<i16> = samples.iter().flat_map(|s| [*s, *s]).collect();
                self.write(&pairs);
            } else {
                self.write(samples);
            }
        }

        /// A frame mixed for two speakers: pairs of samples, left then right.
        pub fn queue_stereo(&mut self, pairs: &[i16]) {
            if let Some(device) = DEVICE.get() {
                (device.queue_stereo)(pairs);
            }
            let Some(file) = &mut self.file else { return };
            if self.channels == 1 {
                // Everything so far was written once; write it again for both channels.
                let mut old = super::Vec::new();
                let _ = file
                    .seek(SeekFrom::Start(44))
                    .and_then(|_| file.read_to_end(&mut old));
                let samples = old.as_chunks::<2>().0.iter();
                let both: super::Vec<u8> = samples.flat_map(|s| [s[0], s[1], s[0], s[1]]).collect();
                let _ = file
                    .seek(SeekFrom::Start(44))
                    .and_then(|_| file.write_all(&both));
                (self.channels, self.written) = (2, both.len() as u32);
            }
            self.write(pairs);
        }

        /// Adds samples to the end of the file and brings its header up to date.
        fn write(&mut self, samples: &[i16]) {
            let Some(file) = &mut self.file else { return };
            self.written += samples.len() as u32 * 2;
            let rate = crate::SAMPLE_RATE;
            let channels = self.channels;
            // Rewrite the 44-byte header with the new length each time, so the file is a
            // valid WAV whenever the program stops.
            let mut header = super::Vec::with_capacity(44);
            header.extend_from_slice(b"RIFF");
            header.extend_from_slice(&(36 + self.written).to_le_bytes());
            header.extend_from_slice(b"WAVEfmt ");
            header.extend_from_slice(&16u32.to_le_bytes());
            header.extend_from_slice(&[1, 0, channels as u8, 0]); // PCM, one or two channels
            header.extend_from_slice(&rate.to_le_bytes());
            header.extend_from_slice(&(rate * 2 * channels).to_le_bytes());
            header.extend_from_slice(&[2 * channels as u8, 0, 16, 0]); // bytes per frame, 16 bits
            header.extend_from_slice(b"data");
            header.extend_from_slice(&self.written.to_le_bytes());
            let bytes: super::Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
            let _ = file
                .seek(SeekFrom::Start(0))
                .and_then(|_| file.write_all(&header));
            let _ = file
                .seek(SeekFrom::End(0))
                .and_then(|_| file.write_all(&bytes));
        }
    }
}

pub use imp::Output;
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
pub use imp::{Device, set_device};

// `Vec` is named here for the PC backend (`super::Vec`); the others bring their own.
#[allow(unused_imports)]
use Vec as _;
