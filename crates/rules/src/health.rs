//! Health: something that hits wear down, and the messages that say so.
//!
//! Not the engine: a rule from the example library `rules`. Depend on the crate or
//! copy this file into your game; it needs only what the engine gives every game, the
//! [`HitLanded`] message.
//!
//! - [`Health`]: on a target, lowered by the hits on it. A time without harm after
//!   each hit is a setting.
//! - [`Hurt`]: a hit counted, and how much is left. [`Died`]: that brought it to zero.
//! - [`HealthPlugin`]: adds the one system, [`take_hits`], after the engine's late work
//!   ([`RuleSet::Health`]), so that a blade's or a shot's hit of one frame lowers the
//!   health in that frame.
//!
//! The entity is never despawned here: what dying is belongs to the game (an animation,
//! a ragdoll, [`DespawnOnDeath`](crate::DespawnOnDeath), [`ComeBack`](crate::ComeBack)).
use crate::RuleSet;
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ps2::{Damage, Field, FromProperty, HitLanded, Properties, PropertyApp, Unit, Value};
use bevy_time::Time;

/// Something that can be worn down by hits. The entity (or a
/// [`Hurtbox`](bevy_ps2::Hurtbox) that names it) needs a
/// [`Collider`](bevy_ps2::Collider) for anything to hit it.
///
/// Every [`HitLanded`] on the entity takes its [`Damage::amount`] from `now`, unless the
/// entity is `safe` or already at zero. Each hit that counts sends [`Hurt`]; the one
/// that brings `now` to zero also sends [`Died`]. To stand the dead up again, call
/// [`Health::revive`] (or [`Health::reset`], for a new round); the next death sends
/// `Died` again.
///
/// ```ignore
/// commands.spawn((Health::new(30.0).invulnerable_for(0.5), Collider::sphere(0.5), Transform::IDENTITY));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Health {
    /// What is left. 0: dead.
    pub now: f32,
    /// What it is when whole.
    pub max: f32,
    /// A setting: after a hit that counts, the seconds during which no other does.
    /// 0 (the default): every hit counts.
    pub invulnerable: f32,
    /// The seconds left during which no hit counts. Set by a hit (to `invulnerable`),
    /// counted down each frame; a game can set it itself (a dodge, a spawn).
    pub safe: f32,
}

impl Health {
    /// Whole, with this much health.
    pub const fn new(max: f32) -> Health {
        Health {
            now: max,
            max,
            invulnerable: 0.0,
            safe: 0.0,
        }
    }

    /// The same, safe for `seconds` after each hit that counts.
    pub const fn invulnerable_for(mut self, seconds: f32) -> Health {
        self.invulnerable = seconds;
        self
    }

    /// Whether nothing is left.
    pub fn is_dead(&self) -> bool {
        self.now <= 0.0
    }

