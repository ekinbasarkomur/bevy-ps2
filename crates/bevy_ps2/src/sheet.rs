//! Sprite sheets and sprite animation.
//!
//! A sprite sheet is one texture holding many pictures of the same size in a grid. A
//! [`SpriteSheet`] says how the grid is laid out, so that a picture can be named by its
//! number; a [`SpriteAnimation`] shows a run of those pictures one after another on its
//! entity's [`Sprite`].
use crate::jobs;
use crate::render::{Sprite, TextureId};
use crate::tween::Repeat;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec2;
use bevy_time::Time;

/// How the pictures (frames) lie in a sprite sheet: a grid, counted from the top left,
/// row by row. Frame 0 is the top-left one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpriteSheet {
    /// The picture that holds the frames.
    pub texture: TextureId,
    /// Width and height of one frame, in texels.
    pub frame: (u32, u32),
    /// Frames in a row.
    pub columns: u32,
    /// Rows of frames.
    pub rows: u32,
    /// Texels between the texture's edge and the first frame.
    pub margin: u32,
    /// Texels between one frame and the next.
    pub spacing: u32,
}

impl SpriteSheet {
    /// A sheet of `columns` by `rows` frames, each `frame_width` by `frame_height` texels,
    /// that touch each other and start at the texture's top-left corner.
    pub const fn grid(
        texture: TextureId,
        frame_width: u32,
        frame_height: u32,
        columns: u32,
        rows: u32,
    ) -> Self {
        SpriteSheet {
            texture,
            frame: (frame_width, frame_height),
            columns,
            rows,
            margin: 0,
            spacing: 0,
        }
    }

    /// The same sheet with `margin` texels around the grid and `spacing` between frames.
    pub const fn with_margin(mut self, margin: u32, spacing: u32) -> Self {
        self.margin = margin;
        self.spacing = spacing;
        self
    }

    /// How many frames the sheet holds.
    pub const fn frames(&self) -> u32 {
        self.columns * self.rows
    }

    /// The part of the texture frame number `frame` takes, as [`Sprite::region`] wants
    /// it: (left, top, right, bottom) in texels. A number past the end counts on from
    /// the start again.
    pub const fn region(&self, frame: u32) -> (u32, u32, u32, u32) {
        let frame = frame % if self.frames() == 0 { 1 } else { self.frames() };
        let columns = if self.columns == 0 { 1 } else { self.columns };
        let left = self.margin + frame % columns * (self.frame.0 + self.spacing);
        let top = self.margin + frame / columns * (self.frame.1 + self.spacing);
        (left, top, left + self.frame.0, top + self.frame.1)
    }

    /// A sprite showing frame number `frame`, `size` pixels on screen.
    pub fn sprite(&self, frame: u32, size: Vec2) -> Sprite {
        Sprite {
            region: Some(self.region(frame)),
            ..Sprite::new(self.texture, size)
        }
    }
}

/// Which frames of the sheet an animation shows, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frames {
    /// Every frame from `first` to `last`, both included.
    Range {
        /// The first frame shown, counted from 0.
        first: u32,
        /// The last frame shown.
        last: u32,
    },
    /// These frames in this order. (A list in the program itself, so that playing an
    /// animation never takes memory.)
    List(&'static [u32]),
}

impl Frames {
    fn count(&self) -> u32 {
        match self {
            Frames::Range { first, last } => last.saturating_sub(*first) + 1,
            Frames::List(list) => list.len().max(1) as u32,
        }
    }

    fn at(&self, step: u32) -> u32 {
        match self {
            Frames::Range { first, .. } => first + step,
            Frames::List(list) => list.get(step as usize).copied().unwrap_or(0),
        }
    }
}

/// Shows frames of a [`SpriteSheet`] one after another on the entity's [`Sprite`]: every
/// frame the plugin sets the sprite's `texture` and `region` to the frame that is due.
///
/// The public fields may be changed at any time: `paused` to hold the picture, `speed`
/// to run faster or slower. To show other frames, call [`SpriteAnimation::play`].
#[derive(Component, Clone, Copy, Debug)]
#[component(on_add = enlist)]
pub struct SpriteAnimation {
    /// The sheet the frames come from.
    pub sheet: SpriteSheet,
    /// Which frames of the sheet are shown, in order.
    pub frames: Frames,
    /// Seconds each frame is shown.
    pub frame_seconds: f32,
    /// What happens after the last frame: stop, start again, or run back and forth.
    pub repeat: Repeat,
    /// 1 = as fast as `frame_seconds` says, 2 = twice as fast, 0 = standing still.
    pub speed: f32,
    /// Whether the picture is held still. False by default.
    pub paused: bool,
    /// Which of `frames` is showing, counted from 0.
    step: u32,
    /// Seconds the current frame has been showing.
    shown: f32,
    /// Ping-pong only: on the way back.
    backwards: bool,
    finished: bool,
}

