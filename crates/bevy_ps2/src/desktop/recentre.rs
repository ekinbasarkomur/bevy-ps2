//! Keeping the mouse turning: while the game has the mouse, the cursor is put back at the
//! window's centre whenever it wanders far from it, so it never reaches the screen's edge
//! and the right stick never stops turning (the web page gets the same from the browser's
//! pointer lock).
//!
//! The window library (minifb) cannot move the pointer, so this asks the operating system
//! itself: CoreGraphics on macOS, `user32` on Windows. Neither call takes a position in the
//! window: both want the screen's. The window library only tells where the mouse is in the
//! window, so the window's place on the screen is worked out from the two: where the
//! pointer is on the screen now, less where it is in the window, is where the window's
//! inside starts. On other systems (Linux) the pointer is not moved and the mouse stops
//! turning at the screen's edge, as before.
//!
//! The arithmetic ([`Track`]) is apart from the calls so that it can be tested without a
//! window or a mouse. The calls need a person to check: `./x pc cameras --run`, click the
//! picture, then move the mouse a long way to one side, several times over without
//! lifting it: the camera keeps turning at the same rate, never stops, and never jumps
//! back when the hidden cursor is put back. Escape: the cursor shows where it was put.
#![cfg_attr(test, allow(dead_code))]

/// Where the mouse was when last looked at, in the window's own units (points on macOS,
/// pixels on Windows: the same as the window's size).
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Track {
    at: Option<(f32, f32)>,
    /// After the cursor was put back: where it was before, for as long as the system may
    /// still answer from before the move (see [`Track::look`]).
    before: Option<(f32, f32)>,
    /// How many more looks may be such a late answer.
    unsure: u8,
}

/// What one look at the mouse gives: how far it moved, and where to put the cursor back
/// (in the window's units), if it should be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub moved: (f32, f32),
    pub warp_to: Option<(f32, f32)>,
}

impl Track {
    /// Forgets where the mouse was: the next look counts no movement.
    pub fn forget(&mut self) {
        *self = Track::default();
    }

    /// One look at the mouse: `now` is where it is in the window (`None`: unknown), `size`
    /// the window's size, and `recentre` whether the cursor may be put back now (the game
    /// has the mouse, the window is in front, and this system can move the pointer).
    ///
    /// The cursor is sent back once it is more than an eighth of the window's smaller side
    /// from the centre. The caller then moves it and calls [`Track::warped`]; the next
    /// look counts the movement from the centre, so the jump itself is never a turn.
    ///
    /// A system may answer a look or two late, from before the cursor was moved. So after
    /// a move, each look is counted from whichever is nearer: the centre, or where the
    /// cursor was seen before (the jump is far longer than any movement in one look).
    /// Nothing the player does is lost either way.
    pub fn look(&mut self, now: Option<(f32, f32)>, size: (f32, f32), recentre: bool) -> Step {
        let Some(now) = now else {
            self.forget();
            return Step {
                moved: (0.0, 0.0),
                warp_to: None,
            };
        };
        let mut moved = (0.0, 0.0);
        if let Some(was) = self.at {
            moved = minus(now, was);
            if let Some(before) = self.before {
                let late = minus(now, before);
                if length(late) < length(moved) {
                    // Not yet seen at the centre: an answer from before the move.
                    self.before = Some(now);
                    self.unsure -= 1;
                    if self.unsure == 0 {
                        // It never got there (or not for us to see): count from here on.
                        self.forget();
                        self.at = Some(now);
                    }
                    return Step {
                        moved: late,
                        warp_to: None,
                    };
                }
            }
        }
        self.before = None;
        self.unsure = 0;
        self.at = Some(now);
        let reach = size.0.min(size.1) / 8.0;
        let centre = (size.0 / 2.0, size.1 / 2.0);
        let off = minus(now, centre);
        let far = off.0.abs() > reach || off.1.abs() > reach;
        let warp_to = (recentre && reach > 0.0 && far).then_some(centre);
        Step { moved, warp_to }
    }

    /// The cursor was put at `to` (in the window's units): the next look counts from there.
    pub fn warped(&mut self, to: (f32, f32)) {
        self.before = self.at;
        self.at = Some(to);
        self.unsure = 3;
    }
}

fn minus(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0 - b.0, a.1 - b.1)
}

fn length(v: (f32, f32)) -> f32 {
    v.0 * v.0 + v.1 * v.1
}

/// Puts the cursor at `to` in the window, given that it is at `now` in the window at this
/// moment. False if this system cannot (then nothing moved).
#[cfg(feature = "window")]
pub fn warp(now: (f32, f32), to: (f32, f32)) -> bool {
    os::warp(now, to)
}

#[cfg(all(feature = "window", target_os = "macos"))]
mod os {
    use core::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventCreate(source: *const c_void) -> *const c_void;
        fn CGEventGetLocation(event: *const c_void) -> CGPoint;
        fn CGWarpMouseCursorPosition(to: CGPoint) -> i32;
        fn CGAssociateMouseAndMouseCursorPosition(connected: u32) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(object: *const c_void);
    }

    pub fn warp(now: (f32, f32), to: (f32, f32)) -> bool {
        // SAFETY: plain CoreGraphics calls; the event made here is released here.
        unsafe {
            // An empty event carries where the pointer is on the screen now (top left is
            // 0, 0, in points: the same units as the window's).
            let event = CGEventCreate(core::ptr::null());
            if event.is_null() {
                return false;
            }
            let screen = CGEventGetLocation(event);
            CFRelease(event);
            let target = CGPoint {
                x: screen.x - now.0 as f64 + to.0 as f64,
                y: screen.y - now.1 as f64 + to.1 as f64,
            };
            if CGWarpMouseCursorPosition(target) != 0 {
                return false;
            }
            // Without this the system ignores the mouse for a quarter of a second after
            // the cursor is moved: the turn would stutter.
            CGAssociateMouseAndMouseCursorPosition(1);
        }
        true
    }
}

