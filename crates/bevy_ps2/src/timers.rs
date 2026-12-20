//! Waiting: a [`Delay`] that runs out once and a [`Cooldown`] between two uses.
//!
//! Both are Bevy `Timer`s that tick by themselves. A `Timer` kept in a component or a
//! resource only moves when a system of the game calls `tick`; these two are moved by the
//! plugin, after the game's `Update` systems, with the frame's `Time::delta`. What they
//! say in `Update` is how things stood at the end of the frame before. Nothing is
//! allocated per frame.
use crate::jobs::{self, State};
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_time::{Timer, TimerMode};
use core::time::Duration;

/// Counts down once. Put it on an entity and ask it in `Update` whether the time is up.
///
/// ```ignore
/// commands.spawn((Bomb, Delay::new(3.0)));
///
/// fn explode(bombs: Query<(Entity, &Delay), With<Bomb>>, mut commands: Commands) {
///     for (bomb, delay) in &bombs {
///         if delay.just_finished() {
///             commands.entity(bomb).despawn();
///         }
///     }
/// }
/// ```
#[derive(Component, Clone, Debug)]
#[component(on_add = enlist_delays)]
pub struct Delay(Timer);

impl Delay {
    /// A delay of this many seconds from now.
    pub fn new(seconds: f32) -> Self {
        Self(Timer::from_seconds(seconds.max(0.0), TimerMode::Once))
    }

    /// True in the one frame in which the time ran out.
    pub fn just_finished(&self) -> bool {
        self.0.just_finished()
    }

    /// True from the frame in which the time ran out.
    pub fn finished(&self) -> bool {
        self.0.is_finished()
    }

    /// Seconds still to wait; 0 once finished.
    pub fn remaining(&self) -> f32 {
        self.0.remaining_secs()
    }

    /// How far the wait has come, from 0 (just started) to 1 (finished).
    pub fn fraction(&self) -> f32 {
        self.0.fraction()
    }

    /// Starts the same wait again from the beginning.
    pub fn restart(&mut self) {
        self.0.reset();
    }

    /// Moves the delay on. The plugin does this for a `Delay` that is a component; call it
    /// yourself for one kept in a resource or inside another component.
    pub fn tick(&mut self, delta: Duration) {
        self.0.tick(delta);
    }
}

/// A wait between two uses of something: a shot, a dash, a menu step. Ready at first.
///
/// ```ignore
/// commands.spawn((Player, Cooldown::new(0.4)));
///
/// fn shoot(mut players: Query<&mut Cooldown, With<Player>>, gamepads: Query<&Gamepad>) {
///     let pressed = gamepads.iter().any(|pad| pad.pressed(GamepadButton::South));
///     for mut cooldown in &mut players {
///         // `trigger` is true at most once every 0.4 s, however long the button is held.
///         if pressed && cooldown.trigger() {
///             // ... spawn a shot
///         }
///     }
/// }
/// ```
#[derive(Component, Clone, Debug)]
#[component(on_add = enlist_cooldowns)]
pub struct Cooldown(Timer);

impl Cooldown {
    /// A cooldown that lasts this many seconds after each use. It starts ready.
    pub fn new(seconds: f32) -> Self {
        let mut timer = Timer::from_seconds(seconds.max(0.0), TimerMode::Once);
        timer.finish();
        Self(timer)
    }

    /// True when the wait since the last use is over.
    pub fn ready(&self) -> bool {
        self.0.is_finished()
    }

    /// Uses it if it is ready: returns true and starts the wait. Returns false, and changes
    /// nothing, while the wait is still running.
    pub fn trigger(&mut self) -> bool {
        let ready = self.ready();
        if ready {
            self.0.reset();
        }
        ready
    }

    /// Seconds until it is ready again; 0 when ready.
    pub fn remaining(&self) -> f32 {
        self.0.remaining_secs()
    }

    /// How far the wait has come, from 0 (just used) to 1 (ready): the length of a bar on
    /// the screen.
    pub fn fraction(&self) -> f32 {
        self.0.fraction()
    }

    /// Makes it ready at once.
    pub fn reset(&mut self) {
        self.0.finish();
    }

    /// Moves the cooldown on. The plugin does this for a `Cooldown` that is a component;
    /// call it yourself for one kept in a resource or inside another component.
    pub fn tick(&mut self, delta: Duration) {
        self.0.tick(delta);
    }
}

fn enlist_delays(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<Delay>(&mut world, tick_delays);
}

fn enlist_cooldowns(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<Cooldown>(&mut world, tick_cooldowns);
}

/// Moves every [`Delay`] component on by the frame's time.
fn tick_delays(world: &mut World, state: &mut State, delta: Duration) {
    jobs::each::<&mut Delay>(world, state, |mut delay| {
        // A finished delay is ticked once more, which takes `just_finished` back, and then
        // left alone.
        if !delay.0.is_finished() || delay.0.just_finished() {
            delay.0.tick(delta);
        }
    });
}

/// Moves every [`Cooldown`] component on by the frame's time.
fn tick_cooldowns(world: &mut World, state: &mut State, delta: Duration) {
    jobs::each::<&mut Cooldown>(world, state, |mut cooldown| {
        if !cooldown.0.is_finished() {
            cooldown.0.tick(delta);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(20);

    #[test]
    fn a_delay_finishes_once() {
        let mut delay = Delay::new(0.05);
        delay.tick(FRAME);
        delay.tick(FRAME);
        assert!(!delay.finished() && !delay.just_finished());
        delay.tick(FRAME);
        assert!(delay.finished() && delay.just_finished());
        assert_eq!(delay.remaining(), 0.0);
        delay.tick(FRAME);
        assert!(delay.finished() && !delay.just_finished());
        delay.restart();
        assert!(!delay.finished());
    }

    #[test]
    fn a_cooldown_is_ready_first_and_again_after_its_time() {
        let mut cooldown = Cooldown::new(0.05);
        assert!(cooldown.ready() && cooldown.fraction() == 1.0);
        assert!(cooldown.trigger());
        assert!(!cooldown.trigger() && !cooldown.ready());
        cooldown.tick(FRAME);
        cooldown.tick(FRAME);
        assert!(!cooldown.trigger());
        cooldown.tick(FRAME);
        assert!(cooldown.ready() && cooldown.trigger());
        cooldown.reset();
        assert!(cooldown.ready());
    }
}
