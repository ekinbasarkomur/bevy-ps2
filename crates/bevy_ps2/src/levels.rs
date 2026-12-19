//! Levels that come and go: one call takes the level in play away and brings the next
//! one in, a part each frame, so a loading screen keeps moving meanwhile.
//!
//! ```ignore
//! fn start(mut levels: ResMut<Levels>) {
//!     levels.switch_to("Island").with_prop("Coin");
//! }
//!
//! fn loading_screen(levels: Res<Levels>, mut bar: Query<&mut Quad, With<Bar>>) {
//!     if let (Some(done), Ok(mut bar)) = (levels.progress(), bar.single_mut()) {
//!         bar.size.x = 400.0 * done;
//!     }
//! }
//!
//! fn play(levels: Res<Levels>, scenes: Res<Scenes>) {
//!     let Some(level) = levels.scene() else { return };   // none while loading
//!     let collision = scenes.collision(level);
//! }
//! ```
//!
//! What belongs to a level is everything loaded from the moment of the first
//! [`Levels::switch_to`] on: the level's scene, its props, and also whatever the game
//! loads itself while a level is in play. All of it is unloaded at the next switch (see
//! [`Scenes::unload_since`] for why it is all or nothing). What should stay for the whole
//! game (the player's character, the font, the pictures of the user interface) is loaded
//! before the first switch.
use crate::jobs;
use crate::render::Display;
use crate::render3d::Meshes;
use crate::scene::{LoadMark, Loading, SceneError, SceneId, Scenes};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use core::any::Any;
use core::time::Duration;

/// The level in play.
struct Current {
    name: String,
    scene: SceneId,
    root: Entity,
}

/// The game's levels: which one is in play, and switching to another. See the
/// [module documentation](self).
#[derive(Resource, Default)]
pub struct Levels {
    /// Taken at the first switch: everything loaded after it belongs to a level.
    mark: Option<LoadMark>,
    current: Option<Current>,
    /// A switch that has been asked for and not begun: the level (`None`: just unload)
    /// and the props to load with it.
    wanted: Option<(Option<String>, Vec<String>)>,
    /// A switch under way: the level's name, what is being loaded now, the props still
    /// to load after that, and the level's scene once it is in.
    /// (Behind a pointer that does not say what it points to: what takes a half-loaded
    /// level apart is then only part of a game that switches levels.)
    loading: Option<Box<dyn Any + Send + Sync>>,
    fresh: bool,
    error: Option<SceneError>,
    switches: u32,
    /// What carries switches out, from the first one asked for until the plugin has
    /// taken it (see [`crate::jobs`]): a game that never switches has none of that code.
    job: jobs::Request,
}

struct Switch {
    name: String,
    loading: Loading,
    props: Vec<String>,
    /// Scenes loaded so far and scenes to load in all: the level and each prop.
    count: (u32, u32),
    level: Option<SceneId>,
}

impl Levels {
    /// Asks for the level `name` (the collection `LVL_<name>`, with `COL_<name>` and
    /// its props, as [`Scenes::load_level`] loads it). At the start of the next frame
    /// the level in play is despawned and unloaded with everything loaded since it came
    /// in; then the new level is loaded a part each frame ([`Loading`] says what a part
    /// is) and spawned, before the game's `Update` systems run. Meanwhile [`Levels::progress`] says how far it is and
    /// [`Levels::scene`] is `None`. Asking for the level that is in play loads it afresh.
    pub fn switch_to(&mut self, name: &str) -> &mut Self {
        self.wanted = Some((Some(String::from(name)), Vec::new()));
        self.job = Some(job);
        self
    }

    /// With the level just asked for, also load the prop `PROP_<name>`: one the level
    /// does not place itself but the game will spawn there ([`Scenes::spawn_prop`]).
    /// Loaded now, its first spawn does not stop the game to read a file.
    pub fn with_prop(&mut self, name: &str) -> &mut Self {
        if let Some((_, props)) = &mut self.wanted {
            props.push(String::from(name));
        }
        self
    }

    /// Takes the level in play away without loading another.
    pub fn unload(&mut self) {
        self.wanted = Some((None, Vec::new()));
        self.job = Some(job);
    }

    /// While a switch is asked for or under way: how much of the new level is loaded,
    /// from 0 to 1. `None` otherwise.
    pub fn progress(&self) -> Option<f32> {
        if self.wanted.is_some() {
            return Some(0.0);
        }
        let switch = self.loading.as_ref()?.downcast_ref::<Switch>()?;
        let (done, total) = switch.count;
        Some((done as f32 + switch.loading.progress()) / total as f32)
    }

