//! A controller's state frame by frame, kept small: for tests and demos.
//!
//! A [`Recording`] is what one controller did over a number of frames. It comes from
//! one of three places: written in code ([`Recording::hold`], [`Recording::stick`]…),
//! taken from the real controller while somebody plays
//! ([`Controllers::record`](crate::Controllers::record)), or read from a file
//! ([`Recording::load`]). [`Controllers::play`](crate::Controllers::play) then feeds it
//! to the game in place of the controller, the same on every run and every platform.
//!
//! Frames that do not differ are stored once with a count, so a script of a few steps
//! is a few entries, and a minute of real play about 30 KB.
use crate::input::bits;
use alloc::vec::Vec;
use bevy_input::gamepad::GamepadButton;
use bevy_math::Vec2;
use ps2_pad::{Buttons, Input};

/// The same state for `frames` frames; `None` = no controller plugged in.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Run {
    frames: u16,
    input: Option<Input>,
}

/// What a file of a recording starts with, and the version of the layout after it.
const MAGIC: &[u8; 4] = b"PS2I";
const VERSION: u8 = 1;
const HEADER: usize = 8;
/// Bytes per run: frames (2), plugged in (1), buttons (2), left x y, right x y.
const RUN: usize = 9;

/// Why a recording could not be read or written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordingError {
    /// The bytes are not a recording, or one from a version this engine does not know.
    NotARecording,
    /// The bytes stop in the middle of an entry.
    Truncated,
    /// The file could not be read or written; holds the system's error code.
    File(i32),
}

/// What one controller did, frame by frame. See the [module](self) text.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Recording {
    runs: Vec<Run>,
    frames: u32,
    /// The most entries this recording may hold; `None` = it grows as needed.
    limit: Option<usize>,
}

impl Recording {
    /// An empty recording that grows as needed: for one written in code.
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty recording with room for `entries` changes of state, which it never
    /// exceeds: all its memory is taken here, none while recording. A frame that
    /// differs from the one before takes one entry, so `entries` frames always fit.
    pub fn with_capacity(entries: usize) -> Self {
        Recording {
            runs: Vec::with_capacity(entries),
            frames: 0,
            limit: Some(entries),
        }
    }

    /// How many frames it lasts.
    pub fn frames(&self) -> u32 {
        self.frames
    }

    /// True if nothing has been recorded.
    pub fn is_empty(&self) -> bool {
        self.frames == 0
    }

    /// Adds `frames` frames of one state. False if a fixed capacity is used up (then
    /// nothing is added).
    pub(crate) fn push(&mut self, input: Option<Input>, frames: u32) -> bool {
        let mut left = frames;
        while left > 0 {
            if let Some(last) = self.runs.last_mut()
                && last.input == input
                && last.frames < u16::MAX
            {
                let add = left.min((u16::MAX - last.frames) as u32);
                last.frames += add as u16;
                left -= add;
                self.frames += add;
                continue;
            }
            if self.limit.is_some_and(|limit| self.runs.len() >= limit) {
                return false;
            }
            self.runs.push(Run { frames: 0, input });
        }
        true
    }

    /// Entry `index`: a state and how many frames it lasts.
    pub(crate) fn run(&self, index: usize) -> Option<(u16, Option<Input>)> {
        self.runs.get(index).map(|run| (run.frames, run.input))
    }

    /// Then: nothing touched for `frames` frames.
    pub fn wait(self, frames: u32) -> Self {
        self.state(Vec2::ZERO, Vec2::ZERO, &[], frames)
    }

    /// Then: `button` held down for `frames` frames. One frame is a tap; the game sees
    /// `just_pressed` in the first frame and `just_released` in the frame after the last.
    pub fn hold(self, button: GamepadButton, frames: u32) -> Self {
        self.state(Vec2::ZERO, Vec2::ZERO, &[button], frames)
    }

    /// Then: all of `buttons` held down together for `frames` frames.
    pub fn hold_all(self, buttons: &[GamepadButton], frames: u32) -> Self {
        self.state(Vec2::ZERO, Vec2::ZERO, buttons, frames)
    }

    /// Then: the left stick held at (`x`, `y`) for `frames` frames; −1 to 1, right and
    /// up positive, as `Gamepad::left_stick` reports it.
    pub fn stick(self, x: f32, y: f32, frames: u32) -> Self {
        self.state(Vec2::new(x, y), Vec2::ZERO, &[], frames)
    }

    /// Then: both sticks and a set of buttons, for `frames` frames. What the other
    /// steps are made of.
    pub fn state(
        mut self,
        left: Vec2,
        right: Vec2,
        buttons: &[GamepadButton],
        frames: u32,
    ) -> Self {
        let mut held = Buttons(0);
        for &button in buttons {
            held = held | bits(button);
        }
        // The console counts a stick from −128 to 127 with down positive.
        let raw = |v: f32| bevy_math::ops::round(v.clamp(-1.0, 1.0) * 127.0) as i8;
        let input = Input {
            buttons: held,
            left: (raw(left.x), raw(-left.y)),
            right: (raw(right.x), raw(-right.y)),
        };
        self.push(Some(input), frames);
        self
    }

    /// Then: no controller plugged in for `frames` frames.
    pub fn unplugged(mut self, frames: u32) -> Self {
        self.push(None, frames);
        self
    }

