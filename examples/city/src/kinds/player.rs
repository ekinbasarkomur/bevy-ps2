//! The player: a walker the controller moves.
//!
//! It is not in a Blender file, because it must not come and go with a tile: `lib.rs`
//! makes it once, in code, with `commands.spawn_kind("Player", ..)`. It is a kind all
//! the same, with fields, so its speeds are in the list the tools read.
//!
//! Left stick: walk (R1 held: run). Right stick: swing the camera. ✕: jump.
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    AnimationPlayer, Character, CharacterShape, Color, DrawWithin, FaceMovement, Field, Fields,
    Kind, KindInfo, KindShape, Mesh3d, Model, MoveIntent, Scenes, Unit,
};

#[derive(Component, Debug, PartialEq)]
pub struct Player {
    /// While a script walks the player (the tour), the controller is not read.
    pub scripted: bool,
}

impl Kind for Player {
    const NAME: &'static str = "Player";
    const FIELDS: &'static [Field] = &[
        Field::number("Speed", 4.0)
            .range(0.0, 20.0)
            .unit(Unit::MetresPerSecond)
            .about("Walking speed"),
        Field::number("RunSpeed", 12.0)
            .range(0.0, 40.0)
            .unit(Unit::MetresPerSecond)
            .about("Speed with R1 held"),
    ];

    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        let (walk, run) = (fields.number("Speed"), fields.number("RunSpeed"));
        entity.insert((
            Model::character("Walker"),
            // The engine walks it; `control` only says where to.
            MoveIntent::default().speeds(walk, run, walk / 2.0),
            FaceMovement::default(),
            Character {
                shape: CharacterShape::Capsule,
                ..Character::default()
            },
            // The player is drawn whatever the draw distance is measured from.
            DrawWithin::ALWAYS,
        ));
        Player { scripted: false }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, (control, animate, dress));
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("The walker the controller moves; made in code, once")
            .group("Bots")
            .shape(KindShape::Cone, 0.6)
            .color(Color(240, 200, 60))
            .model("CH_Walker")
    }
}

/// The controller, copied into the player's `MoveIntent`.
fn control(gamepads: Query<&Gamepad>, mut players: Query<(&Player, &mut MoveIntent)>) {
    let Some(pad) = gamepads.iter().next() else {
        return;
    };
    for (player, mut intent) in &mut players {
        if player.scripted {
            continue;
        }
        intent.wish = pad.left_stick();
        intent.run = pad.pressed(GamepadButton::RightTrigger);
        intent.jump = pad.just_pressed(GamepadButton::South);
    }
}

/// Walking if it wants to go somewhere, looking about if not.
fn animate(
    scenes: Res<Scenes>,
    mut players: Query<(&MoveIntent, &mut AnimationPlayer), With<Player>>,
) {
    for (intent, mut player) in &mut players {
        let name = if intent.wish == Vec2::ZERO {
            "Idle"
        } else {
            "Walk"
        };
        let wanted = scenes.animation(player.scene(), name);
        if wanted.is_some() && player.playing() != wanted {
            player.play(wanted.unwrap_or(0)).repeat = true;
        }
        // Legs as fast as the feet.
        let speed = if intent.run { 2.0 } else { 1.0 };
        if player.speed != speed {
            player.speed = speed;
        }
    }
}

/// The player's figure is the pedestrians', in yellow.
fn dress(
    players: Query<Entity, With<Player>>,
    parents: Query<&ChildOf>,
    mut meshes: Query<(Entity, &mut Mesh3d), Added<Mesh3d>>,
) {
    for (entity, mut mesh) in &mut meshes {
        if parents
            .iter_ancestors(entity)
            .any(|above| players.contains(above))
        {
            mesh.color = Color(240, 200, 60);
        }
    }
}