    /// Whether a switch is asked for or under way.
    pub fn is_loading(&self) -> bool {
        self.wanted.is_some() || self.loading.is_some()
    }

    /// The scene of the level in play: for [`Scenes::collision`], [`Scenes::marker`]
    /// and the like. `None` while there is no level or one is being loaded.
    pub fn scene(&self) -> Option<SceneId> {
        self.current.as_ref().map(|level| level.scene)
    }

    /// The root entity of the level in play (see [`Scenes::spawn`]). Make what the game
    /// spawns for the level a child of it, and it is despawned with the level.
    pub fn root(&self) -> Option<Entity> {
        self.current.as_ref().map(|level| level.root)
    }

    /// The name of the level in play.
    pub fn name(&self) -> Option<&str> {
        self.current.as_ref().map(|level| level.name.as_str())
    }

    /// True for one frame: the one in which the game's systems first see a new level.
    /// The moment to place the player and spawn what the level's markers ask for.
    pub fn just_loaded(&self) -> bool {
        self.fresh
    }

    /// How many levels have been brought in so far.
    pub fn switches(&self) -> u32 {
        self.switches
    }

    /// Why the last switch failed, if it did (a missing file, mostly). Whatever had
    /// been loaded of that level is unloaded again, and no level is in play.
    pub fn error(&self) -> Option<SceneError> {
        self.error
    }
}

/// The job a switch has asked for, if the plugin has not taken it yet.
pub(crate) fn requested(world: &mut World) -> jobs::Request {
    let mut levels = world.get_resource_mut::<Levels>()?;
    levels.bypass_change_detection().job.take()
}

/// What [`run`] reads and changes.
type Switching<'w, 's> = (
    Commands<'w, 's>,
    ResMut<'w, Levels>,
    ResMut<'w, Scenes>,
    ResMut<'w, Display>,
    ResMut<'w, Meshes>,
);

/// [`run`] as an early job: at the start of a frame, so the game's own systems see a new
/// level complete.
fn job(world: &mut World, state: &mut jobs::State, _: Duration) {
    jobs::with::<Switching>(
        world,
        state,
        |(commands, levels, scenes, display, meshes)| {
            run(commands, levels, scenes, display, meshes)
        },
    );
}

/// Carries out switches: unloads, then loads a part a frame, then spawns the level.
/// Returns at once when no switch is asked for or under way.
pub(crate) fn run(
    mut commands: Commands,
    mut levels: ResMut<Levels>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    if !levels.is_loading() && !levels.fresh {
        return;
    }
    let levels = &mut *levels;
    levels.fresh = false;
    if let Some((name, mut props)) = levels.wanted.take() {
        // Out with the old: its entities, then everything loaded since the first switch
        // (a switch that was under way too).
        if let Some(level) = levels.current.take() {
            commands.entity(level.root).try_despawn();
        }
        match levels.mark {
            Some(mark) => scenes.unload_since(mark, &mut display, &mut meshes),
            None => levels.mark = Some(scenes.mark(&display, &meshes)),
        }
        levels.error = None;
        levels.loading = name.map(|name| {
            // (Props are taken off the end of the list: turn it round.)
            props.reverse();
            Box::new(Switch {
                loading: Loading::level(&name),
                name,
                count: (0, 1 + props.len() as u32),
                props,
                level: None,
            }) as Box<dyn Any + Send + Sync>
        });
        // The new level's first part comes in the next frame: this one is drawn with
        // the old level gone.
        return;
    }
    let Some(switch) = &mut levels.loading else {
        return;
    };
    let Some(switch) = switch.downcast_mut::<Switch>() else {
        return;
    };
    match switch.loading.step(&mut scenes, &mut display, &mut meshes) {
        Ok(None) => {}
        Ok(Some(scene)) => {
            switch.count.0 += 1;
            let level = *switch.level.get_or_insert(scene);
            if let Some(prop) = switch.props.pop() {
                switch.loading = Loading::prop(&prop);
                return;
            }
            let name = core::mem::take(&mut switch.name);
            levels.loading = None;
            levels.current = Some(Current {
                name,
                scene: level,
                root: scenes.spawn(level, &mut commands),
            });
            levels.fresh = true;
            levels.switches += 1;
        }
        Err(error) => {
            levels.error = Some(error);
            levels.loading = None;
            if let Some(mark) = levels.mark {
                scenes.unload_since(mark, &mut display, &mut meshes);
            }
        }
    }
}