    /// The recording as bytes, for a file: 8 bytes of heading, then 9 per entry.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER + self.runs.len() * RUN);
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&[VERSION, 0, 0, 0]);
        for run in &self.runs {
            let input = run.input.unwrap_or_default();
            bytes.extend_from_slice(&run.frames.to_le_bytes());
            bytes.push(run.input.is_some() as u8);
            bytes.extend_from_slice(&input.buttons.0.to_le_bytes());
            for v in [input.left.0, input.left.1, input.right.0, input.right.1] {
                bytes.push(v as u8);
            }
        }
        bytes
    }

    /// A recording from the bytes [`Recording::to_bytes`] made.
    pub fn from_bytes(bytes: &[u8]) -> Result<Recording, RecordingError> {
        if bytes.len() < HEADER || &bytes[..4] != MAGIC || bytes[4] != VERSION {
            return Err(RecordingError::NotARecording);
        }
        let (runs, rest) = bytes[HEADER..].as_chunks::<RUN>();
        if !rest.is_empty() {
            return Err(RecordingError::Truncated);
        }
        let mut recording = Recording::new();
        for run in runs {
            let input = Input {
                buttons: Buttons(u16::from_le_bytes([run[3], run[4]])),
                left: (run[5] as i8, run[6] as i8),
                right: (run[7] as i8, run[8] as i8),
            };
            let frames = u16::from_le_bytes([run[0], run[1]]) as u32;
            recording.push((run[2] != 0).then_some(input), frames);
        }
        Ok(recording)
    }

    /// Writes the recording to a file (`host:demo.pad` is `demo.pad` on the development
    /// machine; see `ps2_rt::fs` for the other devices). A web page cannot write files.
    pub fn save(&self, path: &str) -> Result<(), RecordingError> {
        ps2_rt::fs::write(path, &self.to_bytes()).map_err(|error| RecordingError::File(error.0))
    }

    /// Reads a recording from a file written by [`Recording::save`]. For one that
    /// ships with the game in `assets/`, use
    /// `Recording::from_bytes(&ps2_rt::fs::asset("demo.pad")?)`.
    pub fn load(path: &str) -> Result<Recording, RecordingError> {
        let bytes = ps2_rt::fs::read(path).map_err(|error| RecordingError::File(error.0))?;
        Recording::from_bytes(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames_of(recording: &Recording) -> Vec<Option<Input>> {
        let mut all = Vec::new();
        let mut index = 0;
        while let Some((frames, input)) = recording.run(index) {
            all.extend((0..frames).map(|_| input));
            index += 1;
        }
        all
    }

    #[test]
    fn a_script_is_what_its_steps_say() {
        let script = Recording::new()
            .wait(3)
            .hold(GamepadButton::South, 2)
            .stick(1.0, -0.5, 4)
            .hold_all(&[GamepadButton::DPadLeft, GamepadButton::East], 1)
            .unplugged(2);
        assert_eq!(script.frames(), 12);
        let frames = frames_of(&script);
        assert_eq!(frames.len(), 12);
        assert_eq!(frames[0], Some(Input::default()));
        assert_eq!(frames[3].unwrap().buttons, Buttons::CROSS);
        assert_eq!(frames[4].unwrap().buttons, Buttons::CROSS);
        // Right is positive on both; up is negative on the console.
        assert_eq!(frames[5].unwrap().left, (127, 64));
        assert_eq!(frames[9].unwrap().buttons, Buttons::LEFT | Buttons::CIRCLE);
        assert_eq!(frames[10], None);
    }

    #[test]
    fn equal_frames_share_an_entry() {
        let mut recording = Recording::new().wait(10).wait(5);
        assert_eq!(recording.runs.len(), 1);
        assert_eq!(recording.frames(), 15);
        // A run longer than its 16-bit count carries over into the next entry.
        assert!(recording.push(Some(Input::default()), 70_000));
        assert_eq!(recording.runs.len(), 2);
        assert_eq!(recording.frames(), 70_015);
    }

    #[test]
    fn bytes_give_the_same_recording_back() {
        let script = Recording::new()
            .wait(7)
            .state(
                Vec2::new(-1.0, 1.0),
                Vec2::new(0.25, -0.75),
                &[GamepadButton::Start, GamepadButton::RightTrigger2],
                300,
            )
            .unplugged(4)
            .hold(GamepadButton::West, 1);
        let bytes = script.to_bytes();
        assert_eq!(bytes.len(), 8 + 4 * 9);
        let back = Recording::from_bytes(&bytes).unwrap();
        assert_eq!(frames_of(&back), frames_of(&script));
        assert_eq!(back.frames(), script.frames());
    }

    #[test]
    fn bad_bytes_are_refused() {
        assert_eq!(
            Recording::from_bytes(b"nope"),
            Err(RecordingError::NotARecording)
        );
        assert_eq!(
            Recording::from_bytes(b"PS2I\x07\0\0\0"),
            Err(RecordingError::NotARecording)
        );
        let mut bytes = Recording::new().wait(1).to_bytes();
        bytes.pop();
        assert_eq!(
            Recording::from_bytes(&bytes),
            Err(RecordingError::Truncated)
        );
        assert!(Recording::from_bytes(b"PS2I\x01\0\0\0").unwrap().is_empty());
    }

    #[test]
    fn a_fixed_capacity_is_never_exceeded() {
        let mut recording = Recording::with_capacity(2);
        let pressed = Input {
            buttons: Buttons::CROSS,
            ..Input::default()
        };
        assert!(recording.push(None, 1));
        assert!(recording.push(Some(pressed), 1));
        assert!(recording.push(Some(pressed), 1)); // same state: no new entry
        assert!(!recording.push(None, 1));
        assert_eq!(recording.frames(), 3);
        assert_eq!(recording.runs.capacity(), 2);
    }
}