    /// What is left as a share of the whole, 0 to 1: for a bar.
    pub fn fraction(&self) -> f32 {
        if self.max > 0.0 {
            (self.now / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Gives back `amount`, never past `max`. (It brings the dead back too, as
    /// [`Health::revive`] does; `revive` is the one that says what it is doing.)
    pub fn heal(&mut self, amount: f32) {
        self.now = (self.now + amount).min(self.max);
    }

    /// Stands the dead up again with `amount` of health (never more than `max`), safe
    /// for its `invulnerable` seconds as after a hit, so that what killed it does not
    /// kill it again in the same frame. `true` if it was dead and now is not. The
    /// living are left as they are: call it without asking first.
    ///
    /// No message is owed for the old death: its [`Died`] was sent when it died. The
    /// next time `now` reaches zero, `Died` is sent again. A game that wants to hear
    /// of the standing up puts a [`TellRevived`](crate::TellRevived) beside the health.
    pub fn revive(&mut self, amount: f32) -> bool {
        if self.now > 0.0 || amount <= 0.0 {
            return false;
        }
        self.now = amount.min(self.max);
        self.safe = self.invulnerable;
        self.now > 0.0
    }

    /// As new: whole, and with no safe time running. For a new round or a level
    /// started again, dead or not.
    pub fn reset(&mut self) {
        (self.now, self.safe) = (self.max, 0.0);
    }

    /// Takes `amount` as a hit would: nothing while safe or dead; otherwise `now` goes
    /// down (not below 0) and the safe time starts. `true` if it counted.
    /// [`take_hits`] calls this for each [`HitLanded`]; a game may call it for harm
    /// that is no hit (a fall).
    pub fn take(&mut self, amount: f32) -> bool {
        if self.safe > 0.0 || self.now <= 0.0 {
            return false;
        }
        self.now = (self.now - amount).max(0.0);
        self.safe = self.invulnerable;
        true
    }
}

/// A [`HitLanded`] has lowered a target's [`Health`]. Not sent for a hit that did not
/// count (the target was safe, or dead already).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Hurt {
    pub target: Entity,
    pub attacker: Entity,
    /// What the hit did, as [`Health`] took it: after a part's
    /// [`HurtScale`](crate::HurtScale) and the target's
    /// [`Resistance`](crate::Resistance).
    pub damage: Damage,
    /// The health left.
    pub left: f32,
}

/// A target's [`Health`] has reached zero. Sent once, with the hit that did it.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Died {
    pub entity: Entity,
    /// The attacker of the last hit.
    pub by: Entity,
}

/// Adds health to a game: the messages [`Hurt`] and [`Died`], and [`take_hits`] in
/// [`RuleSet::Health`].
pub struct HealthPlugin;

impl Plugin for HealthPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::expect_hits(app);
        crate::order(app);
        app.add_message::<Hurt>()
            .add_message::<Died>()
            .add_systems(PostUpdate, take_hits.in_set(RuleSet::Health));
    }
}

/// Counts the safe times down, then takes each [`HitLanded`] of the frame.
pub fn take_hits(
    time: Res<Time>,
    mut hits: MessageReader<HitLanded>,
    mut healths: Query<&mut Health>,
    mut hurt: MessageWriter<Hurt>,
    mut died: MessageWriter<Died>,
) {
    let seconds = time.delta_secs();
    for mut health in &mut healths {
        // (Looked at before it is written: an entity nothing happens to does not count
        // as changed.)
        if health.safe > 0.0 {
            health.safe = (health.safe - seconds).max(0.0);
        }
    }
    for hit in hits.read() {
        let Ok(mut health) = healths.get_mut(hit.target) else {
            continue;
        };
        // (Asked before `take`, which would mark the health as changed.)
        if health.safe > 0.0 || health.now <= 0.0 || !health.take(hit.damage.amount) {
            continue;
        }
        hurt.write(Hurt {
            target: hit.target,
            attacker: hit.attacker,
            damage: hit.damage,
            left: health.now,
        });
        if health.now <= 0.0 {
            died.write(Died {
                entity: hit.target,
                by: hit.attacker,
            });
        }
    }
}

/// `app.property::<Health>("Health")`: the property's number is the health when whole;
/// `Invulnerable` beside it the seconds without harm after each hit that counts.
impl FromProperty for Health {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let max = value.number()?;
        Some(Health::new(max).invulnerable_for(all.number("Invulnerable").unwrap_or(0.0)))
    }
}

