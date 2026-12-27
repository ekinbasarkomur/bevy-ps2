//! The code of the guide "Rules are yours: health, damage and death" (docs/rules.md),
//! compiled.
//!
//! The guide quotes three kinds of code: pieces of this example (the game it builds),
//! pieces of the rules library (`crates/rules`), and a few rules written from nothing,
//! for its section "Writing your own". The third kind lives here, so that it is
//! compiled and run with the workspace. The last test reads the guide and fails if a
//! Rust snippet in it is in none of those places: a snippet that was edited in the
//! guide alone, and may no longer compile.
//!
//! Run it with `cargo test -p thicket --test guide`.
#![allow(dead_code, unused_imports, unused_mut, unused_variables, clippy::all)]

use bevy_app::prelude::*;
use bevy_ecs::message::Messages;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{Damage, HitGate, HitLanded, Ps2Systems};
use rules::RuleSet;

/// Health of your own, in one file and without the library: three hearts.
mod own_health {
    use super::*;

    /// How many hearts are left. No fractions, no time without harm.
    #[derive(Component)]
    pub struct Hearts(pub u8);

    /// What the rest of the game reads when something is out of hearts.
    #[derive(Message, Clone, Copy)]
    pub struct Fainted(pub Entity);

    /// The rule: every hit takes one heart, whatever its amount.
    fn lose_hearts(
        mut hits: MessageReader<HitLanded>,
        mut hearts: Query<&mut Hearts>,
        mut fainted: MessageWriter<Fainted>,
    ) {
        for hit in hits.read() {
            let Ok(mut hearts) = hearts.get_mut(hit.target) else {
                continue;
            };
            if hearts.0 == 0 {
                continue;
            }
            hearts.0 -= 1;
            if hearts.0 == 0 {
                fainted.write(Fainted(hit.target));
            }
        }
    }

    /// What `main` calls, once.
    pub fn add_hearts(app: &mut App) {
        // A reader of hits may run before anything that sends one exists.
        bevy_ps2::expect_hits(app.world_mut());
        app.add_message::<Fainted>()
            // After the engine's late jobs: the frame's hits are all there.
            .add_systems(PostUpdate, lose_hearts.after(Ps2Systems::LateJobs));
    }
}

/// A rule that changes a hit before health takes it: armour that takes a fixed amount
/// off every blow.
mod own_armour {
    use super::*;

    #[derive(Component)]
    pub struct Armour(pub f32);

    /// `MessageMutator` reads the frame's hits and may write to each where it lies.
    fn armour(mut hits: MessageMutator<HitLanded>, armours: Query<&Armour>) {
        for hit in hits.read() {
            if let Ok(armour) = armours.get(hit.target) {
                hit.damage.amount = (hit.damage.amount - armour.0).max(0.0);
            }
        }
    }

    pub fn add_armour(app: &mut App) {
        // After the library's resistance, before its health.
        app.add_systems(
            PostUpdate,
            armour.after(RuleSet::Resist).before(RuleSet::Health),
        );
    }
}

/// Sides of your own: the engine asks a function of two numbers, and the function is
/// the rule.
mod own_gate {
    use super::*;

    const GUARD: u32 = 1;
    const TOWN: u32 = 2;
    const BANDIT: u32 = 3;

    /// Guards and townsfolk never hit each other; bandits hit, and are hit by, everyone.
    pub fn at_war(attacker: u32, target: u32) -> bool {
        attacker == BANDIT || target == BANDIT
    }

    fn setup(mut commands: Commands) {
        commands.spawn(HitGate {
            key: GUARD,
            sends: at_war,
        });
    }

    #[test]
    fn the_town_is_at_peace_with_its_guard() {
        assert!(!at_war(GUARD, TOWN) && !at_war(TOWN, TOWN));
        assert!(at_war(BANDIT, TOWN) && at_war(GUARD, BANDIT));
    }
}

fn hit(target: Entity, amount: f32) -> HitLanded {
    HitLanded {
        attacker: Entity::PLACEHOLDER,
        source: Entity::PLACEHOLDER,
        target,
        collider: target,
        damage: Damage::new(amount),
        point: Vec3::ZERO,
        normal: Vec3::Y,
    }
}

