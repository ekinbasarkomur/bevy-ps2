//! Pushed back by a hit.
//!
//! Not the engine: a rule from the example library `rules`. Depend on the crate or
//! copy this file into your game.
//!
//! The engine carries a push with every hit ([`Damage::knock`](bevy_ps2::Damage), in
//! metres a second) and says which way the hit came from ([`HitLanded::normal`]). What
//! a push does to a thing is game feel: [`KnockOnHit`] turns it into a velocity that
//! dies away, and [`knock_on_hit`] moves the entity by it ([`RuleSet::React`]: after
//! the engine has walked the characters, before transforms are passed down).
use crate::RuleSet;
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{Field, FromProperty, HitLanded, HitSide, HitWhen, Properties, PropertyApp, Value};
use bevy_time::Time;
use bevy_transform::components::Transform;

/// Pushes the entity back when it is hit, by the hit's
/// [`Damage::knock`](bevy_ps2::Damage): away from what hit it, at `knock × scale`
/// metres a second, slowing down by `drag`.
///
/// The push is kept in [`velocity`](KnockOnHit::velocity). With
/// [`moves`](KnockOnHit::moves) on (the default) the entity's `Transform` is moved by
/// it, through anything in the way: right for a dummy, a crate, an enemy on open
/// ground. A thing that walks on a level switches `moves` off
/// ([`carried`](KnockOnHit::carried)) and hands `velocity` to what walks it, so that
/// walls stop it: a [`MovePush`](bevy_ps2::MovePush) beside its
/// [`MoveIntent`](bevy_ps2::MoveIntent), or the velocity it gives to
/// [`Character::walk`](bevy_ps2::Character::walk).
///
/// ```ignore
/// commands.entity(dummy).insert(KnockOnHit::new(1.0));
/// // With a character:
/// commands.entity(enemy).insert(KnockOnHit::new(1.0).carried());
/// // ... in the enemy's walking system:
/// place.translation = character.walk(level, place.translation, wish + knock.velocity, false, seconds);
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct KnockOnHit {
    /// What the hit's knock is multiplied by: 1 as the attack says, 0.3 for something
    /// heavy, 0 for none.
    pub scale: f32,
    /// The share of its speed the push loses a second (8 unless set). A push of 4
    /// metres a second with a drag of 8 carries about half a metre: speed ÷ drag.
    pub drag: f32,
    /// Whether the entity's `Transform` is moved by the push.
    pub moves: bool,
    pub when: HitWhen,
    /// Whose hits, when not this entity's own.
    pub of: Option<Entity>,
    /// The push now, in metres a second, in the world's directions. Zero when at rest.
    pub velocity: Vec3,
}

impl KnockOnHit {
    /// Pushed by `scale` times each hit's knock, and moved by it.
    pub const fn new(scale: f32) -> KnockOnHit {
        KnockOnHit {
            scale,
            drag: 8.0,
            moves: true,
            when: HitWhen::ANY,
            of: None,
            velocity: Vec3::ZERO,
        }
    }

    /// The same, losing this share of its speed a second.
    pub const fn with_drag(mut self, drag: f32) -> KnockOnHit {
        self.drag = drag;
        self
    }

    /// The same, not moved: the game reads `velocity` and moves the thing itself.
    pub const fn carried(mut self) -> KnockOnHit {
        self.moves = false;
        self
    }

    /// The same, only for these hits.
    pub const fn when(mut self, when: HitWhen) -> KnockOnHit {
        self.when = when;
        self
    }

    /// The same, for the hits of `entity`.
    pub const fn of(mut self, entity: Entity) -> KnockOnHit {
        self.of = Some(entity);
        self
    }

    /// The push `hit` gives: away from what hit, for the one that was hit; the other
    /// way for the one that hit (a recoil).
    pub fn push_of(&self, hit: &HitLanded) -> Vec3 {
        let away = match self.when.side {
            HitSide::Target => -hit.normal,
            HitSide::Attacker => hit.normal,
        };
        away * (hit.damage.knock * self.scale)
    }

    /// Moves the push on by `seconds`: returns how far it carries in that time, and
    /// slows it. [`knock_on_hit`] calls this each frame.
    pub fn step(&mut self, seconds: f32) -> Vec3 {
        if self.velocity == Vec3::ZERO {
            return Vec3::ZERO;
        }
        let moved = self.velocity * seconds;
        self.velocity *= (1.0 - self.drag * seconds).max(0.0);
        // Slower than a centimetre a second: at rest.
        if self.velocity.length_squared() < 1.0e-4 {
            self.velocity = Vec3::ZERO;
        }
        moved
    }
}

/// Adds [`knock_on_hit`] in [`RuleSet::React`].
pub struct KnockPlugin;

impl Plugin for KnockPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::expect_hits(app);
        crate::order(app);
        app.add_systems(PostUpdate, knock_on_hit.in_set(RuleSet::React));
    }
}