impl SpriteAnimation {
    /// Frames `first` to `last` of the sheet (both included), each shown for
    /// `frame_seconds`, over and over.
    pub const fn new(sheet: SpriteSheet, first: u32, last: u32, frame_seconds: f32) -> Self {
        Self::with_frames(sheet, Frames::Range { first, last }, frame_seconds)
    }

    /// Like [`SpriteAnimation::new`], for frames that are not next to each other in the sheet.
    pub const fn from_list(sheet: SpriteSheet, frames: &'static [u32], frame_seconds: f32) -> Self {
        Self::with_frames(sheet, Frames::List(frames), frame_seconds)
    }

    const fn with_frames(sheet: SpriteSheet, frames: Frames, frame_seconds: f32) -> Self {
        SpriteAnimation {
            sheet,
            frames,
            frame_seconds,
            repeat: Repeat::Loop,
            speed: 1.0,
            paused: false,
            step: 0,
            shown: 0.0,
            backwards: false,
            finished: false,
        }
    }

    /// The same animation with another rule for what happens after the last frame.
    pub const fn with_repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    /// Switches to frames `first` to `last`, starting at `first`. Asking for the frames
    /// that are already playing changes nothing, so this can be called every frame
    /// ("while walking, play the walk").
    pub fn play(&mut self, first: u32, last: u32) {
        let frames = Frames::Range { first, last };
        if self.frames != frames {
            self.frames = frames;
            self.restart();
        }
    }

    /// Goes back to the first frame; a finished [`Repeat::Once`] animation plays again.
    pub fn restart(&mut self) {
        (self.step, self.shown, self.backwards, self.finished) = (0, 0.0, false, false);
    }

    /// Shows the frame that is due `seconds` after the first one began, at speed 1:
    /// `seconds ÷ frame_seconds` frames on, by the animation's `repeat` (the last
    /// frame after the end of a [`Repeat::Once`], round again for a [`Repeat::Loop`],
    /// back and forth for a [`Repeat::PingPong`]). The frame is set, not played to:
    /// nothing is finished and no message is sent. For frames the game times itself;
    /// [`StateFrames::driven`](crate::StateFrames::driven) calls it every frame.
    pub fn seek(&mut self, seconds: f32) {
        let last = self.frames.count() - 1;
        let (on, into) = if self.frame_seconds > 0.0 && seconds > 0.0 {
            let on = (seconds / self.frame_seconds) as u32;
            (on, seconds - on as f32 * self.frame_seconds)
        } else {
            (0, 0.0)
        };
        let (step, backwards) = match self.repeat {
            Repeat::Once => (on.min(last), false),
            Repeat::PingPong if last > 0 => {
                let lap = on % (2 * last);
                if lap > last {
                    (2 * last - lap, true)
                } else {
                    (lap, false)
                }
            }
            _ => (on % (last + 1), false),
        };
        (self.step, self.shown, self.backwards, self.finished) =
            (step, into.max(0.0), backwards, false);
    }

    /// The sheet frame showing now.
    pub fn frame(&self) -> u32 {
        self.frames.at(self.step.min(self.frames.count() - 1))
    }

