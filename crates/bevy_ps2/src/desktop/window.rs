//! The window: the TV, and the keyboard that is the controller.
//!
//! Two threads take part. The game runs on its own thread (see `ps2_rt::platform::run`),
//! and some systems only let a program's first thread own a window, so the window and
//! its events live there, in [`run`]. At every vertical blank the game's thread copies
//! the picture into [`FRAME`] ([`show`]), waits as long as a TV would make it wait, and
//! then waits until the window has shown that picture ([`shown`]): every frame is shown
//! once, and a machine too slow to keep up slows the game down, as a console does,
//! instead of dropping pictures. The keys held go the other way, in [`BUTTONS`], and
//! become the state of the controller in port 1, as they do on the web page.
//!
//! For checking without eyes: `PS2_WINDOW_FRAMES=<n>` closes the window after n frames,
//! and whenever the window closes one line says how many frames it showed and how much
//! sound went out.
#![cfg_attr(test, allow(dead_code))]
use super::{keys, picture, sound};
use minifb::{Key, ScaleMode, Window, WindowOptions};
use ps2_pad::{Buttons, Input};
use std::sync::atomic::{AtomicU8, AtomicU16, Ordering::Relaxed};
use std::sync::{Condvar, Mutex};
use std::time::Duration;
use std::vec::Vec;

/// The largest picture a PS2 shows here: PAL.
const WIDTH: usize = 640;
const HEIGHT: usize = 512;
/// The window's size when it opens: one and a half times the picture's width, at 4:3;
/// as high and 16:9 for a game that draws for a wide TV.
const OPENS_AT: (usize, usize) = (960, 720);
const OPENS_WIDE_AT: (usize, usize) = (1280, 720);

/// The picture on its way from the game to the window.
struct Frame {
    /// As the window wants its pixels (see [`picture::for_window`]).
    pixels: [u32; WIDTH * HEIGHT],
    width: usize,
    height: usize,
    /// How many pictures the game has put here, and how many of them the window has shown.
    handed: u64,
    shown: u64,
}

static FRAME: Mutex<Frame> = Mutex::new(Frame {
    pixels: [0; WIDTH * HEIGHT],
    width: WIDTH,
    height: HEIGHT,
    handed: 0,
    shown: 0,
});
/// Signalled whenever [`FRAME`]'s counters or [`STATE`] change.
static CHANGED: Condvar = Condvar::new();

/// Where the window is in its life.
static STATE: AtomicU8 = AtomicU8::new(OPENING);
const OPENING: u8 = 0;
const OPEN: u8 = 1;
/// It could not be opened, or the game ended: the game runs on without it.
const GONE: u8 = 2;

/// The buttons whose keys are held down, as the window last saw them.
static BUTTONS: AtomicU16 = AtomicU16::new(0);

/// Asks the program's first thread to open the window, and sends the game's sound to
/// the sound device.
pub fn install() {
    ps2_audio::set_device(sound::DEVICE);
    ps2_rt::platform::on_main_thread(run);
}

fn set_state(state: u8) {
    // Under the lock, so that a thread about to wait for the change cannot miss it.
    let _frame = FRAME.lock().unwrap();
    STATE.store(state, Relaxed);
    CHANGED.notify_all();
}

/// The game's thread, at a vertical blank: hands the picture over.
pub fn show() {
    let mut frame = FRAME.lock().unwrap();
    while STATE.load(Relaxed) == OPENING {
        frame = CHANGED.wait(frame).unwrap();
    }
    if STATE.load(Relaxed) != OPEN {
        return;
    }
    let (pixels, width, height) = ps2_gs::host::frame();
    let count = (width * height).min(WIDTH * HEIGHT).min(pixels.len());
    for (to, from) in frame.pixels[..count].iter_mut().zip(pixels) {
        *to = picture::for_window(*from);
    }
    (frame.width, frame.height) = (width, height);
    frame.handed += 1;
    CHANGED.notify_all();
}

/// The game's thread, when the next frame is due: waits until the window has shown the
/// picture, then takes the keyboard's state as the controller's.
pub fn shown() {
    let mut frame = FRAME.lock().unwrap();
    while frame.shown < frame.handed && STATE.load(Relaxed) == OPEN {
        frame = CHANGED.wait(frame).unwrap();
    }
    drop(frame);
    if STATE.load(Relaxed) == OPEN {
        // A keyboard is always plugged in, and has no sticks.
        ps2_pad::host::set(Some(Input {
            buttons: Buttons(BUTTONS.load(Relaxed)),
            left: (0, 0),
            right: (0, 0),
        }));
    }
}

