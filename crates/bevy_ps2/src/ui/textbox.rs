//! A box that types text out letter by letter, a page at a time.
//!
//! A [`TextBox`] sits on an entity beside a [`Text`] and a [`TextStyle`]. It holds
//! everything there is to say; the plugin writes into the `Text` as much of it as has
//! been typed so far. The style's `wrap` is the box's width: the text is broken into
//! lines there, and into pages of [`TextBox::lines`] lines. A word is put on the line
//! it will end up on from its first letter, so nothing jumps while it is typed.
use super::Pressed;
use crate::render::{Display, Parallax, Text};
use crate::text::{Align, Metrics, TextStyle, VAlign};
use alloc::string::String;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::message::{Message, MessageWriter};
use bevy_ecs::prelude::*;
use bevy_time::{Real, Time};
use bevy_transform::components::Transform;

/// The player dismissed the last page of this text box. The box keeps showing that
/// page until the game despawns it or gives it more to say.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextBoxFinished {
    /// The text box's entity.
    pub entity: Entity,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    /// Letters are appearing.
    Typing,
    /// The page is complete: the prompt blinks until confirm is pressed.
    Waiting,
    /// The last page has been dismissed.
    Done,
}

/// Seconds the prompt is shown, and then hidden, while it blinks.
const BLINK: f32 = 0.4;

/// Text that is typed out. Put it on an entity with a [`Text`] (left empty: its size
/// and colour are what count) and a [`TextStyle`] whose `wrap` is the box's width;
/// `Align::Left` and `VAlign::Top` make the entity the box's top left corner.
///
/// Confirm (see [`UiInput`](super::UiInput)) completes a page that is still being
/// typed; on a complete page it turns to the next, and after the last page it sends
/// [`TextBoxFinished`]. It runs on real time, so it also works while the game's clock
/// is paused.
#[derive(Component, Clone, Debug)]
#[require(Transform)]
pub struct TextBox {
    /// Everything it has to say. To change it, call [`TextBox::say`].
    pub text: String,
    /// Letters a second; 0 = each page at once.
    pub speed: f32,
    /// Lines to a page.
    pub lines: usize,
    /// Shown under the box's bottom right corner, blinking, while a page waits for
    /// confirm: `"PRESS X"`. Empty = nothing. (Set before the box is first shown.)
    pub prompt: &'static str,
    /// Whether confirm is listened to.
    pub active: bool,
    page: usize,
    /// Pages in all and letters on this page, once the text has been laid out.
    pages: usize,
    page_letters: usize,
    laid_out: bool,
    /// Letters of this page typed so far.
    letters: f32,
    phase: Phase,
    /// Seconds this page has been waiting.
    waited: f32,
    /// What the `Text` was last written for: page and letters.
    drawn: Option<(usize, usize)>,
    prompt_entity: Option<Entity>,
    prompt_shown: bool,
}

impl TextBox {
    /// A box that types `text` at `speed` letters a second, `lines` lines to a page.
    pub fn new(text: impl Into<String>, speed: f32, lines: usize) -> Self {
        TextBox {
            text: text.into(),
            speed,
            lines,
            prompt: "",
            active: true,
            page: 0,
            pages: 0,
            page_letters: 0,
            laid_out: false,
            letters: 0.0,
            phase: Phase::Typing,
            waited: 0.0,
            drawn: None,
            prompt_entity: None,
            prompt_shown: false,
        }
    }

    /// The same box with a prompt.
    pub fn prompt(mut self, prompt: &'static str) -> Self {
        self.prompt = prompt;
        self
    }

    /// Starts again from the first letter of a new text.
    pub fn say(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
        self.page = 0;
        self.laid_out = false;
        self.letters = 0.0;
        self.phase = Phase::Typing;
        self.drawn = None;
    }

    /// The page being shown, counted from 0.
    pub fn page(&self) -> usize {
        self.page
    }

    /// How many pages the text takes (0 until the box has first been shown).
    pub fn pages(&self) -> usize {
        self.pages
    }

    /// True while the page is complete and waits for confirm.
    pub fn waiting(&self) -> bool {
        self.phase == Phase::Waiting
    }

    /// True once the last page has been dismissed.
    pub fn finished(&self) -> bool {
        self.phase == Phase::Done
    }

    /// Whether the prompt is in the shown half of its blinking.
    fn prompt_due(&self) -> bool {
        self.phase == Phase::Waiting && (self.waited / BLINK) as u32 % 2 == 0
    }

