//! `PS2_PACE=<file>`: a line for every frame the window showed, for finding out why a game
//! does not run evenly here. Written when the program ends:
//!
//! ```text
//! frame at_ms period game show sleep over present scale
//! 731 14620.02 19998 5210 160 14630 85 1010 420
//! ```
//!
//! All but the first two in microseconds: `period` from the picture before to this one;
//! `game` the game's own work, drawing in software included; `show` copying the picture;
//! `sleep` the wait until the frame was due, and `over` how much longer than asked the
//! system slept; `present` the wait after that until the window had taken the picture, of
//! which `scale` was fitting it to the window.
use std::string::String;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use std::vec::Vec;

/// What one frame took, in microseconds.
#[derive(Clone, Copy, Default)]
pub struct Line {
    pub game: u32,
    pub show: u32,
    pub sleep: u32,
    pub over: u32,
    pub present: u32,
}

/// (the start, when the last frame ended, the lines so far.)
type Log = (Instant, Instant, Vec<[u32; 8]>);
static LOG: Mutex<Option<Log>> = Mutex::new(None);
/// What the window's thread last took to fit a picture to the window.
pub static SCALE: AtomicU32 = AtomicU32::new(0);

pub fn micros(time: Duration) -> u32 {
    time.as_micros() as u32
}

/// Starts the log, if the environment asks for one.
pub fn install() {
    if std::env::var_os("PS2_PACE").is_none() {
        return;
    }
    let now = Instant::now();
    *LOG.lock().unwrap() = Some((now, now, Vec::with_capacity(1 << 16)));
    ps2_rt::platform::at_exit(write);
}

/// When the frame before this one ended, if there is a log.
pub fn last() -> Option<Instant> {
    LOG.lock().unwrap().as_ref().map(|log| log.1)
}

pub fn note(line: Line) {
    let now = Instant::now();
    if let Some((start, last, lines)) = LOG.lock().unwrap().as_mut() {
        let at = micros(now - *start);
        let period = micros(now - *last);
        let Line {
            game,
            show,
            sleep,
            over,
            present,
        } = line;
        let scale = SCALE.load(Relaxed);
        lines.push([at, period, game, show, sleep, over, present, scale]);
        *last = now;
    }
}

/// Writes the log. The window's own last words call this too: a program has one such hook.
pub fn write() {
    let Some((_, _, lines)) = LOG.lock().unwrap().take() else {
        return;
    };
    let mut text = String::from("frame at_ms period game show sleep over present scale\n");
    for (number, [at, period, game, show, sleep, over, present, scale]) in lines.iter().enumerate()
    {
        text += &std::format!(
            "{number} {}.{:02} {period} {game} {show} {sleep} {over} {present} {scale}\n",
            at / 1000,
            at % 1000 / 10,
        );
    }
    if let Some(path) = std::env::var_os("PS2_PACE") {
        let _ = std::fs::write(path, text);
    }
}