/// Adds the push of each hit heard to the [`KnockOnHit`]s it is for, then moves every
/// push on by the frame's time.
pub fn knock_on_hit(
    time: Res<Time>,
    mut hits: MessageReader<HitLanded>,
    mut knocks: Query<(Entity, &mut KnockOnHit, &mut Transform)>,
) {
    for hit in hits.read() {
        for (entity, mut knock, _) in &mut knocks {
            if knock.when.matches(hit, knock.of.unwrap_or(entity)) {
                let push = knock.push_of(hit);
                if push != Vec3::ZERO {
                    knock.velocity += push;
                }
            }
        }
    }
    let seconds = time.delta_secs();
    for (_, mut knock, mut place) in &mut knocks {
        if knock.velocity == Vec3::ZERO {
            continue;
        }
        let moved = knock.step(seconds);
        if knock.moves {
            place.translation += moved;
        }
    }
}

/// `app.property::<KnockOnHit>("KnockOnHit")`: the property's number is the scale (on
/// alone is 1); `KnockDrag` beside it the share of its speed lost a second, and
/// `HitKind` and `MinDamage` which hits count ([`HitWhen`]).
impl FromProperty for KnockOnHit {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let mut when = HitWhen::ANY.at_least(all.number("MinDamage").unwrap_or(0.0));
        if let Some(kind) = all.number("HitKind") {
            when = when.of_kind(kind as u8);
        }
        let knock = KnockOnHit::new(value.number()?).when(when);
        Some(knock.with_drag(all.number("KnockDrag").unwrap_or(knock.drag)))
    }
}

/// Registers the Blender properties of this rule and describes them for the tools:
/// `KnockOnHit`, `KnockDrag`, and the two that say which hits push: `HitKind` and
/// `MinDamage`.
pub fn properties(app: &mut App) {
    app.property::<KnockOnHit>("KnockOnHit")
        .describe(
            Field::number("KnockOnHit", 1.0)
                .range(0.0, 100.0)
                .group("Rules")
                .on("an object with a collider")
                .about("Pushed back by a hit: what the hit's knock is multiplied by."),
        )
        .describe(
            Field::whole("HitKind", 0)
                .range(0.0, 255.0)
                .group("Rules")
                .companion_of("KnockOnHit")
                .about("Only hits of this kind of damage push."),
        )
        .describe(
            Field::number("MinDamage", 0.0)
                .range(0.0, 1.0e6)
                .group("Rules")
                .companion_of("KnockOnHit")
                .about("Only hits of at least this much damage push."),
        )
        .describe(
            Field::number("KnockDrag", 8.0)
                .range(0.0, 1000.0)
                .group("Rules")
                .companion_of("KnockOnHit")
                .about("The share of its speed the push loses a second."),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{app, frame, hit, send};
    use alloc::string::String;
    use bevy_ps2::Damage;

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn a_knock_pushes_away_from_the_hit_and_comes_to_rest() {
        let mut app = app();
        app.add_plugins(KnockPlugin);
        let world = app.world_mut();
        let target = world
            .spawn((KnockOnHit::new(0.5), Transform::IDENTITY))
            .id();
        let carried = world
            .spawn((KnockOnHit::new(1.0).carried(), Transform::IDENTITY))
            .id();
        // A knock of 4 from +x: pushed towards −x at 2 metres a second.
        let blow = Damage::new(1.0).with_knock(4.0);
        send(&mut app, hit(target, target, blow));
        send(&mut app, hit(carried, carried, blow));
        frame(&mut app, FRAME);
        let knock = *app.world().get::<KnockOnHit>(target).unwrap();
        assert!(knock.velocity.x < -1.5 && knock.velocity.x > -2.0);
        let moved = app.world().get::<Transform>(target).unwrap().translation;
        assert!((moved - Vec3::NEG_X * 2.0 * FRAME).length() < 1.0e-5);
        for _ in 0..120 {
            frame(&mut app, FRAME);
        }
        // About speed ÷ drag: a quarter of a metre, and then still.
        let place = app.world().get::<Transform>(target).unwrap().translation;
        assert!((place.x + 0.25).abs() < 0.03 && place.y == 0.0 && place.z == 0.0);
        assert_eq!(
            app.world().get::<KnockOnHit>(target).unwrap().velocity,
            Vec3::ZERO
        );
        // The carried one felt the push and was left where it was.
        assert_eq!(
            app.world().get::<Transform>(carried).unwrap().translation,
            Vec3::ZERO
        );
    }

    #[test]
    fn blender_properties_make_a_push() {
        let all = Properties(alloc::vec![
            (String::from("KnockDrag"), Value::Number(4.0)),
            (String::from("HitKind"), Value::Number(2.0)),
            (String::from("MinDamage"), Value::Number(5.0)),
        ]);
        let knock = KnockOnHit::from_property(&Value::Number(1.5), &all).unwrap();
        let when = HitWhen::ANY.of_kind(2).at_least(5.0);
        assert_eq!(knock, KnockOnHit::new(1.5).with_drag(4.0).when(when));
        let plain = KnockOnHit::from_property(&Value::Number(1.0), &Properties::default());
        assert_eq!(plain, Some(KnockOnHit::new(1.0)));
        let text = Value::Text(String::from("hard"));
        assert!(KnockOnHit::from_property(&text, &all).is_none());
    }
}