#[test]
fn hearts_of_your_own_are_lost_one_a_hit() {
    use own_health::{Fainted, Hearts};
    let mut app = App::new();
    own_health::add_hearts(&mut app);
    let target = app.world_mut().spawn(Hearts(2)).id();
    let hearts = |app: &App| app.world().get::<Hearts>(target).map(|hearts| hearts.0);
    let fainted = |app: &App| app.world().resource::<Messages<Fainted>>().len();
    // A hit of 50 and a hit of a half: a heart each.
    app.world_mut().write_message(hit(target, 50.0));
    app.update();
    assert_eq!((hearts(&app), fainted(&app)), (Some(1), 0));
    app.world_mut().write_message(hit(target, 0.5));
    app.update();
    assert_eq!((hearts(&app), fainted(&app)), (Some(0), 1));
    // Out of hearts: another hit lands and changes nothing.
    app.world_mut().write_message(hit(target, 1.0));
    app.update();
    assert_eq!(hearts(&app), Some(0));
}

#[test]
fn armour_of_your_own_comes_off_before_the_librarys_health() {
    use own_armour::Armour;
    use rules::{Health, HealthPlugin};
    let mut app = App::new();
    app.insert_resource(bevy_time::Time::<()>::default());
    app.add_plugins(HealthPlugin);
    own_armour::add_armour(&mut app);
    let knight = app.world_mut().spawn((Health::new(10.0), Armour(3.0))).id();
    app.world_mut().write_message(hit(knight, 5.0));
    app.update();
    assert_eq!(app.world().get::<Health>(knight).map(|h| h.now), Some(8.0));
    // A blow lighter than the armour does nothing.
    app.world_mut().write_message(hit(knight, 2.0));
    app.update();
    assert_eq!(app.world().get::<Health>(knight).map(|h| h.now), Some(8.0));
}

fn lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

#[test]
fn every_snippet_of_the_guide_is_compiled_code() {
    let sources = [
        lines(include_str!("../src/lib.rs")),
        lines(include_str!("../src/kinds/gardener.rs")),
        lines(include_str!("../src/kinds/beetle.rs")),
        lines(include_str!("../src/kinds/mossling.rs")),
        lines(include_str!("../src/kinds/sporepod.rs")),
        lines(include_str!("../src/kinds/dewdrop.rs")),
        lines(include_str!("../src/kinds/scarecrow.rs")),
        lines(include_str!("../src/kinds/gate.rs")),
        lines(include_str!("guide.rs")),
        lines(include_str!("../../../crates/rules/src/lib.rs")),
        lines(include_str!("../../../crates/rules/src/health.rs")),
        lines(include_str!("../../../crates/rules/src/part.rs")),
        lines(include_str!("../../../crates/rules/src/resist.rs")),
        lines(include_str!("../../../crates/rules/src/team.rs")),
        lines(include_str!("../../../crates/rules/src/knock.rs")),
        lines(include_str!("../../../crates/rules/src/death.rs")),
        lines(include_str!("../../../crates/rules/src/blast.rs")),
        lines(include_str!("../../../crates/rules/src/revive.rs")),
        lines(include_str!("../../../crates/rules/src/pickup.rs")),
        lines(include_str!("../../hitboxes/src/lib.rs")),
        lines(include_str!("../../projectiles/src/lib.rs")),
        lines(include_str!("../../reactions/src/lib.rs")),
        lines(include_str!("../../blast/src/lib.rs")),
    ];
    let page = include_str!("../../../docs/rules.md");
    let (mut snippets, mut missing) = (0, Vec::new());
    // Odd pieces between the fences are snippets.
    for (at, snippet) in page.split("```").enumerate() {
        let Some(code) = snippet.strip_prefix("rust\n") else {
            continue;
        };
        assert!(at % 2 == 1, "a fence is not closed");
        snippets += 1;
        let wanted = lines(code);
        // A line of three dots stands for lines left out.
        for piece in wanted.split(|line| *line == "...") {
            let found = piece.is_empty()
                || sources
                    .iter()
                    .any(|source| source.windows(piece.len()).any(|run| run == piece));
            if !found {
                missing.push(format!(
                    "snippet {snippets}, from the line `{}`",
                    piece.first().copied().unwrap_or_default()
                ));
            }
        }
    }
    assert!(
        snippets >= 20,
        "the guide has {snippets} Rust snippets: fewer than it had"
    );
    assert!(
        missing.is_empty(),
        "snippets of the guide that are compiled nowhere:\n{}",
        missing.join("\n")
    );
}
