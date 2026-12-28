//! Coming back: the dead stand up again, and a message that says so.
//!
//! Not the engine: rules from the example library `rules`. Depend on the crate or copy
//! this file into your game.
//!
//! [`Health::revive`] and [`Health::reset`] are the two calls that give the dead
//! health; a game may call them from anywhere. Here are the two things games usually
//! build round them:
//!
//! - [`ComeBack`]: a while after it died, the entity is whole again and stands at a
//!   place the game names (a checkpoint, a gate) or where it fell;
//! - [`TellRevived`] and [`Revived`]: a message when a health that was at zero is above
//!   it again, however that came about.
use crate::death::SLACK;
use crate::{Died, Health, RuleSet};
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{Field, FromScene, InScene, Properties, PropertyApp, Unit, Value};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};

/// Beside a [`Health`]: `after` seconds after the entity died it has all its health
/// again ([`Health::revive`], so it is safe for its `invulnerable` seconds), and
/// stands where the entity `at` is, or where it fell when none is named.
///
/// ```ignore
/// let gate = commands.spawn(Transform::from_xyz(0.0, 0.0, 6.0)).id();
/// commands.entity(player).insert(ComeBack::after(1.5).at(gate));
/// ```
///
/// Only the `Transform` is set. A thing with a velocity of its own (a
/// [`CharacterState`](bevy_ps2::CharacterState), a push) keeps it: the game clears
/// what it wants cleared when it reads [`Revived`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ComeBack {
    /// Seconds from the death to standing up.
    pub after: f32,
    /// The entity at whose place it stands up; `None`: where it is.
    pub at: Option<Entity>,
    /// How many times it has come back.
    pub times: u32,
    /// The seconds left, once it has died.
    left: Option<f32>,
}

impl ComeBack {
    /// Back `seconds` after it died, where it fell.
    pub const fn after(seconds: f32) -> ComeBack {
        ComeBack {
            after: seconds,
            at: None,
            times: 0,
            left: None,
        }
    }

    /// The same, standing up where `entity` is.
    pub const fn at(mut self, entity: Entity) -> ComeBack {
        self.at = Some(entity);
        self
    }

    /// The seconds left until it stands up; `None` while it lives.
    pub fn remaining(&self) -> Option<f32> {
        self.left
    }
}

/// Adds [`come_back`] in [`RuleSet::React`].
pub struct ComeBackPlugin;

impl Plugin for ComeBackPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::order(app);
        app.add_message::<Died>()
            .add_systems(PostUpdate, come_back.in_set(RuleSet::React));
    }
}

/// Counts down the waits that have begun and stands up those that are over, then
/// starts the wait of every [`ComeBack`] whose entity has died.
pub fn come_back(
    time: Res<Time>,
    mut deaths: MessageReader<Died>,
    mut fallen: Query<(&mut ComeBack, &mut Health, Option<&mut Transform>)>,
    places: Query<&GlobalTransform>,
) {
    let seconds = time.delta_secs();
    for (mut back, mut health, place) in &mut fallen {
        let Some(left) = back.left else {
            continue;
        };
        if left - seconds > SLACK {
            back.left = Some(left - seconds);
            continue;
        }
        back.left = None;
        let whole = health.max;
        // (Stood up already by something else: it stays where that put it.)
        if !health.revive(whole) {
            continue;
        }
        back.times += 1;
        if let (Some(mut place), Some(at)) = (place, back.at.and_then(|at| places.get(at).ok())) {
            place.translation = at.translation();
        }
    }
    for died in deaths.read() {
        if let Ok((mut back, ..)) = fallen.get_mut(died.entity)
            && back.left.is_none()
        {
            back.left = Some(back.after);
        }
    }
}

/// A [`Health`] that had reached zero has health again: after [`Health::revive`],
/// [`Health::reset`], [`Health::heal`], or `now` written by the game. Sent once for
/// each death, before the frame's hits are taken: one that is stood up and struck
/// down in the same frame sends `Revived`, then [`Died`]. A system in `Update` reads
/// it the frame after.
///
/// **Only for an entity with a [`TellRevived`]**. Without one nothing keeps track of
/// the dead and nothing is sent.
///
/// ```ignore
/// commands.spawn((Health::new(100.0).invulnerable_for(1.0), TellRevived::default()));
///
/// fn stand_up(mut revived: MessageReader<Revived>, mut states: Query<&mut Doing>) {
///     for back in revived.read() {
///         if let Ok(mut doing) = states.get_mut(back.entity) {
///             *doing = Doing::GettingUp;
///         }
///     }
/// }
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revived {
    pub entity: Entity,
}

/// Beside a [`Health`]: tells when the dead stand up. With it a [`Revived`] message is
/// sent each time the entity's health, having been at zero, is above it again.
///
/// It keeps one thing: whether the entity is down (its [`Died`] was sent, or its
/// health was seen at zero at the end of a frame).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TellRevived {
    /// Down: a `Revived` is owed when it has health again.
    fallen: bool,
}