    /// Whether a [`Repeat::Once`] animation has reached its end.
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Moves the animation on by `seconds`. Returns true at the moment a
    /// [`Repeat::Once`] animation ends. The plugin calls this every frame.
    pub fn advance(&mut self, seconds: f32) -> bool {
        let last = self.frames.count() - 1;
        self.step = self.step.min(last);
        // (The comparisons are written so that a NaN stops the animation too.)
        let runs = self.frame_seconds > 0.0 && self.speed > 0.0 && seconds > 0.0;
        if self.paused || self.finished || !runs {
            return false;
        }
        self.shown += seconds * self.speed;
        // After a long pause (a level loading, say) there is no point in catching up
        // through thousands of frames.
        let mut due = (self.shown / self.frame_seconds) as u32;
        if due > 1024 {
            (due, self.shown) = (1024, 0.0);
        } else {
            self.shown -= due as f32 * self.frame_seconds;
        }
        while due > 0 {
            due -= 1;
            match self.repeat {
                Repeat::Loop => self.step = if self.step == last { 0 } else { self.step + 1 },
                Repeat::Once if self.step == last => {
                    (self.finished, self.shown) = (true, 0.0);
                    return true;
                }
                Repeat::Once => self.step += 1,
                Repeat::PingPong if last == 0 => {}
                Repeat::PingPong => {
                    if self.step == last {
                        self.backwards = true;
                    } else if self.step == 0 {
                        self.backwards = false;
                    }
                    self.step = if self.backwards {
                        self.step - 1
                    } else {
                        self.step + 1
                    };
                }
            }
        }
        false
    }
}

/// Sent when a [`Repeat::Once`] animation has shown its last frame for its time. Read it
/// with a `MessageReader<SpriteAnimationFinished>`.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteAnimationFinished {
    /// The entity whose animation finished.
    pub entity: Entity,
}

/// The first animation of a game puts [`animate`] on the plugin's list (see
/// [`crate::jobs`]): a game without one has none of that code.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<SpriteAnimation>(&mut world, |world, state, _| {
        jobs::with::<Animating>(world, state, |(time, sprites, finished)| {
            animate(time, sprites, finished)
        });
    });
}

/// What [`animate`] reads and changes.
type Animating<'w, 's> = (
    Res<'w, Time>,
    Query<'w, 's, (Entity, &'static mut SpriteAnimation, &'static mut Sprite)>,
    MessageWriter<'w, SpriteAnimationFinished>,
);

