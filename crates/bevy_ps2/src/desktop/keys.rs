//! Which key of a PC's keyboard stands for which button of the controller.
//!
//! The same keys as in a browser: the table here and the one in `web/index.html` are kept
//! equal by a test below. Keys are named as browsers name them (`KeyboardEvent.code`:
//! where the key is on the keyboard, not what is printed on it).
use ps2_pad::Buttons;

/// Every key that does something, with its button. L2, R2, the sticks and pressing them
/// have no key, here as in a browser.
pub const KEYS: [(&str, Buttons); 16] = [
    ("ArrowUp", Buttons::UP),
    ("ArrowDown", Buttons::DOWN),
    ("ArrowLeft", Buttons::LEFT),
    ("ArrowRight", Buttons::RIGHT),
    ("KeyW", Buttons::UP),
    ("KeyS", Buttons::DOWN),
    ("KeyA", Buttons::LEFT),
    ("KeyD", Buttons::RIGHT),
    ("KeyZ", Buttons::CROSS),
    ("KeyX", Buttons::CIRCLE),
    ("KeyC", Buttons::SQUARE),
    ("KeyV", Buttons::TRIANGLE),
    ("Enter", Buttons::START),
    ("ShiftRight", Buttons::SELECT),
    ("KeyQ", Buttons::L1),
    ("KeyE", Buttons::R1),
];

/// The same in a line, as printed when the window opens and shown under the web page's
/// picture.
pub const HELP: &str =
    "arrows or WASD: d-pad · Z X C V: ✕ ○ □ △ · Enter: START · right Shift: SELECT · Q E: L1 R1";

/// The button a key stands for, if it stands for one.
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
            ("KeyW", 0x0010),
            ("KeyD", 0x0020),
            ("KeyS", 0x0040),
            ("KeyA", 0x0080),
            ("KeyZ", 0x4000),
            ("KeyX", 0x2000),
            ("KeyC", 0x8000),
            ("KeyV", 0x1000),
            ("Enter", 0x0008),
            ("ShiftRight", 0x0001),
            ("KeyQ", 0x0400),
            ("KeyE", 0x0800),
        ] {
            assert_eq!(button(key), Some(Buttons(bit)), "{key}");
        }
        assert_eq!(button("Escape"), None);
        assert_eq!(button("Space"), None);
    }

    #[test]
    fn held_keys_add_up() {
        let held = ["KeyW", "ArrowUp", "KeyZ", "Enter", "Tab"];
        let now = buttons(|key| held.contains(&key));
        assert_eq!(now, Buttons(0x0010 | 0x4000 | 0x0008));
        assert_eq!(buttons(|_| false), Buttons(0));
    }

    /// The page's tables, read out of its source: `NAME = { key: value, ... }`.
    fn page_table(name: &str) -> Vec<(String, String)> {
        let page = include_str!("../../../../web/index.html");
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
}
