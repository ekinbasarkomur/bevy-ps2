//! Which key of a PC's keyboard, and which button of its mouse, stands for what on the
//! controller. One layout for every game: the game only ever reads the controller, and
//! pressing Space is exactly pressing ✕.
//!
//! The same in a browser: the tables here and those in `web/player.js` are kept equal by
//! a test below. Keys are named as browsers name them (`KeyboardEvent.code`: where the key
//! is on the keyboard, not what is printed on it); the mouse's buttons are `MouseLeft`,
//! `MouseMiddle` and `MouseRight`.
//!
//! | Controller | Keyboard and mouse |
//! |---|---|
//! | Left stick | W A S D, all the way; two keys together are the stick's corner |
//! | Right stick | the mouse's movement (see [`aim`]) |
//! | ✕ □ ○ △ | Space, C, V, F (F C V and Space sit as the controller's diamond does) |
//! | R2, L2 | left and right mouse button |
//! | L1, R1 | Q, E |
//! | L3, R3 | left Shift, middle mouse button |
//! | START, SELECT | Enter, Tab |
//! | d-pad | arrow keys |
use ps2_pad::Buttons;

/// Every key and mouse button that presses a button of the controller.
pub const KEYS: [(&str, Buttons); 16] = [
    ("ArrowUp", Buttons::UP),
    ("ArrowDown", Buttons::DOWN),
    ("ArrowLeft", Buttons::LEFT),
    ("ArrowRight", Buttons::RIGHT),
    ("Space", Buttons::CROSS),
    ("KeyC", Buttons::SQUARE),
    ("KeyV", Buttons::CIRCLE),
    ("KeyF", Buttons::TRIANGLE),
    ("MouseLeft", Buttons::R2),
    ("MouseRight", Buttons::L2),
    ("KeyQ", Buttons::L1),
    ("KeyE", Buttons::R1),
    ("ShiftLeft", Buttons::L3),
    ("MouseMiddle", Buttons::R3),
    ("Enter", Buttons::START),
    ("Tab", Buttons::SELECT),
];

/// The keys that push the left stick, and which way: (x, y), with right and down
/// positive as the console counts them.
pub const STICK_KEYS: [(&str, (i8, i8)); 4] = [
    ("KeyW", (0, -1)),
    ("KeyA", (-1, 0)),
    ("KeyS", (0, 1)),
    ("KeyD", (1, 0)),
];

/// The key that starts the game again playing by itself, or again for the player (see
/// [`crate::self_play`]).
pub const SELF_PLAY_KEY: &str = "F1";

/// How the mouse moves the right stick: what is left of the stick's deflection after a
/// frame (it springs back to the centre when the mouse stops), and how far a pixel of
/// movement in a frame pushes it. Steady movement of `1 / (sensitivity / (1 - spring))`
/// = 16 pixels a frame is all the way.
pub const MOUSE_SPRING: f32 = 0.5;
/// How far one pixel of mouse movement in a frame pushes the right stick, where 1 is
/// all the way. See [`MOUSE_SPRING`].
pub const MOUSE_SENSITIVITY: f32 = 1.0 / 32.0;

/// The same in a line, as printed when the window opens and shown beside the web page's
/// picture.
pub const HELP: &str = "W A S D: left stick · mouse: right stick · Space C V F: ✕ □ ○ △ · \
    mouse buttons: R2 (left) L2 (right) R3 (middle) · Q E: L1 R1 · left Shift: L3 · \
    arrows: d-pad · Enter: START · Tab: SELECT · F1: play by itself";

/// The button a key or mouse button stands for, if it stands for one.
pub fn button(key: &str) -> Option<Buttons> {
    KEYS.iter()
        .find(|(name, _)| *name == key)
        .map(|&(_, button)| button)
}

/// The buttons held down, given which keys are.
pub fn buttons(mut down: impl FnMut(&str) -> bool) -> Buttons {
    let mut held = 0;
    for (key, button) in KEYS {
        if down(key) {
            held |= button.0;
        }
    }
    Buttons(held)
}

/// The left stick, given which keys are down: each axis all the way, or at rest when
/// neither or both of its keys are held. As the console counts it: −127 to 127, right
/// and down positive.
pub fn left_stick(mut down: impl FnMut(&str) -> bool) -> (i8, i8) {
    let (mut x, mut y) = (0i32, 0i32);
    for (key, (dx, dy)) in STICK_KEYS {
        if down(key) {
            x += dx as i32;
            y += dy as i32;
        }
    }
    ((x * 127) as i8, (y * 127) as i8)
}

/// The right stick after one frame in which the mouse moved by `moved` pixels (right
/// and down positive), given where it was: `stick × spring + moved × sensitivity`, each
/// axis kept within −1 to 1.
pub fn aim(stick: (f32, f32), moved: (f32, f32)) -> (f32, f32) {
    let axis = |at: f32, by: f32| (at * MOUSE_SPRING + by * MOUSE_SENSITIVITY).clamp(-1.0, 1.0);
    (axis(stick.0, moved.0), axis(stick.1, moved.1))
}