impl TellRevived {
    /// Whether the entity is down, as this component last saw it.
    pub fn fallen(&self) -> bool {
        self.fallen
    }
}

/// Adds the message [`Revived`] and [`tell_revived`], in [`RuleSet::Health`] before the
/// frame's hits are taken.
pub struct TellRevivedPlugin;

impl Plugin for TellRevivedPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::order(app);
        app.add_message::<Died>()
            .add_message::<Revived>()
            .add_systems(
                PostUpdate,
                tell_revived
                    .in_set(RuleSet::Health)
                    .before(crate::health::take_hits),
            );
    }
}

/// Notes who died, and says who of them has health again.
pub fn tell_revived(
    mut died: MessageReader<Died>,
    mut told: Query<(Entity, &Health, &mut TellRevived)>,
    mut revived: MessageWriter<Revived>,
) {
    // A death told last frame counts even if the game has stood it up since.
    for death in died.read() {
        if let Ok((_, _, mut tell)) = told.get_mut(death.entity)
            && !tell.fallen
        {
            tell.fallen = true;
        }
    }
    for (entity, health, mut tell) in &mut told {
        let down = health.now <= 0.0;
        if down != tell.fallen {
            if !down {
                revived.write(Revived { entity });
            }
            tell.fallen = down;
        }
    }
}

/// `app.property_in_scene::<ComeBack>("ComeBack")`: the property's number is the
/// seconds between dying and standing up, and `ComeBackAt` beside it names the object
/// of the same scene at whose place it stands up (without it: where it fell).
impl FromScene for ComeBack {
    fn from_scene(value: &Value, all: &Properties, scene: &InScene, entity: &mut EntityCommands) {
        let Some(seconds) = value.number() else {
            return;
        };
        let mut back = ComeBack::after(seconds);
        if let Some(name) = all.text("ComeBackAt").filter(|name| !name.is_empty()) {
            back.at = scene.entity(name);
        }
        entity.insert(back);
    }
}

