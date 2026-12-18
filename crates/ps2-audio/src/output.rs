//! Where the mixed sound goes.
//!
//! [`Output::queue`] takes the next samples; call it once per frame with one frame's worth
//! (`SAMPLE_RATE / 50` on a PAL console).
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

    pub struct Output {
        /// How many times each mixed sample is written: 1 for our own format, 2 for stereo,
        /// 4 for stereo at twice the rate.
        repeat: usize,
        converted: Vec<i16>,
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
                    let mut format = Format {
                        freq,
                        bits: 16,
                        channels,
                    };
                    if audsrv_set_format(&mut format) == 0 {
                        audsrv_set_volume(100); // the driver's maximum
                        return Some(Output {
                            repeat: (freq / rate * channels) as usize,
                            converted: Vec::new(),
                        });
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
            let queued = unsafe { audsrv_queued() }.max(0) as usize / (2 * self.repeat);
            (nominal * 3).saturating_sub(queued).min(nominal * 2)
        }

        pub fn queue(&mut self, samples: &[i16]) {
            // Mono at our rate becomes the driver's format by repeating each sample.
            self.converted.clear();
            for &sample in samples {
                self.converted
                    .extend(core::iter::repeat_n(sample, self.repeat));
            }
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
    #[link(wasm_import_module = "ps2")]
    unsafe extern "C" {
        fn ps2_audio(samples: *const i16, count: usize, rate: u32);
    }

    pub struct Output;

    impl Output {
        pub fn open() -> Option<Output> {
            Some(Output)
        }

        /// How many samples to mix this frame: off-console, exactly one frame's worth.
        pub fn wanted(&self, nominal: usize) -> usize {
            nominal
        }

        pub fn queue(&mut self, samples: &[i16]) {
            unsafe { ps2_audio(samples.as_ptr(), samples.len(), crate::SAMPLE_RATE) };
        }
    }
}

/// A PC: this crate uses no sound device itself. With `PS2_AUDIO_DUMP=<file.wav>`
/// everything queued is written to that file, which is how to listen to (or test) a game's
/// sound without one. Whoever does own a sound device (the window of `bevy_ps2`) takes the
/// samples as well, through [`set_device`].
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
mod imp {
    use std::io::{Seek, SeekFrom, Write};
    use std::sync::OnceLock;

    /// A sound device on a PC, as two functions.
    pub struct Device {
        /// How many samples it wants this frame, given that a frame nominally lasts
        /// `nominal` samples: what keeps its buffer topped up, as on the console.
        pub wanted: fn(nominal: usize) -> usize,
        /// Takes the frame's samples.
        pub queue: fn(samples: &[i16]),
    }

    static DEVICE: OnceLock<Device> = OnceLock::new();

    /// Sends everything queued from now on to `device` too. The first call wins.
    pub fn set_device(device: Device) {
        let _ = DEVICE.set(device);
    }

    pub struct Output {
        file: Option<std::fs::File>,
        written: u32,
    }

    impl Output {
        pub fn open() -> Option<Output> {
            let file = std::env::var_os("PS2_AUDIO_DUMP")
                .and_then(|path| std::fs::File::create(path).ok());
            Some(Output { file, written: 0 })
        }

        /// How many samples to mix this frame: exactly one frame's worth, unless a sound
        /// device asks for more or fewer.
        pub fn wanted(&self, nominal: usize) -> usize {
            match DEVICE.get() {
                Some(device) => (device.wanted)(nominal),
                None => nominal,
            }
        }

        pub fn queue(&mut self, samples: &[i16]) {
            if let Some(device) = DEVICE.get() {
                (device.queue)(samples);
            }
            let Some(file) = &mut self.file else { return };
            self.written += samples.len() as u32 * 2;
            let rate = crate::SAMPLE_RATE;
            // Rewrite the 44-byte header with the new length each time, so the file is a
            // valid WAV whenever the program stops.
            let mut header = super::Vec::with_capacity(44);
            header.extend_from_slice(b"RIFF");
            header.extend_from_slice(&(36 + self.written).to_le_bytes());
            header.extend_from_slice(b"WAVEfmt ");
            header.extend_from_slice(&16u32.to_le_bytes());
            header.extend_from_slice(&[1, 0, 1, 0]); // PCM, mono
            header.extend_from_slice(&rate.to_le_bytes());
            header.extend_from_slice(&(rate * 2).to_le_bytes());
            header.extend_from_slice(&[2, 0, 16, 0]); // 2 bytes per sample, 16 bits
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

// `Vec` is only used by the PC backend.
#[allow(unused_imports)]
use Vec as _;
