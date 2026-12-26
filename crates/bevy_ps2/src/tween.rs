//! Tweens: a value that goes from one state to another over a time, along an easing curve.
//!
//! A [`Tween`] is a component. What it changes is its type: `Tween<Translation>` moves the
//! entity's `Transform`, `Tween<Tint>` changes its colour, `Tween<f32>` changes nothing and
//! just holds a number for the game to read. An entity can carry one tween of each kind
//! at once (move and fade, say), and each tween can be a short sequence of steps.
//!
//! ```ignore
//! // Slide in from the left with a small overshoot, wait, and drop out of the picture.
//! commands.spawn((
//!     Quad { size: Vec2::splat(48.0), color: Color(255, 200, 40) },
//!     Tween::translate(Vec3::new(-400.0, 0.0, 0.0), Vec3::ZERO, 0.5)
//!         .ease(Ease::BackOut)
//!         .wait(1.0)
//!         .then(Vec3::new(0.0, -300.0, 0.0), 0.4)
//!         .ease(Ease::QuadraticIn),
//! ));
//! ```
//!
//! The plugin moves every tween on once a frame, after the game's `Update` systems, by
//! `Time::delta`. The first frame of a tween shows its start; the frame in which its time
//! is up shows its end exactly, and `just_finished` is true for the game's next `Update`.
//!
//! The easing curves are Bevy's own (`bevy_curve::EaseFunction`, here under the name
//! [`Ease`]). A tween is a fixed size and nothing is allocated per frame.
//!
//! Each kind is moved by a job of its own (see `jobs`), which is only part of a game
//! that makes a tween of that kind.
use crate::jobs::{self, State};
use crate::{Color, Mesh3d, Quad, Sprite, Text};
use bevy_curve::Curve;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Quat, Vec3};
use bevy_transform::components::Transform;

/// The shape of the way from start to end: Bevy's `EaseFunction`.
///
/// `Linear` is a steady pace. `QuadraticIn` starts slowly, `QuadraticOut` ends slowly,
/// `QuadraticInOut` does both; `Cubic…` the same but more so. `BackIn`/`BackOut` swing a
/// little past the start or the end and come back, `BounceOut` drops onto the end like a
/// ball, `ElasticOut` shoots past it and settles like a spring. Bevy has more (`Sine…`,
/// `Quartic…`, `Circular…`, `Exponential…`, `SmoothStep`, `Steps`); they all work here.
pub use bevy_curve::EaseFunction as Ease;

/// The curve's height at `t` (0 at the start, 1 at the end): for a game that wants an
/// easing curve without a [`Tween`].
pub fn ease_at(ease: Ease, t: f32) -> f32 {
    ease.sample_unchecked(t)
}

/// How many steps one [`Tween`] can hold.
pub const STEPS: usize = 4;

/// What a [`Tween`] or a sprite animation does when it reaches its end. (A sprite
/// animation loops unless told otherwise; one that plays `Once` stops on its last frame
/// and sends a message.)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Repeat {
    /// Stops at the end and reports `finished`.
    #[default]
    Once,
    /// Starts again from the beginning, for ever.
    Loop,
    /// Runs back to the beginning the way it came, then forwards again, for ever.
    PingPong,
}

/// A kind of tween: what its values are and how to go between two of them.
///
/// The kinds that come with the plugin are [`Translation`], [`Rotation`], [`Scale`],
/// [`Tint`], [`Opacity`] and `f32`.
pub trait Tweened: Sized + Send + Sync + 'static {
    /// What is tweened: a number, a place, a rotation, a colour.
    type Value: Copy + Send + Sync + 'static;
    /// The value `t` of the way from `from` to `to`. `t` is 0 at the start and 1 at the
    /// end, and goes a little outside that range with the curves that overshoot.
    fn mix(from: Self::Value, to: Self::Value, t: f32) -> Self::Value;

    /// Moves every tween of this kind in the world on and writes its value where it
    /// belongs. The plugin calls it once a frame in a game that has such tweens. A kind
    /// that does not say otherwise only keeps the value, for the game to read.
    #[doc(hidden)]
    fn advance(world: &mut World, state: &mut State, seconds: f32) {
        jobs::each::<&mut Tween<Self>>(world, state, |mut tween| {
            if tween.due() {
                tween.tick(seconds);
            }
        });
    }
}