#[cfg(all(feature = "window", target_os = "windows"))]
mod os {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
        fn SetCursorPos(x: i32, y: i32) -> i32;
    }

    pub fn warp(now: (f32, f32), to: (f32, f32)) -> bool {
        let mut screen = Point { x: 0, y: 0 };
        // SAFETY: `screen` is a valid place for the answer.
        unsafe {
            if GetCursorPos(&mut screen) == 0 {
                return false;
            }
            let x = screen.x - now.0.round() as i32 + to.0.round() as i32;
            let y = screen.y - now.1.round() as i32 + to.1.round() as i32;
            SetCursorPos(x, y) != 0
        }
    }
}

#[cfg(all(
    feature = "window",
    not(any(target_os = "macos", target_os = "windows"))
))]
mod os {
    /// Not on this system: the mouse stops turning at the screen's edge.
    pub fn warp(_now: (f32, f32), _to: (f32, f32)) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{Step, Track};

    const SIZE: (f32, f32) = (960.0, 720.0);
    const CENTRE: (f32, f32) = (480.0, 360.0);

    #[test]
    fn small_movements_are_counted_and_leave_the_cursor_alone() {
        let mut track = Track::default();
        let first = track.look(Some(CENTRE), SIZE, true);
        assert_eq!(
            first,
            Step {
                moved: (0.0, 0.0),
                warp_to: None
            }
        );
        let step = track.look(Some((490.0, 355.0)), SIZE, true);
        assert_eq!(
            step,
            Step {
                moved: (10.0, -5.0),
                warp_to: None
            }
        );
    }

    #[test]
    fn far_from_the_centre_the_cursor_goes_back_and_the_jump_is_not_a_turn() {
        let mut track = Track::default();
        track.look(Some((560.0, 360.0)), SIZE, true);
        // 30 more to the right: 110 from the centre, past an eighth of 720 (90).
        let step = track.look(Some((590.0, 360.0)), SIZE, true);
        assert_eq!(
            step,
            Step {
                moved: (30.0, 0.0),
                warp_to: Some(CENTRE)
            }
        );
        track.warped(CENTRE);
        // The cursor is now at the centre and the player moved 12 more to the right.
        let step = track.look(Some((492.0, 360.0)), SIZE, true);
        assert_eq!(
            step,
            Step {
                moved: (12.0, 0.0),
                warp_to: None
            }
        );
    }

    #[test]
    fn turning_never_stops_however_far_the_mouse_goes() {
        // A steady 40 to the right each look, for far longer than any screen is wide.
        let mut track = Track::default();
        let mut cursor = CENTRE;
        let mut total = 0.0;
        track.look(Some(cursor), SIZE, true);
        for _ in 0..500 {
            cursor.0 += 40.0;
            let step = track.look(Some(cursor), SIZE, true);
            total += step.moved.0;
            assert_eq!(step.moved, (40.0, 0.0));
            if let Some(to) = step.warp_to {
                cursor = to;
                track.warped(to);
            }
        }
        assert_eq!(total, 20_000.0);
    }

    #[test]
    fn a_late_answer_from_before_the_warp_is_not_a_turn() {
        let mut track = Track::default();
        track.look(Some((560.0, 360.0)), SIZE, true);
        let step = track.look(Some((600.0, 360.0)), SIZE, true);
        assert_eq!(step.warp_to, Some(CENTRE));
        track.warped(CENTRE);
        // The system still answers from before the move, 4 further on: that is the
        // movement, not a turn of -116.
        let step = track.look(Some((604.0, 360.0)), SIZE, true);
        assert_eq!(
            step,
            Step {
                moved: (4.0, 0.0),
                warp_to: None
            }
        );
        // Then the cursor is seen at the centre, 5 further on.
        let step = track.look(Some((485.0, 360.0)), SIZE, true);
        assert_eq!(
            step,
            Step {
                moved: (5.0, 0.0),
                warp_to: None
            }
        );
    }

    #[test]
    fn a_warp_that_did_not_happen_loses_nothing() {
        let mut track = Track::default();
        track.look(Some((560.0, 360.0)), SIZE, true);
        track.look(Some((600.0, 360.0)), SIZE, true);
        track.warped(CENTRE);
        // It never moved: every look still counts from where the cursor really is.
        let mut cursor = 600.0;
        for _ in 0..6 {
            cursor += 10.0;
            let step = track.look(Some((cursor, 360.0)), SIZE, false);
            assert_eq!(
                step,
                Step {
                    moved: (10.0, 0.0),
                    warp_to: None
                }
            );
        }
    }

    #[test]
    fn without_recentring_it_counts_as_before() {
        let mut track = Track::default();
        track.look(Some((100.0, 100.0)), SIZE, false);
        let step = track.look(Some((900.0, 700.0)), SIZE, false);
        assert_eq!(
            step,
            Step {
                moved: (800.0, 600.0),
                warp_to: None
            }
        );
        // An unknown position forgets: the next one counts nothing.
        track.look(None, SIZE, false);
        let step = track.look(Some((10.0, 10.0)), SIZE, false);
        assert_eq!(step.moved, (0.0, 0.0));
    }
}