/// The key of this keyboard that a browser calls `name`.
fn key(name: &str) -> Option<Key> {
    Some(match name {
        "ArrowUp" => Key::Up,
        "ArrowDown" => Key::Down,
        "ArrowLeft" => Key::Left,
        "ArrowRight" => Key::Right,
        "KeyW" => Key::W,
        "KeyS" => Key::S,
        "KeyA" => Key::A,
        "KeyD" => Key::D,
        "KeyZ" => Key::Z,
        "KeyX" => Key::X,
        "KeyC" => Key::C,
        "KeyV" => Key::V,
        "KeyQ" => Key::Q,
        "KeyE" => Key::E,
        "Enter" => Key::Enter,
        "ShiftRight" => Key::RightShift,
        _ => return None,
    })
}

/// The program's first thread: the window, from opening it until it closes or the game
/// ends.
fn run() {
    // What a window and a sound device need is not the game's memory: a console has its
    // TV and its sound chip outside its 32 MB.
    ps2_rt::heap::uncounted_thread();
    let limit: Option<u64> = std::env::var("PS2_WINDOW_FRAMES")
        .ok()
        .and_then(|frames| frames.parse().ok());
    let name = std::env::current_exe()
        .ok()
        .and_then(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "bevy-ps2".into());
    let options = WindowOptions {
        resize: true,
        // The picture is scaled here (see `picture`), to the window's own size.
        scale_mode: ScaleMode::Stretch,
        ..WindowOptions::default()
    };
    // (A game that asks for a wide picture has done so by now: before its screen opened.)
    let mut wide = ps2_gs::host::wide();
    let opens_at = if wide { OPENS_WIDE_AT } else { OPENS_AT };
    let mut window = match Window::new(&name, opens_at.0, opens_at.1, options) {
        Ok(window) => window,
        Err(error) => {
            ps2_rt::println!("no window ({error}): the game runs without one");
            set_state(GONE);
            return;
        }
    };
    // The game sets the pace; the window only follows.
    window.set_target_fps(0);
    let _sound = sound::open();
    ps2_rt::println!("{name} — {} · Esc: quit", keys::HELP);
    set_state(OPEN);

    let mut last = std::vec![0u32; WIDTH * HEIGHT];
    let mut from = (WIDTH, HEIGHT);
    let mut scaled = Vec::new();
    let mut size = (0, 0);
    let mut shown = 0u64;
    ps2_rt::platform::at_exit(report);
    while ps2_rt::platform::game_running() {
        if !window.is_open() || window.is_key_down(Key::Escape) || limit == Some(shown) {
            ps2_rt::platform::exit(0);
        }
        // A new picture, if the game has one within a few milliseconds; the window's
        // events must be looked at that often anyway.
        let fresh = {
            let mut frame = FRAME.lock().unwrap();
            if frame.handed == frame.shown {
                frame = CHANGED
                    .wait_timeout(frame, Duration::from_millis(4))
                    .unwrap()
                    .0;
            }
            let fresh = frame.handed > frame.shown;
            if fresh {
                from = (frame.width, frame.height);
                let count = from.0 * from.1;
                last[..count].copy_from_slice(&frame.pixels[..count]);
            }
            fresh
        };
        let now = window.get_size();
        // The shape can change while the game runs, as a TV's setting can.
        let reshaped = wide != ps2_gs::host::wide();
        wide = ps2_gs::host::wide();
        if (fresh || reshaped || now != size) && now.0 > 0 && now.1 > 0 {
            size = now;
            picture::scale(&last, from, &mut scaled, size, picture::shape(wide));
            let _ = window.update_with_buffer(&scaled, size.0, size.1);
        } else {
            window.update();
        }
        let held = keys::buttons(|name| key(name).is_some_and(|key| window.is_key_down(key)));
        BUTTONS.store(held.0, Relaxed);
        if fresh {
            // One picture at a time: the game hands over the next only after this.
            shown += 1;
            FRAME.lock().unwrap().shown += 1;
            CHANGED.notify_all();
        }
    }
    // The game ended by itself: its own result is the program's.
    set_state(GONE);
}

/// One line for whoever cannot watch: what the window did.
fn report() {
    let (shown, run) = {
        let frame = FRAME.lock().unwrap();
        (frame.shown, frame.handed)
    };
    let (queued, played, underruns) = sound::counts();
    ps2_rt::println!(
        "window: {shown} frames presented of {run} run; sound: {played} samples to the device of {queued} mixed, {underruns} underruns"
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_key_in_the_map_is_on_this_keyboard() {
        for (name, _) in super::keys::KEYS {
            assert!(super::key(name).is_some(), "{name}");
        }
    }
}
