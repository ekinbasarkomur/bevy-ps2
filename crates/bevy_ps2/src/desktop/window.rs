//! The window: the TV, and the keyboard and mouse that are the controller.
//!
//! Two threads take part. The game runs on its own thread (see `ps2_rt::platform::run`),
//! and some systems only let a program's first thread own a window, so the window and
//! its events live there, in [`run`]. At every vertical blank the game's thread copies
//! the picture into [`FRAME`] ([`show`]), waits as long as a TV would make it wait, and
//! then waits until the window has shown that picture ([`shown`]): every frame is shown
//! once, and a machine too slow to keep up slows the game down, as a console does,
//! instead of dropping pictures. The keys held go the other way, in [`BUTTONS`] and
//! [`LEFT`], with the mouse's movement in [`MOVED`], and become the state of the
//! controller in port 1, as they do on the web page (the layout: [`keys`]).
//!
//! The mouse: a click in the window takes it (the cursor hides over the window), and Esc
//! gives it back; Esc with the mouse free closes the window. The window library cannot
//! keep the pointer inside the window, so while the game has the mouse the cursor is put
//! back at the window's centre whenever it wanders far from it, with the operating
//! system's own call (macOS and Windows; see [`recentre`]), and only the movement counts:
//! turning never stops at the screen's edge. On Linux the cursor is not moved, and at the
//! screen's edge the mouse stops turning the stick. F1 starts the game again playing by itself, or again for the player (see
//! [`crate::self_play`]): the program runs itself anew with `PS2_SELF_PLAY` set or not.
//!
//! For checking without eyes: `PS2_WINDOW_FRAMES=<n>` closes the window after n frames,
//! and whenever the window closes one line says how many frames it showed and how much
//! sound went out.
#![cfg_attr(test, allow(dead_code))]
use super::{keys, pace, picture, recentre, sound};
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, ScaleMode, Window, WindowOptions};
use ps2_pad::{Buttons, Input};
use std::sync::atomic::{AtomicU8, AtomicU16, Ordering::Relaxed};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};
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
/// The left stick as W A S D hold it: x in the low byte, y in the high one.
static LEFT: AtomicU16 = AtomicU16::new(0);
/// Pixels the mouse has moved (while the game has it) since the game last looked, and
/// the right stick that movement makes (see [`keys::aim`]).
static MOVED: Mutex<(f32, f32)> = Mutex::new((0.0, 0.0));
static AIM: Mutex<(f32, f32)> = Mutex::new((0.0, 0.0));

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
        // A keyboard is always plugged in. The mouse turns the right stick: what it moved
        // since the last frame.
        let moved = core::mem::take(&mut *MOVED.lock().unwrap());
        let aim = {
            let mut aim = AIM.lock().unwrap();
            *aim = keys::aim(*aim, moved);
            *aim
        };
        let [x, y] = LEFT.load(Relaxed).to_le_bytes();
        ps2_pad::host::set(Some(Input {
            buttons: Buttons(BUTTONS.load(Relaxed)),
            left: (x as i8, y as i8),
            right: (keys::raw(aim.0), keys::raw(aim.1)),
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
        "Space" => Key::Space,
        "KeyC" => Key::C,
        "KeyV" => Key::V,
        "KeyF" => Key::F,
        "KeyQ" => Key::Q,
        "KeyE" => Key::E,
        "ShiftLeft" => Key::LeftShift,
        "Enter" => Key::Enter,
        "Tab" => Key::Tab,
        "F1" => Key::F1,
        _ => return None,
    })
}

/// The mouse button the tables call `name`.
fn mouse(name: &str) -> Option<MouseButton> {
    Some(match name {
        "MouseLeft" => MouseButton::Left,
        "MouseMiddle" => MouseButton::Middle,
        "MouseRight" => MouseButton::Right,
        _ => return None,
    })
}

/// Whether the window is the one in front, taking the keyboard and the mouse.
///
/// minifb 0.29 answers the other way round on macOS (`is_active` there is
/// `mfb_is_active(..) == 0`, while the window's flag is true when it is in front), so a
/// click never gave the game the mouse on a Mac. Remove the turn when minifb fixes it.
fn in_front(window: &Window) -> bool {
    if cfg!(target_os = "macos") {
        !window.is_active()
    } else {
        window.is_active()
    }
}

/// Who has the mouse: the game (the cursor hidden over the window) or the rest of the
/// screen.
#[derive(Default)]
struct Mouse {
    taken: bool,
    /// The click that took it is still held: it presses nothing.
    taking: bool,
    /// Where it was, and putting the cursor back at the centre (see [`recentre`]).
    track: recentre::Track,
}

const MOUSE_BUTTONS: [MouseButton; 3] =
    [MouseButton::Left, MouseButton::Middle, MouseButton::Right];