/// A tween of kind `K` and what it writes to.
type Target<K, T> = (&'static mut Tween<K>, T);

/// Moves the entity: `Transform::translation`.
pub struct Translation;
/// Turns the entity the short way round: `Transform::rotation`. Only 3D meshes are drawn
/// turned; quads, sprites and text are not. For more than half a turn, tween an angle
/// as a `Tween<f32>` and make the rotation from it.
pub struct Rotation;
/// Changes the entity's size: `Transform::scale`.
pub struct Scale;
/// Changes the colour of a `Quad`, a `Text` or a `Mesh3d`, or the tint of a `Sprite`.
pub struct Tint;
/// Changes how solid a `Sprite` or a `Mesh3d` is, from 0 (invisible) to 255.
pub struct Opacity;

impl Tweened for f32 {
    type Value = f32;
    fn mix(from: f32, to: f32, t: f32) -> f32 {
        from + (to - from) * t
    }
}

impl Tweened for Translation {
    type Value = Vec3;
    fn mix(from: Vec3, to: Vec3, t: f32) -> Vec3 {
        from + (to - from) * t
    }
    fn advance(world: &mut World, state: &mut State, seconds: f32) {
        type Moved = Target<Translation, &'static mut Transform>;
        jobs::each::<Moved>(world, state, |(mut tween, mut transform)| {
            if tween.due() {
                transform.translation = tween.tick(seconds);
            }
        });
    }
}

impl Tweened for Scale {
    type Value = Vec3;
    fn mix(from: Vec3, to: Vec3, t: f32) -> Vec3 {
        from + (to - from) * t
    }
    fn advance(world: &mut World, state: &mut State, seconds: f32) {
        type Scaled = Target<Scale, &'static mut Transform>;
        jobs::each::<Scaled>(world, state, |(mut tween, mut transform)| {
            if tween.due() {
                transform.scale = tween.tick(seconds);
            }
        });
    }
}

impl Tweened for Rotation {
    type Value = Quat;
    fn mix(from: Quat, to: Quat, t: f32) -> Quat {
        from.slerp(to, t)
    }
    fn advance(world: &mut World, state: &mut State, seconds: f32) {
        type Turned = Target<Rotation, &'static mut Transform>;
        jobs::each::<Turned>(world, state, |(mut tween, mut transform)| {
            if tween.due() {
                transform.rotation = tween.tick(seconds);
            }
        });
    }
}

/// One colour channel or an opacity: mixed, rounded and kept inside 0..=255.
fn mix_u8(from: u8, to: u8, t: f32) -> u8 {
    let mixed = from as f32 + (to as f32 - from as f32) * t;
    (mixed + 0.5).clamp(0.0, 255.0) as u8
}

impl Tweened for Tint {
    type Value = Color;
    fn mix(from: Color, to: Color, t: f32) -> Color {
        Color(
            mix_u8(from.0, to.0, t),
            mix_u8(from.1, to.1, t),
            mix_u8(from.2, to.2, t),
        )
    }
    fn advance(world: &mut World, state: &mut State, seconds: f32) {
        type Coloured = Target<
            Tint,
            (
                Option<&'static mut Quad>,
                Option<&'static mut Sprite>,
                Option<&'static mut Text>,
                Option<&'static mut Mesh3d>,
            ),
        >;
        jobs::each::<Coloured>(world, state, |(mut tween, (quad, sprite, text, mesh))| {
            if !tween.due() {
                return;
            }
            let color = tween.tick(seconds);
            if let Some(mut quad) = quad {
                quad.color = color;
            }
            if let Some(mut sprite) = sprite {
                sprite.tint = color;
            }
            if let Some(mut text) = text {
                text.color = color;
            }
            if let Some(mut mesh) = mesh {
                mesh.color = color;
            }
        });
    }
}

impl Tweened for Opacity {
    type Value = u8;
    fn mix(from: u8, to: u8, t: f32) -> u8 {
        mix_u8(from, to, t)
    }
    fn advance(world: &mut World, state: &mut State, seconds: f32) {
        type Faded = Target<Opacity, (Option<&'static mut Sprite>, Option<&'static mut Mesh3d>)>;
        jobs::each::<Faded>(world, state, |(mut tween, (sprite, mesh))| {
            if !tween.due() {
                return;
            }
            let opacity = tween.tick(seconds);
            if let Some(mut sprite) = sprite {
                sprite.opacity = opacity;
            }
            if let Some(mut mesh) = mesh {
                mesh.opacity = opacity;
            }
        });
    }
}

/// One leg of a tween: where it ends, how long it takes and along which curve.
#[derive(Clone, Copy)]
struct Step<V> {
    to: V,
    seconds: f32,
    ease: Ease,
}

/// Takes a value from one state to another over a time. See the [module](self) for what
/// each kind changes.
///
/// Make one with [`Tween::translate`], [`Tween::rotate`], [`Tween::scale`], [`Tween::tint`], [`Tween::fade`] or [`Tween::value`], then shape it:
/// [`ease`](Tween::ease) for the curve, [`then`](Tween::then) and [`wait`](Tween::wait)
/// for more steps, [`repeat`](Tween::repeat) to loop.
#[derive(Component, Clone)]
#[component(on_add = enlist::<K>)]
pub struct Tween<K: Tweened> {
    from: K::Value,
    steps: [Step<K::Value>; STEPS],
    count: usize,
    repeat: Repeat,
    /// Seconds all steps take together.
    length: f32,
    /// Seconds into the run (for `PingPong`: into the way there and back).
    at: f32,
    value: K::Value,
    started: bool,
    finished: bool,
    just_finished: bool,
}

impl Tween<Translation> {
    /// Moves the entity from one place to another.
    pub fn translate(from: Vec3, to: Vec3, seconds: f32) -> Self {
        Self::new(from, to, seconds)
    }
}

impl Tween<Rotation> {
    /// Turns the entity from one rotation to another, the short way round.
    pub fn rotate(from: Quat, to: Quat, seconds: f32) -> Self {
        Self::new(from, to, seconds)
    }
}

impl Tween<Scale> {
    /// Changes the entity's scale from one size to another.
    pub fn scale(from: Vec3, to: Vec3, seconds: f32) -> Self {
        Self::new(from, to, seconds)
    }
}

impl Tween<Tint> {
    /// Changes the entity's colour from one to another.
    pub fn tint(from: Color, to: Color, seconds: f32) -> Self {
        Self::new(from, to, seconds)
    }
}

impl Tween<Opacity> {
    /// Changes how solid the entity is, 0 (invisible) to 255.
    pub fn fade(from: u8, to: u8, seconds: f32) -> Self {
        Self::new(from, to, seconds)
    }
}

impl Tween<f32> {
    /// A number that changes by itself; read it with [`Tween::get`].
    pub fn value(from: f32, to: f32, seconds: f32) -> Self {
        Self::new(from, to, seconds)
    }
}

impl<K: Tweened> Tween<K> {
    /// A tween of one step at a steady pace, played once.
    pub fn new(from: K::Value, to: K::Value, seconds: f32) -> Self {
        let seconds = seconds.max(0.0);
        let step = Step {
            to,
            seconds,
            ease: Ease::Linear,
        };
        Self {
            from,
            steps: [step; STEPS],
            count: 1,
            repeat: Repeat::Once,
            length: seconds,
            at: 0.0,
            value: from,
            started: false,
            finished: false,
            just_finished: false,
        }
    }

    /// The curve of the step added last.
    pub fn ease(mut self, ease: Ease) -> Self {
        self.steps[self.count - 1].ease = ease;
        self
    }

    /// Another step: from where the last one ended to `to`, at a steady pace unless
    /// [`ease`](Tween::ease) follows.
    ///
    /// Panics if the tween already has [`STEPS`] steps.
    pub fn then(mut self, to: K::Value, seconds: f32) -> Self {
        assert!(self.count < STEPS, "a Tween holds at most {STEPS} steps");
        let seconds = seconds.max(0.0);
        self.steps[self.count] = Step {
            to,
            seconds,
            ease: Ease::Linear,
        };
        self.count += 1;
        self.length += seconds;
        self
    }

    /// Another step that stays where the last one ended for this long.
    pub fn wait(self, seconds: f32) -> Self {
        let here = self.steps[self.count - 1].to;
        self.then(here, seconds)
    }

    /// What happens at the end; see [`Repeat`].
    pub fn repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    /// The value now.
    pub fn get(&self) -> K::Value {
        self.value
    }

    /// True from the frame in which a [`Repeat::Once`] tween reached its end. A tween that
    /// loops never finishes.
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// True for one frame: the first `Update` after the tween reached its end.
    pub fn just_finished(&self) -> bool {
        self.just_finished
    }

    /// Seconds all the steps take together.
    pub fn seconds(&self) -> f32 {
        self.length
    }

    /// Plays it again from the start.
    pub fn restart(&mut self) {
        self.at = 0.0;
        self.value = self.from;
        self.started = false;
        self.finished = false;
        self.just_finished = false;
    }

    /// Moves the tween on by this many seconds and returns the new value. The first call
    /// does not move it: it gives the start. The plugin calls this for a `Tween` that is a
    /// component; call it yourself for one kept in a resource or inside another component.
    pub fn tick(&mut self, seconds: f32) -> K::Value {
        if self.finished {
            self.just_finished = false;
            return self.value;
        }
        if self.started {
            self.at += seconds;
        } else {
            self.started = true;
        }
        let length = self.length;
        let position = match self.repeat {
            Repeat::Once => {
                // A tenth of a millisecond early counts as there: frame times added up
                // as floats come out a hair short (five times 0.02 is not quite 0.1),
                // and the tween would take a frame longer than its length says.
                if self.at >= length - 0.0001 {
                    self.finished = true;
                    self.just_finished = true;
                    self.at = length;
                }
                self.at
            }
            Repeat::Loop => {
                self.wrap(length);
                self.at
            }
            Repeat::PingPong => {
                self.wrap(2.0 * length);
                if self.at <= length {
                    self.at
                } else {
                    2.0 * length - self.at
                }
            }
        };
        self.value = self.sample(position);
        self.value
    }

    /// Keeps `at` inside one period, so that it stays precise however long the game runs.
    fn wrap(&mut self, period: f32) {
        if period <= 0.0 {
            self.at = 0.0;
            return;
        }
        while self.at >= period {
            self.at -= period;
        }
    }

    /// The value this many seconds after the start.
    fn sample(&self, position: f32) -> K::Value {
        let mut from = self.from;
        let mut start = 0.0;
        for step in &self.steps[..self.count] {
            let end = start + step.seconds;
            if position < end {
                let t = (position - start) / step.seconds;
                // Exactly the start at the start: not every curve is exactly 0 there.
                if t <= 0.0 {
                    return from;
                }
                return K::mix(from, step.to, step.ease.sample_unchecked(t));
            }
            from = step.to;
            start = end;
        }
        // At or past the end: exactly the last target, whatever the curve.
        from
    }

    /// False for a tween that has nothing left to do, so that it is not written to (and
    /// not marked as changed) every frame.
    fn due(&self) -> bool {
        !self.finished || self.just_finished
    }
}

fn enlist<K: Tweened>(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<Tween<K>>(&mut world, |world, state, delta| {
        K::advance(world, state, delta.as_secs_f32());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURVES: [Ease; 16] = [
        Ease::Linear,
        Ease::QuadraticIn,
        Ease::QuadraticOut,
        Ease::QuadraticInOut,
        Ease::CubicIn,
        Ease::CubicOut,
        Ease::CubicInOut,
        Ease::BackIn,
        Ease::BackOut,
        Ease::BackInOut,
        Ease::BounceIn,
        Ease::BounceOut,
        Ease::BounceInOut,
        Ease::ElasticIn,
        Ease::ElasticOut,
        Ease::ElasticInOut,
    ];

    /// A tween from 0 to 1 in one second, at the value after `seconds`.
    fn at(ease: Ease, seconds: f32) -> f32 {
        let mut tween = Tween::value(0.0, 1.0, 1.0).ease(ease);
        tween.tick(0.0);
        tween.tick(seconds)
    }

    #[test]
    fn every_curve_starts_at_the_start_and_ends_at_the_end() {
        for ease in CURVES {
            assert_eq!(at(ease, 0.0), 0.0, "{ease:?} at 0");
            assert_eq!(at(ease, 1.0), 1.0, "{ease:?} at 1");
            assert_eq!(at(ease, 5.0), 1.0, "{ease:?} past the end");
            // And the curve itself comes close to both, so nothing jumps on the way in.
            assert!(ease.sample_unchecked(0.0).abs() < 0.001, "{ease:?} near 0");
            assert!(
                (ease.sample_unchecked(1.0) - 1.0).abs() < 0.001,
                "{ease:?} near 1"
            );
        }
    }

    #[test]
    fn the_plain_curves_never_go_back() {
        for ease in &CURVES[..7] {
            let mut last = 0.0;
            for step in 0..=200 {
                let value = ease.sample_unchecked(step as f32 / 200.0);
                assert!(value >= last, "{ease:?} goes back at step {step}");
                assert!((0.0..=1.0).contains(&value), "{ease:?} leaves 0..1");
                last = value;
            }
        }
    }

    #[test]
    fn the_curves_have_their_shapes() {
        assert_eq!(at(Ease::Linear, 0.25), 0.25);
        assert_eq!(at(Ease::QuadraticIn, 0.5), 0.25);
        assert_eq!(at(Ease::QuadraticOut, 0.5), 0.75);
        assert_eq!(at(Ease::CubicIn, 0.5), 0.125);
        assert_eq!(at(Ease::CubicInOut, 0.5), 0.5);
        // Back swings outside, bounce and elastic-out stay on their side of the end.
        assert!(at(Ease::BackIn, 0.2) < 0.0);
        assert!(at(Ease::BackOut, 0.8) > 1.0);
        assert!(at(Ease::ElasticOut, 0.15) > 1.0);
        for step in 0..=100 {
            let value = at(Ease::BounceOut, step as f32 / 100.0);
            assert!((0.0..=1.0).contains(&value));
        }
    }

    #[test]
    fn a_tween_played_once_finishes_once() {
        let mut tween = Tween::value(10.0, 20.0, 0.1);
        assert_eq!(tween.get(), 10.0);
        assert_eq!(tween.tick(0.02), 10.0); // the first frame shows the start
        assert!((tween.tick(0.05) - 15.0).abs() < 0.001);
        assert!(!tween.finished());
        assert_eq!(tween.tick(0.05), 20.0);
        assert!(tween.finished() && tween.just_finished());
        assert_eq!(tween.tick(0.05), 20.0);
        assert!(tween.finished() && !tween.just_finished() && !tween.due());
        tween.restart();
        assert_eq!(tween.tick(0.05), 10.0);
        assert!(!tween.finished());
    }

    #[test]
    fn steps_follow_each_other() {
        let mut tween = Tween::value(0.0, 10.0, 1.0)
            .wait(1.0)
            .then(30.0, 2.0)
            .ease(Ease::QuadraticIn);
        assert_eq!(tween.seconds(), 4.0);
        tween.tick(0.0);
        assert_eq!(tween.tick(0.5), 5.0);
        assert_eq!(tween.tick(1.0), 10.0); // 1.5 s: waiting
        assert_eq!(tween.tick(1.5), 15.0); // 3.0 s: half of the last step, squared
        assert_eq!(tween.tick(1.0), 30.0);
        assert!(tween.just_finished());
    }

    #[test]
    #[should_panic(expected = "at most 4 steps")]
    fn a_fifth_step_is_refused() {
        let _ = Tween::value(0.0, 1.0, 1.0)
            .wait(1.0)
            .wait(1.0)
            .wait(1.0)
            .wait(1.0);
    }

    #[test]
    fn loops_and_ping_pongs_go_on() {
        let mut looping = Tween::value(0.0, 8.0, 1.0).repeat(Repeat::Loop);
        let mut swinging = Tween::value(0.0, 8.0, 1.0).repeat(Repeat::PingPong);
        looping.tick(0.0);
        swinging.tick(0.0);
        let mut seen = [(0.0, 0.0); 6];
        for values in &mut seen {
            *values = (looping.tick(0.75), swinging.tick(0.75));
        }
        // 0.75, 1.5, 2.25, 3.0, 3.75, 4.5 seconds in.
        assert_eq!(seen.map(|(value, _)| value), [6.0, 4.0, 2.0, 0.0, 6.0, 4.0]);
        assert_eq!(seen.map(|(_, value)| value), [6.0, 4.0, 2.0, 8.0, 2.0, 4.0]);
        assert!(!looping.finished() && !swinging.finished());
    }

    #[test]
    fn a_tween_of_no_time_is_at_its_end_at_once() {
        let mut tween = Tween::value(1.0, 2.0, 0.0);
        assert_eq!(tween.tick(0.02), 2.0);
        assert!(tween.just_finished());
        let mut looping = Tween::value(1.0, 2.0, 0.0).repeat(Repeat::Loop);
        assert_eq!(looping.tick(0.02), 2.0);
        assert_eq!(looping.tick(0.02), 2.0);
    }

    /// The plugin's part, with a clock that moves 20 ms a frame.
    fn app() -> bevy_app::App {
        use bevy_app::{App, PostUpdate};
        crate::time::install();
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin)
            .insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
                core::time::Duration::from_millis(20),
            ))
            .init_resource::<jobs::Jobs>()
            .add_systems(PostUpdate, jobs::run);
        app
    }

    #[test]
    fn the_plugin_moves_tweens_and_a_stopped_clock_stops_them() {
        let mut app = app();
        let slider = app
            .world_mut()
            .spawn((
                Transform::default(),
                Tween::translate(Vec3::ZERO, Vec3::X * 100.0, 0.1),
                Tween::scale(Vec3::ONE, Vec3::splat(3.0), 0.1),
            ))
            .id();
        let x = |app: &bevy_app::App| app.world().get::<Transform>(slider).unwrap().translation.x;
        let finished = |app: &bevy_app::App| {
            let tween = app.world().get::<Tween<Translation>>(slider).unwrap();
            (tween.finished(), tween.just_finished())
        };
        app.update();
        assert_eq!(x(&app), 0.0); // the first frame shows the start
        app.update();
        assert!((x(&app) - 20.0).abs() < 0.001);
        let scale = app.world().get::<Transform>(slider).unwrap().scale;
        assert!((scale.x - 1.4).abs() < 0.001); // two kinds on one entity
        app.world_mut()
            .resource_mut::<bevy_time::Time<bevy_time::Virtual>>()
            .pause();
        app.update();
        app.update();
        assert!((x(&app) - 20.0).abs() < 0.001);
        app.world_mut()
            .resource_mut::<bevy_time::Time<bevy_time::Virtual>>()
            .unpause();
        for _ in 0..3 {
            app.update();
            assert_eq!(finished(&app), (false, false));
        }
        app.update();
        assert_eq!(x(&app), 100.0);
        assert_eq!(finished(&app), (true, true));
        app.update();
        assert_eq!(finished(&app), (true, false));
    }

    #[test]
    fn the_plugin_ticks_delays_and_cooldowns() {
        use crate::{Cooldown, Delay};
        let mut app = app();
        let waiting = app
            .world_mut()
            .spawn((Delay::new(0.05), Cooldown::new(0.05)))
            .id();
        let delay = |app: &bevy_app::App| {
            let delay = app.world().get::<Delay>(waiting).unwrap();
            (delay.finished(), delay.just_finished())
        };
        app.update(); // the first frame of a program takes no time
        assert!(
            app.world_mut()
                .get_mut::<Cooldown>(waiting)
                .unwrap()
                .trigger()
        );
        app.update();
        app.update();
        assert_eq!(delay(&app), (false, false));
        assert!(!app.world().get::<Cooldown>(waiting).unwrap().ready());
        app.update(); // 60 ms
        assert_eq!(delay(&app), (true, true));
        assert!(app.world().get::<Cooldown>(waiting).unwrap().ready());
        app.update();
        assert_eq!(delay(&app), (true, false));
    }

    #[test]
    fn a_game_without_the_plugin_can_still_hold_tweens() {
        let mut world = World::new();
        world.spawn(Tween::value(0.0, 1.0, 1.0));
    }

    #[test]
    fn colours_and_opacity_stay_in_range() {
        let (black, white) = (Color(0, 0, 0), Color(255, 255, 255));
        assert_eq!(Tint::mix(black, white, 0.5), Color(128, 128, 128));
        assert_eq!(Tint::mix(black, white, 1.2), white);
        assert_eq!(Tint::mix(black, white, -0.2), black);
        assert_eq!(Opacity::mix(255, 0, 0.5), 128);
        assert_eq!(Opacity::mix(255, 0, 1.1), 0);
    }
}