    /// Moves on by one frame of `seconds`; `confirm` = the button went down. True
    /// when the last page was dismissed just now.
    fn step(&mut self, seconds: f32, confirm: bool) -> bool {
        // Not until the page has been measured.
        if !self.laid_out {
            return false;
        }
        let full = self.page_letters as f32;
        match self.phase {
            Phase::Typing => {
                if confirm || self.speed <= 0.0 {
                    self.letters = full;
                } else {
                    self.letters += self.speed * seconds;
                }
                if self.letters >= full {
                    self.letters = full;
                    self.phase = Phase::Waiting;
                    self.waited = 0.0;
                }
            }
            Phase::Waiting => {
                self.waited += seconds;
                if confirm && self.page + 1 < self.pages {
                    self.page += 1;
                    self.letters = 0.0;
                    self.phase = Phase::Typing;
                    self.laid_out = false;
                } else if confirm {
                    self.phase = Phase::Done;
                    return true;
                }
            }
            Phase::Done => {}
        }
        false
    }
}

/// How many pages of `lines` lines `text` takes when wrapped at `wrap` pixels, and how
/// many letters are on page `page` (spaces count; the ends of lines do not).
pub(crate) fn measure_pages(
    metrics: Metrics,
    text: &str,
    wrap: u32,
    lines: usize,
    page: usize,
) -> (usize, usize) {
    let lines = lines.max(1);
    let (mut count, mut letters) = (0, 0);
    for (number, (line, _)) in metrics.lines(text, wrap).enumerate() {
        count = number + 1;
        if number / lines == page {
            letters += line.chars().count();
        }
    }
    (count.div_ceil(lines), letters)
}

/// Writes the first `letters` letters of page `page` into `out`, line by line.
pub(crate) fn write_page(
    out: &mut String,
    metrics: Metrics,
    text: &str,
    wrap: u32,
    lines: usize,
    page: usize,
    letters: usize,
) {
    let lines = lines.max(1);
    out.clear();
    let mut left = letters;
    for (number, (line, _)) in metrics
        .lines(text, wrap)
        .skip(page * lines)
        .take(lines)
        .enumerate()
    {
        if left == 0 {
            return;
        }
        if number > 0 {
            out.push('\n');
        }
        for c in line.chars().take(left) {
            out.push(c);
            left -= 1;
        }
    }
}

/// Types on, and listens for confirm.
pub(crate) fn advance(
    pressed: Res<Pressed>,
    time: Res<Time<Real>>,
    mut boxes: Query<(Entity, &mut TextBox)>,
    mut finished: MessageWriter<TextBoxFinished>,
) {
    for (entity, mut text_box) in &mut boxes {
        if text_box.phase == Phase::Done {
            continue;
        }
        let confirm = pressed.confirm && text_box.active;
        if text_box.step(time.delta_secs(), confirm) {
            finished.write(TextBoxFinished { entity });
        }
    }
}