impl Mouse {
    /// Looks at the mouse once: takes it on a click, notes its movement. False if Esc
    /// should close the window (the mouse was free).
    fn look(&mut self, window: &mut Window) -> bool {
        let any_down = MOUSE_BUTTONS
            .iter()
            .any(|&button| window.get_mouse_down(button));
        let over = window.get_unscaled_mouse_pos(MouseMode::Discard).is_some();
        if window.is_key_pressed(Key::Escape, KeyRepeat::No) {
            if !self.taken {
                return false;
            }
            self.taken = false;
            window.set_cursor_visibility(true);
        } else if !self.taken && any_down && over && in_front(window) {
            self.taken = true;
            self.taking = true;
            self.track.forget();
            window.set_cursor_visibility(false);
        }
        if !any_down {
            self.taking = false;
        }
        let at = window.get_unscaled_mouse_pos(MouseMode::Pass);
        let (width, height) = window.get_size();
        // Only while the game has the mouse and its window is in front: never pull the
        // pointer away from another program.
        let recentre = self.taken && in_front(window);
        let step = self.track.look(at, (width as f32, height as f32), recentre);
        if self.taken {
            let mut moved = MOVED.lock().unwrap();
            moved.0 += step.moved.0;
            moved.1 += step.moved.1;
        }
        if let (Some(to), Some(now)) = (step.warp_to, at)
            && recentre::warp(now, to)
        {
            self.track.warped(to);
        }
        true
    }

    /// Whether the mouse button the tables call `name` presses its button now.
    fn down(&self, window: &Window, name: &str) -> bool {
        self.taken
            && !self.taking
            && mouse(name).is_some_and(|button| window.get_mouse_down(button))
    }
}

/// F1: the program again, from its start, playing by itself if it did not, and for the
/// player if it did.
fn start_again() -> ! {
    let asked = crate::self_play_asked();
    ps2_rt::println!(
        "F1: starting again {}",
        if asked {
            "for the player"
        } else {
            "playing by itself"
        }
    );
    let exe = std::env::current_exe().expect("this program's file");
    let mut command = std::process::Command::new(exe);
    command.args(std::env::args_os().skip(1));
    if asked {
        command.env_remove("PS2_SELF_PLAY");
    } else {
        command.env("PS2_SELF_PLAY", "1");
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = command.exec();
        ps2_rt::println!("could not start again: {error}");
        ps2_rt::platform::exit(1)
    }
    #[cfg(not(unix))]
    {
        let status = command.status().map(|s| s.code().unwrap_or(1)).unwrap_or(1);
        std::process::exit(status)
    }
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
    ps2_rt::println!(
        "{name} — {} · click: the mouse is the game's, Esc: let it go · Esc again: quit",
        keys::HELP
    );
    if crate::self_play_asked() {
        ps2_rt::println!("{name} plays by itself (F1: start again for the player)");
    }
    set_state(OPEN);

    let mut last = std::vec![0u32; WIDTH * HEIGHT];
    let mut from = (WIDTH, HEIGHT);
    let mut scaled = Vec::new();
    let mut size = (0, 0);
    let mut shown = 0u64;
    let mut mouse = Mouse::default();
    ps2_rt::platform::at_exit(report);
    while ps2_rt::platform::game_running() {
        if !window.is_open() || !mouse.look(&mut window) || limit == Some(shown) {
            ps2_rt::platform::exit(0);
        }
        if window.is_key_pressed(Key::F1, KeyRepeat::No) {
            start_again();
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
            let started = Instant::now();
            picture::scale(&last, from, &mut scaled, size, picture::shape(wide));
            pace::SCALE.store(pace::micros(started.elapsed()), Relaxed);
            let _ = window.update_with_buffer(&scaled, size.0, size.1);
        } else {
            window.update();
        }
        let down = |name: &str| {
            key(name).is_some_and(|key| window.is_key_down(key)) || mouse.down(&window, name)
        };
        BUTTONS.store(keys::buttons(down).0, Relaxed);
        let (x, y) = keys::left_stick(down);
        LEFT.store(u16::from_le_bytes([x as u8, y as u8]), Relaxed);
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
    pace::write();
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
    use super::keys::{KEYS, SELF_PLAY_KEY, STICK_KEYS};

    #[test]
    fn every_key_in_the_map_is_on_this_keyboard_or_mouse() {
        let names = KEYS.iter().map(|(name, _)| *name);
        for name in names.chain(STICK_KEYS.iter().map(|(name, _)| *name)) {
            assert!(
                super::key(name).is_some() || super::mouse(name).is_some(),
                "{name}"
            );
        }
        assert!(super::key(SELF_PLAY_KEY).is_some());
    }
}