/// Registers the Blender properties of this rule and describes them for the tools
/// (the game's `assets/properties.json`, which the converter checks against and the
/// Blender add-on shows): `Health` and `Invulnerable`.
pub fn properties(app: &mut App) {
    app.property::<Health>("Health")
        .describe(
            Field::number("Health", 30.0)
                .range(0.0, 1.0e6)
                .group("Rules")
                .on("an object with a collider")
                .about("Hits wear it down; messages say when it is hurt and when it dies."),
        )
        .describe(
            Field::number("Invulnerable", 0.0)
                .range(0.0, 1.0e6)
                .unit(Unit::Seconds)
                .group("Rules")
                .companion_of("Health")
                .about("No hit counts for that long after one that did."),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{app, frame, hit, keep, send, sent};
    use alloc::string::String;
    use alloc::vec::Vec;

    fn game() -> App {
        let mut app = app();
        app.add_plugins(HealthPlugin);
        keep::<Hurt>(&mut app);
        keep::<Died>(&mut app);
        app
    }

    fn blow(target: Entity, amount: f32) -> HitLanded {
        hit(target, target, Damage::new(amount))
    }

    #[test]
    fn health_takes_hits_and_dies_once() {
        let mut app = game();
        let target = app.world_mut().spawn(Health::new(25.0)).id();
        for round in 0..4 {
            send(&mut app, blow(target, 10.0));
            frame(&mut app, 0.02);
            let left = [15.0, 5.0, 0.0, 0.0][round];
            assert_eq!(
                app.world().get::<Health>(target).map(|health| health.now),
                Some(left)
            );
        }
        // Three hits counted; the fourth found it dead.
        assert_eq!(sent::<Hurt>(&app).len(), 3);
        assert_eq!(
            sent::<Died>(&app),
            [Died {
                entity: target,
                by: Entity::PLACEHOLDER
            }]
        );
    }

    #[test]
    fn a_safe_time_follows_each_hit_that_counts() {
        let mut app = game();
        let target = app
            .world_mut()
            .spawn(Health::new(100.0).invulnerable_for(0.1))
            .id();
        let mut lefts = Vec::new();
        // A hit every frame of 0.04 s: one in three counts.
        for _ in 0..9 {
            send(&mut app, blow(target, 10.0));
            frame(&mut app, 0.04);
            lefts.push(app.world().get::<Health>(target).map_or(0.0, |h| h.now));
        }
        assert_eq!(
            lefts,
            [90.0, 90.0, 90.0, 80.0, 80.0, 80.0, 70.0, 70.0, 70.0]
        );
    }

    #[test]
    fn a_hit_on_something_without_health_is_only_a_message() {
        let mut app = game();
        let healthy = app.world_mut().spawn(Health::new(5.0)).id();
        let plain = app.world_mut().spawn_empty().id();
        send(&mut app, blow(plain, 10.0));
        frame(&mut app, 0.02);
        assert!(sent::<Hurt>(&app).is_empty());
        assert_eq!(
            app.world().get::<Health>(healthy).map(|health| health.now),
            Some(5.0)
        );
    }

    #[test]
    fn healing_stops_at_the_whole() {
        let mut health = Health::new(10.0);
        assert!(health.take(4.0));
        assert_eq!(health.fraction(), 0.6);
        health.heal(100.0);
        assert_eq!(health.now, 10.0);
        assert!(health.take(50.0) && health.is_dead() && !health.take(1.0));
    }

    #[test]
    fn the_revived_die_again_and_only_the_dead_are_revived() {
        let mut health = Health::new(10.0).invulnerable_for(0.5);
        // The living are left alone: no health given, no safe time started.
        assert!(health.take(4.0));
        health.safe = 0.0;
        assert!(!health.revive(10.0));
        assert_eq!((health.now, health.safe), (6.0, 0.0));
        assert!(health.take(6.0) && health.is_dead());
        // Nothing is no health to stand up with; more than the whole is the whole.
        assert!(!health.revive(0.0) && health.is_dead());
        assert!(health.revive(25.0));
        assert_eq!((health.now, health.safe), (10.0, 0.5));
        // Safe as after a hit; then it can be hurt, and die, again.
        assert!(!health.take(3.0));
        health.safe = 0.0;
        assert!(health.take(30.0) && health.is_dead());
        // As new, dead or alive.
        health.reset();
        assert_eq!(health, Health::new(10.0).invulnerable_for(0.5));
    }

    #[test]
    fn blender_properties_make_health() {
        let all = Properties(alloc::vec![
            (String::from("Health"), Value::Number(30.0)),
            (String::from("Invulnerable"), Value::Number(0.5)),
        ]);
        let health = Health::from_property(&Value::Number(30.0), &all).unwrap();
        assert_eq!(health, Health::new(30.0).invulnerable_for(0.5));
        let plain = Health::from_property(&Value::Number(8.0), &Properties::default());
        assert_eq!(plain, Some(Health::new(8.0)));
        let text = Value::Text(String::from("lots"));
        assert!(Health::from_property(&text, &all).is_none());
    }
}
