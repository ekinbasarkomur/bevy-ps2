//! Fading the screen to a colour and back, for the change from one screen to another.
//!
//! The graphics chip's plain rectangles ([`Quad`](crate::Quad)) cannot be see-through,
//! but its textured ones can. So the fade is a [`Sprite`] as large as the screen, in
//! front of everything, showing a small white texture in the fade's colour, and what
//! changes is its `opacity`. It is there only while a fade runs.
use crate::Color;
use crate::render::{Display, Parallax, Sprite, TextureId};
use bevy_ecs::message::{Message, MessageWriter};
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_time::{Real, Time};
use bevy_transform::components::Transform;

/// The screen is now covered completely: the frame on the TV shows only the fade's
/// colour. This is the moment to change what is behind it: set the next state, despawn
/// the old level and load the new one. The screen stays covered for this frame and the
/// next (and for as long as a load takes), then clears.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeCovered;

/// The fade is over: the screen is clear again.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeFinished;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Phase {
    #[default]
    Idle,
    /// Getting darker.
    Out,
    /// Fully covered, and drawn so once: [`FadeCovered`] is due.
    Covered,
    /// Covered for one more frame, in which the game's change takes effect.
    Hold,
    /// Covered until [`Fade::uncover`].
    Stay,
    /// Clearing.
    In,
}

/// Steps of a fraction do not add up exactly: this close to the end counts as the end.
const NEARLY: f32 = 1e-4;

/// What [`Fade::step`] has to tell.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Signal {
    Covered,
    Finished,
}

/// The fade over the whole screen. A resource of [`UiPlugin`](super::UiPlugin):
///
/// ```ignore
/// fn leave(mut fade: ResMut<Fade>) {
///     fade.start(Color(0, 0, 0), 0.5);          // half a second out, half a second back
/// }
/// fn swap(mut covered: MessageReader<FadeCovered>, mut next: ResMut<NextState<Screen>>) {
///     if covered.read().next().is_some() {
///         next.set(Screen::Game);
///     }
/// }
/// ```
///
/// It runs on real time, so it also works while the game's clock is paused.
#[derive(Resource, Debug)]
pub struct Fade {
    phase: Phase,
    color: Color,
    seconds_out: f32,
    seconds_in: f32,
    /// How much of the screen is covered: 0 to 1.
    cover: f32,
    /// Stay covered until told to clear.
    stay: bool,
    texture: Option<TextureId>,
    sprite: Option<Entity>,
}

impl Default for Fade {
    fn default() -> Self {
        Fade {
            phase: Phase::Idle,
            color: ps2_gs::Rgb(0, 0, 0),
            seconds_out: 0.0,
            seconds_in: 0.0,
            cover: 0.0,
            stay: false,
            texture: None,
            sprite: None,
        }
    }
}

impl Fade {
    /// The `translation.z` of the fade: it is in front of everything below this.
    pub const Z: f32 = 1000.0;

    /// Fades to `color` in `seconds`, then back in as long. [`FadeCovered`] is sent
    /// in between and [`FadeFinished`] at the end. Called while a fade runs, the new
    /// one goes on from as dark as the screen is now.
    pub fn start(&mut self, color: Color, seconds: f32) {
        self.cover(color, seconds);
        self.stay = false;
    }

    /// Fades to `color` in `seconds` and stays there, for a change that takes more than
    /// one frame's work spread over several. [`FadeCovered`] is sent when the screen is
    /// covered; call [`Fade::uncover`] when the game is ready to be seen.
    pub fn cover(&mut self, color: Color, seconds: f32) {
        self.color = color;
        self.seconds_out = seconds;
        self.seconds_in = seconds;
        self.stay = true;
        self.phase = Phase::Out;
    }

    /// Clears the screen again in `seconds`, after [`Fade::cover`]; [`FadeFinished`]
    /// is sent at the end. Does nothing if no fade is on.
    pub fn uncover(&mut self, seconds: f32) {
        self.seconds_in = seconds;
        self.stay = false;
        match self.phase {
            Phase::Idle => {}
            Phase::Stay => self.phase = Phase::In,
            // Still on its way out: it turns back once it is covered.
            _ => {}
        }
    }

