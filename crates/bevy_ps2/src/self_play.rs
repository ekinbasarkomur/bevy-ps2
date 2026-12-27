//! Whether a game may play by itself.
//!
//! Many examples drive themselves for their first frames (a [`Recording`](crate::Recording)
//! played in place of the controller, or a script that steers), so that their checks see
//! the same game on every machine. That is right for a test and wrong for a person who
//! has just opened the game to play it. One switch, read by every such game, says which
//! it is:
//!
//! | Where the game runs | [`self_play`] | [`self_play_asked`] |
//! |---|---|---|
//! | The console (a disc, `./x ps2 <game> --run`), a PC test (`./x pc <game> --test`), the web test runner, the gallery's pictures | true | false |
//! | A test on the console (`./x ps2 <game> --test`), which often has a controller plugged in | true | true |
//! | The PC's window (`./x pc <game> --run`), the web page, the gallery's player | false | false |
//! | The same, after the player pressed F1 or "Play by itself" | true | true |
//!
//! So tests and the console behave as they always have, and a person gets the controller
//! from the first frame. F1 (or the button) starts the game again from the beginning,
//! playing by itself exactly as its test does; F1 once more starts it again for the
//! player. The switch does not change while a game runs: a game reads it whenever it
//! likes, at start-up or every frame.
//!
//! [`self_play_asked`] is for a game that, like `examples/gleamway`, hands the
//! controller to a player it sees plugged in: in the window and on the page the
//! keyboard is always plugged in, and a player who asked to watch should still get the
//! show.
//!
//! How the window and the page set it: the PC's window reads `PS2_SELF_PLAY=1` from the
//! environment (the window starts the game again with it for F1); the page calls the
//! program's `ps2_set_self_play` before starting it (`web/player.js`); a test on the
//! console passes the program the word `self-play`.
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// Nobody is known to be playing: a test, the console. The games' scripts run.
const ALLOWED: u8 = 0;
/// A person plays: no script starts.
const OFF: u8 = 1;
/// A person asked the game to play by itself.
const ASKED: u8 = 2;
/// Not decided yet: see [`decide`].
const UNSET: u8 = 3;

static STATE: AtomicU8 = AtomicU8::new(UNSET);

/// True if the game may play by itself: start its script, its attract mode, its checks.
/// See the [module](self) text.
pub fn self_play() -> bool {
    state() != OFF
}

/// True if a person asked the game to play by itself (F1, or "Play by itself" on the
/// web page): then it should, even with a controller plugged in.
pub fn self_play_asked() -> bool {
    state() == ASKED
}

fn state() -> u8 {
    let state = STATE.load(Relaxed);
    if state != UNSET {
        return state;
    }
    let decided = decide();
    STATE.store(decided, Relaxed);
    decided
}

/// What the switch is before anybody sets it: off in the PC's window (unless the
/// environment asks for self-play), allowed everywhere else.
fn decide() -> u8 {
    #[cfg(all(
        feature = "window",
        not(test),
        not(any(target_arch = "mips64", target_arch = "wasm32"))
    ))]
    return from_environment(std::env::var("PS2_SELF_PLAY").ok().as_deref());
    #[cfg(target_arch = "mips64")]
    if ps2_rt::platform::self_play() {
        return ASKED;
    }
    #[allow(unreachable_code)]
    ALLOWED
}

/// The window's switch, from `PS2_SELF_PLAY`: "1" asks for self-play.
#[cfg(any(test, feature = "window"))]
#[cfg_attr(not(feature = "window"), allow(dead_code))]
pub(crate) fn from_environment(value: Option<&str>) -> u8 {
    if value == Some("1") { ASKED } else { OFF }
}

/// The web page: a person plays (`on` = 0) or asked the game to play by itself (1).
/// Called before the game starts; a page that never calls it (the test runner) leaves
/// the game as on a console.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn ps2_set_self_play(on: u32) {
    STATE.store(if on != 0 { ASKED } else { OFF }, Relaxed);
}

#[cfg(test)]
pub(crate) fn set_for_test(asked: Option<bool>) {
    STATE.store(
        match asked {
            None => ALLOWED,
            Some(false) => OFF,
            Some(true) => ASKED,
        },
        Relaxed,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_under_test_off_when_played_on_when_asked() {
        // A test, the console: as before, the scripts run.
        STATE.store(UNSET, Relaxed);
        assert!(self_play());
        assert!(!self_play_asked());
        // The window, as `./x pc <game> --run` opens it, and after F1.
        assert_eq!(from_environment(None), OFF);
        assert_eq!(from_environment(Some("0")), OFF);
        assert_eq!(from_environment(Some("1")), ASKED);
        set_for_test(Some(false));
        assert!(!self_play() && !self_play_asked());
        set_for_test(Some(true));
        assert!(self_play() && self_play_asked());
        set_for_test(None);
        assert!(self_play() && !self_play_asked());
    }
}