/// Registers the Blender properties of [`ComeBack`] and describes them for the tools:
/// `ComeBack` and `ComeBackAt`.
pub fn properties(app: &mut App) {
    app.property_in_scene::<ComeBack>("ComeBack")
        .describe(
            Field::number("ComeBack", 1.5)
                .range(0.0, 1.0e6)
                .unit(Unit::Seconds)
                .group("Rules")
                .on("an object with Health")
                .about("That long after it died it is whole again."),
        )
        .describe(
            Field::object("ComeBackAt")
                .group("Rules")
                .companion_of("ComeBack")
                .about("The object at whose place it stands up; empty: where it fell."),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HealthPlugin;
    use crate::testing::{app, frame, hit, keep, send, sent};
    use bevy_math::Vec3;
    use bevy_ps2::Damage;

    fn blow(target: Entity) -> bevy_ps2::HitLanded {
        hit(target, target, Damage::new(10.0))
    }

    #[test]
    fn each_death_is_told_once_and_a_revival_only_where_it_is_asked_for() {
        for asked in [false, true] {
            let mut app = app();
            app.add_plugins((HealthPlugin, TellRevivedPlugin));
            keep::<Died>(&mut app);
            keep::<Revived>(&mut app);
            let world = app.world_mut();
            let target = world.spawn(Health::new(10.0).invulnerable_for(0.1)).id();
            let other = world.spawn(Health::new(10.0)).id();
            if asked {
                world.entity_mut(target).insert(TellRevived::default());
            }
            let frame_with = |app: &mut App, hits: &[Entity]| {
                for &target in hits {
                    send(app, blow(target));
                }
                frame(app, 0.04);
                (sent::<Died>(app).len(), sent::<Revived>(app).len())
            };
            // Both die. More hits on the dead: nothing more is said.
            assert_eq!(frame_with(&mut app, &[target, other]), (2, 0));
            assert_eq!(frame_with(&mut app, &[target]), (2, 0));
            // One stands up. It is safe at first: the hit of this frame does not count.
            let stand = |app: &mut App| {
                let mut health = app.world_mut().get_mut::<Health>(target).unwrap();
                health.revive(4.0)
            };
            assert!(stand(&mut app) && !stand(&mut app));
            let told = usize::from(asked);
            assert_eq!(frame_with(&mut app, &[target]), (2, told));
            assert_eq!(app.world().get::<Health>(target).unwrap().now, 4.0);
            // Still told once, however long it lives; the other is despawned dead.
            app.world_mut().despawn(other);
            assert_eq!(frame_with(&mut app, &[]), (2, told));
            assert_eq!(frame_with(&mut app, &[]), (2, told));
            // Its safe time is over: the next hit kills it, and that is a new death.
            assert_eq!(frame_with(&mut app, &[target]), (3, told));
            // Whole again by `reset`, and struck down in the frame it is told of.
            app.world_mut().get_mut::<Health>(target).unwrap().reset();
            assert_eq!(frame_with(&mut app, &[target]), (4, 2 * told));
            let down = |app: &App| app.world().get::<TellRevived>(target).map(|t| t.fallen());
            assert_eq!(down(&app), asked.then_some(false));
            frame_with(&mut app, &[]);
            assert_eq!(down(&app), asked.then_some(true));
        }
    }

    #[test]
    fn a_death_the_game_made_itself_is_seen_and_its_revival_told() {
        let mut app = app();
        app.add_plugins((HealthPlugin, TellRevivedPlugin));
        keep::<Revived>(&mut app);
        // Dead when the component arrives; and one that never dies.
        let mut dead = Health::new(10.0);
        dead.now = 0.0;
        let world = app.world_mut();
        let target = world.spawn((dead, TellRevived::default())).id();
        let other = world
            .spawn((Health::new(10.0), TellRevived::default()))
            .id();
        frame(&mut app, 0.04);
        assert!(sent::<Revived>(&app).is_empty());
        app.world_mut().get_mut::<Health>(target).unwrap().heal(1.0);
        frame(&mut app, 0.04);
        assert_eq!(sent::<Revived>(&app), [Revived { entity: target }]);
        // Killed by the game's own hand (no hit, no `Died`), seen at the frame's end.
        app.world_mut().get_mut::<Health>(target).unwrap().now = 0.0;
        frame(&mut app, 0.04);
        let mut health = app.world_mut().get_mut::<Health>(target).unwrap();
        assert!(health.revive(5.0));
        frame(&mut app, 0.04);
        assert_eq!(sent::<Revived>(&app).len(), 2);
        assert!(!app.world().get::<TellRevived>(other).unwrap().fallen());
    }

    #[test]
    fn the_dead_come_back_whole_at_the_place_named_after_their_time() {
        const FRAME: f32 = 1.0 / 60.0;
        let mut app = app();
        app.add_plugins((HealthPlugin, ComeBackPlugin, TellRevivedPlugin));
        keep::<Died>(&mut app);
        keep::<Revived>(&mut app);
        let world = app.world_mut();
        let gate = world.spawn(GlobalTransform::from_xyz(0.0, 0.0, 6.0)).id();
        let hero = world
            .spawn((
                Health::new(10.0).invulnerable_for(0.5),
                ComeBack::after(0.1).at(gate),
                TellRevived::default(),
                Transform::from_xyz(3.0, 0.0, -4.0),
            ))
            .id();
        // One that comes back where it fell, and one that stays dead.
        let stays = world
            .spawn((
                Health::new(10.0),
                ComeBack::after(0.1),
                Transform::from_xyz(1.0, 0.0, 1.0),
            ))
            .id();
        let mortal = world.spawn(Health::new(10.0)).id();
        for target in [hero, stays, mortal] {
            send(&mut app, blow(target));
        }
        // The frame of the hits, then the frame the death is heard: the wait begins.
        frame(&mut app, FRAME);
        frame(&mut app, FRAME);
        let back = |app: &App| *app.world().get::<ComeBack>(hero).unwrap();
        assert_eq!(back(&app).remaining(), Some(0.1));
        // Six frames of a sixtieth are a tenth of a second.
        for _ in 0..5 {
            frame(&mut app, FRAME);
            assert!(app.world().get::<Health>(hero).unwrap().is_dead());
        }
        frame(&mut app, FRAME);
        let world = app.world();
        let health = world.get::<Health>(hero).unwrap();
        // Whole, and safe as after a hit. (The frame's own end has counted a sixtieth.)
        assert_eq!(health.now, 10.0);
        assert!((health.safe - (0.5 - FRAME)).abs() < 1.0e-5);
        assert_eq!(
            world.get::<Transform>(hero).unwrap().translation,
            Vec3::new(0.0, 0.0, 6.0)
        );
        assert_eq!((back(&app).times, back(&app).remaining()), (1, None));
        assert_eq!(
            world.get::<Transform>(stays).unwrap().translation,
            Vec3::new(1.0, 0.0, 1.0)
        );
        assert!(!world.get::<Health>(stays).unwrap().is_dead());
        assert!(world.get::<Health>(mortal).unwrap().is_dead());
        assert_eq!(sent::<Revived>(&app), [Revived { entity: hero }]);
        // The next death is a new one, and it comes back again.
        app.world_mut().get_mut::<Health>(hero).unwrap().safe = 0.0;
        send(&mut app, blow(hero));
        for _ in 0..8 {
            frame(&mut app, FRAME);
        }
        assert_eq!(sent::<Died>(&app).len(), 4);
        assert_eq!(back(&app).times, 2);
    }
}