/// A stick's axis, −1 to 1, as the controller reports it: −127 to 127.
pub fn raw(axis: f32) -> i8 {
    (axis.clamp(-1.0, 1.0) * 127.0).round() as i8
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::String;
    use std::vec::Vec;

    #[test]
    fn each_key_is_its_button() {
        for (key, bit) in [
            ("ArrowUp", 0x0010),
            ("ArrowRight", 0x0020),
            ("ArrowDown", 0x0040),
            ("ArrowLeft", 0x0080),
            ("Space", 0x4000),
            ("KeyV", 0x2000),
            ("KeyC", 0x8000),
            ("KeyF", 0x1000),
            ("Enter", 0x0008),
            ("Tab", 0x0001),
            ("KeyQ", 0x0400),
            ("KeyE", 0x0800),
            ("ShiftLeft", 0x0002),
            ("MouseLeft", 0x0200),
            ("MouseRight", 0x0100),
            ("MouseMiddle", 0x0004),
        ] {
            assert_eq!(button(key), Some(Buttons(bit)), "{key}");
        }
        // W A S D are the left stick now, not the d-pad.
        for key in [
            "Escape", "KeyW", "KeyA", "KeyS", "KeyD", "KeyZ", "KeyX", "F1",
        ] {
            assert_eq!(button(key), None, "{key}");
        }
    }

    #[test]
    fn held_keys_add_up() {
        let held = ["KeyW", "ArrowUp", "Space", "Enter", "MouseLeft", "Escape"];
        let now = buttons(|key| held.contains(&key));
        assert_eq!(now, Buttons(0x0010 | 0x4000 | 0x0008 | 0x0200));
        assert_eq!(buttons(|_| false), Buttons(0));
    }

    #[test]
    fn w_a_s_d_are_the_left_stick() {
        let stick = |held: &[&str]| left_stick(|key| held.contains(&key));
        assert_eq!(stick(&[]), (0, 0));
        assert_eq!(stick(&["KeyW"]), (0, -127));
        assert_eq!(stick(&["KeyS"]), (0, 127));
        assert_eq!(stick(&["KeyA"]), (-127, 0));
        assert_eq!(stick(&["KeyD"]), (127, 0));
        // A corner: both axes all the way, as a pad's stick pushed into its corner.
        assert_eq!(stick(&["KeyW", "KeyD"]), (127, -127));
        assert_eq!(stick(&["KeyA", "KeyS"]), (-127, 127));
        // Both keys of an axis: at rest.
        assert_eq!(stick(&["KeyA", "KeyD", "KeyW"]), (0, -127));
    }

    #[test]
    fn the_mouse_is_the_right_stick() {
        // Still: the stick stays at rest.
        assert_eq!(aim((0.0, 0.0), (0.0, 0.0)), (0.0, 0.0));
        // Steady movement of 16 pixels a frame ends all the way over; faster is clamped.
        let mut stick = (0.0, 0.0);
        for _ in 0..30 {
            stick = aim(stick, (16.0, -16.0));
        }
        assert_eq!((raw(stick.0), raw(stick.1)), (127, -127));
        assert_eq!(aim((0.0, 0.0), (1000.0, -1000.0)), (1.0, -1.0));
        // Slower, less: 4 pixels a frame settles at a quarter.
        let mut slow = (0.0, 0.0);
        for _ in 0..30 {
            slow = aim(slow, (4.0, 0.0));
        }
        assert_eq!(raw(slow.0), 32);
        // The mouse stops: the stick springs back to the centre within a few frames.
        for _ in 0..8 {
            stick = aim(stick, (0.0, 0.0));
        }
        assert_eq!((raw(stick.0), raw(stick.1)), (0, 0));
    }

    /// The page's tables, read out of its source: `NAME = { key: value, ... }`.
    fn page_table(name: &str) -> Vec<(String, String)> {
        let page = include_str!("../../../../web/player.js");
        let start = page.find(&std::format!("const {name} = {{")).expect(name);
        let body = &page[start..];
        let body = &body[body.find('{').unwrap() + 1..body.find('}').unwrap()];
        body.split(',')
            .map(|entry| {
                let (key, value) = entry.split_once(':').expect(entry);
                let clean = |text: &str| String::from(text.trim().trim_matches('"'));
                (clean(key), clean(value))
            })
            .collect()
    }

    #[test]
    fn the_web_page_has_the_same_keys() {
        let bits = page_table("BIT");
        let page: Vec<(String, u16)> = page_table("KEYS")
            .into_iter()
            .map(|(key, name)| {
                let bit = &bits.iter().find(|(n, _)| *n == name).expect(&name).1;
                let bit = u16::from_str_radix(bit.trim_start_matches("0x"), 16).unwrap();
                (key, bit)
            })
            .collect();
        assert_eq!(page.len(), KEYS.len());
        for (key, bit) in page {
            assert_eq!(button(&key), Some(Buttons(bit)), "{key}");
        }
    }

    #[test]
    fn the_web_page_has_the_same_stick_and_mouse() {
        let directions = [
            ("up", (0, -1)),
            ("left", (-1, 0)),
            ("down", (0, 1)),
            ("right", (1, 0)),
        ];
        let page = page_table("STICK");
        assert_eq!(page.len(), STICK_KEYS.len());
        for (key, way) in page {
            let way = directions
                .iter()
                .find(|(name, _)| *name == way)
                .expect(&way)
                .1;
            let ours = STICK_KEYS
                .iter()
                .find(|(name, _)| *name == key)
                .expect(&key)
                .1;
            assert_eq!(ours, way, "{key}");
        }
        let mouse = page_table("MOUSE");
        let number = |name: &str| -> f32 {
            let text = &mouse.iter().find(|(n, _)| n == name).expect(name).1;
            match text.split_once('/') {
                Some((a, b)) => a.trim().parse::<f32>().unwrap() / b.trim().parse::<f32>().unwrap(),
                None => text.parse().unwrap(),
            }
        };
        assert_eq!(number("spring"), MOUSE_SPRING);
        assert_eq!(number("sensitivity"), MOUSE_SENSITIVITY);
        let other = page_table("OTHER");
        assert_eq!(
            other,
            [(String::from("selfPlay"), String::from(SELF_PLAY_KEY))]
        );
    }
}