/// Writes what has been typed into each box's `Text`, and shows or hides its prompt.
#[allow(clippy::type_complexity)]
pub(crate) fn show(
    mut commands: Commands,
    display: Res<Display>,
    mut boxes: Query<(
        Entity,
        &mut TextBox,
        &mut Text,
        Option<&TextStyle>,
        Option<&Parallax>,
    )>,
    mut prompts: Query<&mut Text, (With<ChildOf>, Without<TextBox>)>,
) {
    for (entity, mut text_box, mut text, style, parallax) in &mut boxes {
        let style = style.copied().unwrap_or_default();
        let metrics = display.metrics(style.font, text.scale);
        // (Our own notes are not a change to the box.)
        let state = text_box.bypass_change_detection();
        if !state.laid_out {
            let (pages, letters) =
                measure_pages(metrics, &state.text, style.wrap, state.lines, state.page);
            (state.pages, state.page_letters) = (pages, letters);
            state.laid_out = true;
        }
        let typed = (state.letters as usize).min(state.page_letters);
        if state.drawn != Some((state.page, typed)) {
            state.drawn = Some((state.page, typed));
            write_page(
                &mut text.text,
                metrics,
                &state.text,
                style.wrap,
                state.lines,
                state.page,
                typed,
            );
        }
        if state.prompt.is_empty() {
            continue;
        }
        let due = state.prompt_due();
        let words = if due { state.prompt } else { "" };
        match state
            .prompt_entity
            .and_then(|prompt| prompts.get_mut(prompt).ok())
        {
            Some(mut prompt) => {
                if state.prompt_shown != due {
                    prompt.text.clear();
                    prompt.text.push_str(words);
                }
            }
            None => {
                // Under the last line, ending at the box's right edge.
                let lines = state.lines.max(1) as i32;
                let under = lines * metrics.line_height() + metrics.line_height() / 2;
                let mut prompt = commands.spawn((
                    Text::new(words, text.scale, text.color),
                    TextStyle {
                        align: Align::Right,
                        valign: VAlign::Top,
                        wrap: 0,
                        ..style
                    },
                    Transform::from_xyz(style.wrap as f32, -under as f32, 0.0),
                    ChildOf(entity),
                ));
                if let Some(parallax) = parallax {
                    prompt.insert(*parallax);
                }
                state.prompt_entity = Some(prompt.id());
            }
        }
        state.prompt_shown = due;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The built-in font at its own size: 8 pixels a letter.
    fn font() -> Metrics<'static> {
        Metrics::built_in(1)
    }

    const STORY: &str = "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG";

    #[test]
    fn text_is_cut_into_pages_of_lines() {
        // Ten letters to a line: THE QUICK / BROWN FOX / JUMPS OVER / THE LAZY / DOG
        assert_eq!(measure_pages(font(), STORY, 80, 2, 0), (3, 18));
        assert_eq!(measure_pages(font(), STORY, 80, 2, 1), (3, 18));
        assert_eq!(measure_pages(font(), STORY, 80, 2, 2), (3, 3));
        assert_eq!(measure_pages(font(), STORY, 80, 5, 0), (1, 39));
        // No lines to a page counts as one. Nothing to say is one empty page.
        assert_eq!(measure_pages(font(), STORY, 80, 0, 4), (5, 3));
        assert_eq!(measure_pages(font(), "", 80, 3, 0), (1, 0));
        // A new line in the text starts a new line in the box.
        assert_eq!(measure_pages(font(), "A\nB\nC", 80, 2, 1), (2, 1));
    }

    #[test]
    fn a_page_is_written_letter_by_letter_on_the_lines_it_ends_on() {
        let mut out = String::new();
        let mut write = |page, letters| {
            write_page(&mut out, font(), STORY, 80, 2, page, letters);
            out.clone()
        };
        assert_eq!(write(0, 0), "");
        assert_eq!(write(0, 5), "THE Q");
        assert_eq!(write(0, 9), "THE QUICK");
        // The tenth letter is the first of the second line: "BROWN" would still fit
        // on the first line as "B", but it is typed where the whole word goes.
        assert_eq!(write(0, 10), "THE QUICK\nB");
        assert_eq!(write(0, 18), "THE QUICK\nBROWN FOX");
        assert_eq!(write(0, 99), "THE QUICK\nBROWN FOX");
        assert_eq!(write(1, 12), "JUMPS OVER\nTH");
        assert_eq!(write(2, 3), "DOG");
        assert_eq!(write(3, 3), "");
    }

    /// A box whose text has been measured as `pages` pages of `letters` letters.
    fn laid_out(speed: f32, pages: usize, letters: usize) -> TextBox {
        let mut text_box = TextBox::new("", speed, 2);
        (text_box.pages, text_box.page_letters, text_box.laid_out) = (pages, letters, true);
        text_box
    }

    #[test]
    fn letters_appear_at_the_speed() {
        // 25 letters a second at 50 frames a second: one every other frame.
        let mut text_box = laid_out(25.0, 1, 4);
        let mut typed = alloc::vec::Vec::new();
        for _ in 0..9 {
            text_box.step(0.02, false);
            typed.push(text_box.letters as usize);
        }
        assert_eq!(typed, [0, 1, 1, 2, 2, 3, 3, 4, 4]);
        assert!(text_box.waiting());
    }

    #[test]
    fn confirm_completes_the_page_then_turns_it_then_finishes() {
        let mut text_box = laid_out(10.0, 2, 30);
        text_box.step(0.02, false);
        assert!(!text_box.waiting());
        // Still typing: confirm shows the whole page, and does not turn it.
        assert!(!text_box.step(0.02, true));
        assert!(text_box.waiting() && text_box.page() == 0 && text_box.letters == 30.0);
        // Complete: confirm turns to the next page, which has to be measured first.
        assert!(!text_box.step(0.02, true));
        assert!(text_box.page() == 1 && !text_box.waiting() && !text_box.laid_out);
        assert!(!text_box.step(0.02, true));
        assert_eq!(text_box.letters, 0.0);
        (text_box.page_letters, text_box.laid_out) = (5, true);
        assert!(!text_box.step(0.02, true));
        assert!(text_box.waiting());
        // The last page: confirm finishes, once.
        assert!(text_box.step(0.02, true));
        assert!(text_box.finished());
        assert!(!text_box.step(0.02, true));
    }

    #[test]
    fn the_prompt_blinks_while_a_page_waits() {
        let mut text_box = laid_out(0.0, 1, 10);
        assert!(!text_box.prompt_due());
        // No speed: the page is there at once.
        text_box.step(0.02, false);
        assert!(text_box.waiting() && text_box.prompt_due());
        // On for 0.4 s, off for 0.4 s: looked at after 0.2, 0.6, 1.0 and 1.4 s.
        let mut shown = alloc::vec::Vec::new();
        for frames in [10, 20, 20, 20] {
            for _ in 0..frames {
                text_box.step(0.02, false);
            }
            shown.push(text_box.prompt_due());
        }
        assert_eq!(shown, [true, false, true, false]);
        text_box.step(0.02, true);
        assert!(!text_box.prompt_due());
    }

    #[test]
    fn say_starts_again() {
        let mut text_box = laid_out(0.0, 1, 3);
        text_box.step(0.02, false);
        text_box.step(0.02, true);
        assert!(text_box.finished());
        text_box.say("MORE");
        assert!(!text_box.finished() && text_box.text == "MORE" && text_box.page() == 0);
    }
}