/// Moves every sprite animation on by the frame's time and shows the frame that is due.
pub(crate) fn animate(
    time: Res<Time>,
    mut sprites: Query<(Entity, &mut SpriteAnimation, &mut Sprite)>,
    mut finished: MessageWriter<SpriteAnimationFinished>,
) {
    for (entity, mut animation, mut sprite) in &mut sprites {
        // (Not marked as changed when it stands still.)
        let stands = animation.paused || animation.finished;
        if !stands && animation.advance(time.delta_secs()) {
            finished.write(SpriteAnimationFinished { entity });
        }
        let region = Some(animation.sheet.region(animation.frame()));
        if sprite.region != region || sprite.texture != animation.sheet.texture {
            sprite.region = region;
            sprite.texture = animation.sheet.texture;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> SpriteSheet {
        SpriteSheet::grid(TextureId::for_tests(0), 16, 24, 4, 2)
    }

    #[test]
    fn frames_are_counted_row_by_row() {
        let sheet = sheet();
        assert_eq!(sheet.frames(), 8);
        assert_eq!(sheet.region(0), (0, 0, 16, 24));
        assert_eq!(sheet.region(3), (48, 0, 64, 24));
        assert_eq!(sheet.region(4), (0, 24, 16, 48));
        assert_eq!(sheet.region(7), (48, 24, 64, 48));
        // Past the end: on from the start.
        assert_eq!(sheet.region(9), sheet.region(1));
    }

    #[test]
    fn margin_and_spacing_move_the_frames() {
        let sheet = sheet().with_margin(2, 1);
        assert_eq!(sheet.region(0), (2, 2, 18, 26));
        assert_eq!(sheet.region(1), (19, 2, 35, 26));
        assert_eq!(sheet.region(5), (19, 27, 35, 51));
    }

    /// The frames shown when the animation is stepped `steps` times by one frame time.
    fn run(mut animation: SpriteAnimation, steps: usize) -> alloc::vec::Vec<u32> {
        let mut shown = alloc::vec![animation.frame()];
        for _ in 0..steps {
            animation.advance(0.5);
            shown.push(animation.frame());
        }
        shown
    }

    #[test]
    fn a_loop_starts_again() {
        let animation = SpriteAnimation::new(sheet(), 2, 4, 0.5);
        assert_eq!(run(animation, 6), [2, 3, 4, 2, 3, 4, 2]);
    }

    #[test]
    fn once_stops_on_the_last_frame_and_says_so_once() {
        let mut animation = SpriteAnimation::new(sheet(), 0, 2, 0.5).with_repeat(Repeat::Once);
        assert!(!animation.advance(0.5));
        assert!(!animation.advance(0.5));
        assert_eq!(animation.frame(), 2);
        assert!(!animation.finished());
        // The last frame is shown for its time too; then the animation ends.
        assert!(animation.advance(0.5));
        assert!(animation.finished());
        assert!(!animation.advance(0.5));
        assert_eq!(animation.frame(), 2);
        animation.restart();
        assert_eq!((animation.frame(), animation.finished()), (0, false));
    }

    #[test]
    fn ping_pong_turns_at_both_ends() {
        let animation = SpriteAnimation::new(sheet(), 0, 2, 0.5).with_repeat(Repeat::PingPong);
        assert_eq!(run(animation, 8), [0, 1, 2, 1, 0, 1, 2, 1, 0]);
        let single = SpriteAnimation::new(sheet(), 5, 5, 0.5).with_repeat(Repeat::PingPong);
        assert_eq!(run(single, 3), [5, 5, 5, 5]);
    }

    #[test]
    fn a_list_names_its_frames() {
        let animation = SpriteAnimation::from_list(sheet(), &[7, 0, 3], 0.5);
        assert_eq!(run(animation, 4), [7, 0, 3, 7, 0]);
    }

    #[test]
    fn time_adds_up_across_calls_and_speed_scales_it() {
        let mut animation = SpriteAnimation::new(sheet(), 0, 7, 0.5);
        animation.advance(0.25);
        assert_eq!(animation.frame(), 0);
        animation.advance(0.25);
        assert_eq!(animation.frame(), 1);
        // One call can pass several frames.
        animation.advance(1.5);
        assert_eq!(animation.frame(), 4);
        animation.speed = 2.0;
        animation.advance(0.5);
        assert_eq!(animation.frame(), 6);
        animation.paused = true;
        animation.advance(10.0);
        assert_eq!(animation.frame(), 6);
    }

    #[test]
    fn seek_shows_the_frame_due_at_a_time() {
        let mut animation = SpriteAnimation::new(sheet(), 0, 3, 0.5);
        animation.seek(1.2);
        assert_eq!(animation.frame(), 2);
        // Past the end it goes round again; and it plays on from where it was put.
        animation.seek(2.2);
        assert_eq!(animation.frame(), 0);
        animation.advance(0.3);
        assert_eq!(animation.frame(), 1);
        animation.seek(-1.0);
        assert_eq!(animation.frame(), 0);
        // Once: the last frame, and nothing is finished by being put there.
        let mut once = SpriteAnimation::new(sheet(), 0, 3, 0.5).with_repeat(Repeat::Once);
        once.seek(9.0);
        assert_eq!((once.frame(), once.finished()), (3, false));
        // Back and forth: 0 1 2 1 0 ..., so the fourth frame is 1 on the way back.
        let mut back = SpriteAnimation::new(sheet(), 0, 2, 0.5).with_repeat(Repeat::PingPong);
        back.seek(1.6);
        assert_eq!(back.frame(), 1);
        back.advance(0.5);
        assert_eq!(back.frame(), 0);
    }

    #[test]
    fn play_switches_frames_but_not_to_the_ones_already_playing() {
        let mut animation = SpriteAnimation::new(sheet(), 0, 3, 0.5);
        animation.advance(1.0);
        animation.play(0, 3);
        assert_eq!(animation.frame(), 2);
        animation.play(4, 7);
        assert_eq!(animation.frame(), 4);
    }

    #[test]
    fn nonsense_does_not_hang_or_panic() {
        let mut animation = SpriteAnimation::new(sheet(), 0, 3, 0.0);
        assert!(!animation.advance(1.0));
        animation.frame_seconds = 0.001;
        animation.advance(1.0e9);
        assert!(animation.frame() <= 3);
        // A range written backwards is its first frame alone.
        let mut backwards = SpriteAnimation::new(sheet(), 5, 2, 0.5);
        backwards.advance(2.0);
        assert_eq!(backwards.frame(), 5);
        let mut empty = SpriteAnimation::from_list(sheet(), &[], 0.5);
        empty.advance(2.0);
        assert_eq!(empty.frame(), 0);
    }
}