    /// True from the start of a fade to its end.
    pub fn active(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// True while nothing of the game can be seen.
    pub fn covered(&self) -> bool {
        matches!(self.phase, Phase::Covered | Phase::Hold | Phase::Stay)
    }

    /// How strongly the fade's colour is drawn over the picture: 0 (not at all) to 255.
    pub fn opacity(&self) -> u8 {
        bevy_math::ops::round(self.cover.clamp(0.0, 1.0) * 255.0) as u8
    }

    /// Moves the fade on by one frame of `seconds`.
    pub(crate) fn step(&mut self, seconds: f32) -> Option<Signal> {
        // A length of 0 (or less) is done in one frame.
        let share = |length: f32| {
            if length > 0.0 { seconds / length } else { 1.0 }
        };
        match self.phase {
            Phase::Idle | Phase::Stay => None,
            Phase::Out => {
                self.cover += share(self.seconds_out);
                if self.cover >= 1.0 - NEARLY {
                    self.cover = 1.0;
                    self.phase = Phase::Covered;
                }
                None
            }
            // The last frame was drawn covered. Time does not count here: a frame
            // that loads a level can take as long as it likes.
            Phase::Covered => {
                self.phase = if self.stay { Phase::Stay } else { Phase::Hold };
                Some(Signal::Covered)
            }
            Phase::Hold => {
                self.phase = Phase::In;
                None
            }
            Phase::In => {
                self.cover -= share(self.seconds_in);
                if self.cover > NEARLY {
                    return None;
                }
                self.cover = 0.0;
                self.phase = Phase::Idle;
                Some(Signal::Finished)
            }
        }
    }
}

/// White, opaque: the sprite's tint gives it the fade's colour.
const WHITE: [u32; 64] = [0x80FF_FFFF; 64];

/// Moves the fade on and keeps its sprite as it should be.
pub(crate) fn run(
    mut fade: ResMut<Fade>,
    time: Res<Time<Real>>,
    mut commands: Commands,
    mut display: ResMut<Display>,
    mut sprites: Query<&mut Sprite>,
    mut covered: MessageWriter<FadeCovered>,
    mut finished: MessageWriter<FadeFinished>,
) {
    if fade.phase == Phase::Idle {
        return;
    }
    match fade.step(time.delta_secs()) {
        Some(Signal::Covered) => {
            covered.write(FadeCovered);
        }
        Some(Signal::Finished) => {
            finished.write(FadeFinished);
        }
        None => {}
    }
    if fade.phase == Phase::Idle {
        if let Some(sprite) = fade.sprite.take() {
            commands.entity(sprite).try_despawn();
        }
        return;
    }
    let (color, opacity) = (fade.color, fade.opacity());
    // The sprite is there already, unless this is the fade's first frame (or the game
    // has despawned it with everything else).
    if let Some(mut sprite) = fade.sprite.and_then(|sprite| sprites.get_mut(sprite).ok()) {
        if sprite.opacity != opacity || sprite.tint != color {
            sprite.opacity = opacity;
            sprite.tint = color;
        }
        return;
    }
    let display = display.bypass_change_detection();
    let texture = *fade
        .texture
        .get_or_insert_with(|| display.load_texture(8, 8, &WHITE));
    let size = Vec2::new(display.screen.width as f32, display.screen.height as f32);
    let sprite = Sprite {
        tint: color,
        opacity,
        ..Sprite::new(texture, size)
    };
    fade.sprite = Some(
        commands
            .spawn((
                sprite,
                Transform::from_xyz(0.0, 0.0, Fade::Z),
                Parallax::FIXED,
            ))
            .id(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    const BLACK: Color = ps2_gs::Rgb(0, 0, 0);

    /// Runs a fade for `frames` frames of a fiftieth of a second: the opacity after
    /// each, and in which frames the signals came.
    fn run(fade: &mut Fade, frames: usize) -> (Vec<u8>, Option<usize>, Option<usize>) {
        let (mut opacities, mut covered, mut finished) = (Vec::new(), None, None);
        for frame in 0..frames {
            match fade.step(0.02) {
                Some(Signal::Covered) => covered = Some(frame),
                Some(Signal::Finished) => finished = Some(frame),
                None => {}
            }
            opacities.push(fade.opacity());
        }
        (opacities, covered, finished)
    }

    #[test]
    fn out_covered_and_back() {
        let mut fade = Fade::default();
        assert!(!fade.active());
        fade.start(BLACK, 0.1);
        assert!(fade.active() && !fade.covered());
        let (opacities, covered, finished) = run(&mut fade, 14);
        // Five frames out. The fifth is drawn covered; the frame after it says so,
        // one more is held, and five frames lead back.
        assert_eq!(&opacities[..5], [51, 102, 153, 204, 255]);
        assert_eq!(covered, Some(5));
        assert_eq!(&opacities[5..7], [255, 255]);
        assert_eq!(&opacities[7..12], [204, 153, 102, 51, 0]);
        assert_eq!(finished, Some(11));
        assert!(!fade.active());
        assert_eq!(&opacities[12..], [0, 0]);
    }

    #[test]
    fn a_long_frame_while_covered_does_not_eat_the_way_back() {
        let mut fade = Fade::default();
        fade.start(BLACK, 0.1);
        run(&mut fade, 5);
        assert!(fade.covered());
        // The frame of the change took three seconds.
        assert_eq!(fade.step(3.0), Some(Signal::Covered));
        assert_eq!(fade.step(3.0), None);
        assert_eq!(fade.opacity(), 255);
        assert_eq!(fade.step(0.02), None);
        assert_eq!(fade.opacity(), 204);
    }

    #[test]
    fn cover_stays_until_uncovered() {
        let mut fade = Fade::default();
        fade.cover(BLACK, 0.04);
        let (opacities, covered, finished) = run(&mut fade, 30);
        assert_eq!(covered, Some(2));
        assert_eq!(finished, None);
        assert_eq!(opacities[29], 255);
        assert!(fade.covered());
        fade.uncover(0.04);
        let (opacities, _, finished) = run(&mut fade, 3);
        assert_eq!(opacities, [128, 0, 0]);
        assert_eq!(finished, Some(1));
    }

    #[test]
    fn no_time_at_all_is_one_frame_each_way() {
        let mut fade = Fade::default();
        fade.start(BLACK, 0.0);
        let (opacities, covered, finished) = run(&mut fade, 4);
        assert_eq!(opacities, [255, 255, 255, 0]);
        assert_eq!((covered, finished), (Some(1), Some(3)));
    }

    #[test]
    fn uncover_without_a_fade_does_nothing() {
        let mut fade = Fade::default();
        fade.uncover(1.0);
        assert!(!fade.active());
        assert_eq!(fade.step(0.02), None);
    }
}
