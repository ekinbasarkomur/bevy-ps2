//! Tools for looking into a running game: lines and labels drawn over the picture, an
//! overlay that says where the frame's time went, a camera to fly round a level with,
//! and a clock that can be stopped, stepped a frame at a time and slowed down.
//!
//! None of it is part of [`Ps2Plugin`](crate::Ps2Plugin). It is compiled only with the
//! crate's `debug` feature, and does something only in a game that adds
//! [`DebugPlugin`]: a game that asks for neither has none of this code in its program.
//!
//! - [`DebugDraw`]: lines, boxes, balls, grids, rays and labels for one frame; with a
//!   flag, every collider and the level's collision.
//! - [`DebugOverlay`]: frame time bars and counts.
//! - [`FlyCamera`]: a free camera.
//! - [`DebugTime`]: pause, single frames, slow motion, through Bevy's `Time<Virtual>`.
//! - [`DebugKeys`]: the button combinations that switch each of them.
mod blast;
mod draw;
mod fly;
mod hits;
mod occluders;
mod overlay;

pub use blast::draw_blasts;
pub use draw::DebugDraw;
pub use fly::FlyCamera;
pub use hits::draw_hit_areas;
pub use occluders::draw_occluders;
pub use overlay::{DebugOverlay, OverlayReadout};

use crate::camera::View;
use crate::collide::Collider;
use crate::input::Port;
use crate::render::{Camera2d, Display, FrameStats};
use crate::scene::Scenes;
use crate::ui::SafeArea;
use bevy_app::{App, First, Last, Plugin, PostUpdate, PreUpdate};
use bevy_ecs::archetype::Archetypes;
use bevy_ecs::prelude::*;
use bevy_ecs::resource::IsResource;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_time::{Time, TimeSystems, Virtual};
use bevy_transform::TransformSystems;
use bevy_transform::components::GlobalTransform;
use ps2_rt::time;

/// Debug drawing, the overlay, the fly camera and the stoppable clock. Add it beside
/// `Ps2Plugin` in the builds you debug with, and switch on the `debug` feature of
/// `bevy_ps2` that it is compiled with:
///
/// ```ignore
/// // Cargo.toml:  bevy_ps2 = { workspace = true, features = ["debug"] }
/// app.add_plugins((Ps2Plugin, DebugPlugin));
/// ```
///
/// Nothing shows until the game draws something with [`DebugDraw`] or a combination
/// of [`DebugKeys`] is pressed.
pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        app.init_resource::<DebugDraw>()
            .init_resource::<DebugOverlay>()
            .init_resource::<DebugKeys>()
            .init_resource::<DebugTime>()
            .init_resource::<FlyCamera>()
            // Before Bevy moves its clocks on: whether the game's clock runs this frame.
            .add_systems(First, clock.before(TimeSystems))
            .add_systems(PreUpdate, keys)
            // After the game's `Update`, so that the fly camera has the last word on
            // where the picture is drawn from.
            .add_systems(PostUpdate, fly::fly.before(TransformSystems::Propagate))
            .add_systems(PostUpdate, outlines.after(TransformSystems::Propagate))
            // Over the finished picture, before it is shown.
            .add_systems(
                Last,
                show.after(crate::render::draw)
                    .before(crate::render::present),
            );
    }
}

/// The button combinations that work the debug tools, on one controller. Each is a
/// set of buttons: it fires in the frame the last of them goes down while the others
/// are held. An empty set (`&[]`) switches a combination off.
///
/// The game sees these buttons too: nothing is taken away from it. Choose combinations
/// it does not use; the defaults all hold SELECT.
///
/// | Field | Default | Does |
/// |-------|---------|------|
/// | `overlay` | SELECT + L1 + R1 | shows and hides the [`DebugOverlay`] |
/// | `colliders` | SELECT + L1 + □ | shows and hides colliders and level collision |
/// | `fly` | SELECT + L2 + R2 | takes the [`FlyCamera`] and hands back |
/// | `pause` | SELECT + START | stops and starts the game's clock |
/// | `step` | SELECT + d-pad right | one frame, with the clock stopped |
/// | `slow` | SELECT + d-pad down | slow motion (`slow_speed`) and back |
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct DebugKeys {
    /// The controller they are read from: port 1 unless changed.
    pub port: Port,
    /// Held together, these show and hide the [`DebugOverlay`]. SELECT + L1 + R1.
    pub overlay: &'static [GamepadButton],
    /// These show and hide colliders and level collision. SELECT + L1 + □.
    pub colliders: &'static [GamepadButton],
    /// These take the [`FlyCamera`] and hand back. SELECT + L2 + R2.
    pub fly: &'static [GamepadButton],
    /// These stop and start the game's clock. SELECT + START.
    pub pause: &'static [GamepadButton],
    /// These move the game on by one frame, with the clock stopped. SELECT + d-pad right.
    pub step: &'static [GamepadButton],
    /// These switch slow motion (`slow_speed`) on and off. SELECT + d-pad down.
    pub slow: &'static [GamepadButton],
    /// How fast the game's clock runs in slow motion: a quarter of its speed.
    pub slow_speed: f32,
}

impl Default for DebugKeys {
    fn default() -> Self {
        use GamepadButton::*;
        DebugKeys {
            port: Port::ONE,
            overlay: &[Select, LeftTrigger, RightTrigger],
            colliders: &[Select, LeftTrigger, West],
            fly: &[Select, LeftTrigger2, RightTrigger2],
            pause: &[Select, Start],
            step: &[Select, DPadRight],
            slow: &[Select, DPadDown],
            slow_speed: 0.25,
        }
    }
}

/// Whether a combination fires: every button of it is down, and one went down this
/// frame. `down` and `just` say that of one button.
pub(crate) fn fires(
    combination: &[GamepadButton],
    down: impl Fn(GamepadButton) -> bool,
    just: impl Fn(GamepadButton) -> bool,
) -> bool {
    !combination.is_empty()
        && combination.iter().all(|button| down(*button))
        && combination.iter().any(|button| just(*button))
}

/// Reads the combinations.
fn keys(
    keys: Res<DebugKeys>,
    pads: Query<(&Gamepad, &Port)>,
    mut overlay: ResMut<DebugOverlay>,
    mut draw: ResMut<DebugDraw>,
    mut camera: ResMut<FlyCamera>,
    mut clock: ResMut<DebugTime>,
) {
    let Some((pad, _)) = pads.iter().find(|(_, port)| **port == keys.port) else {
        return;
    };
    // Every default combination holds SELECT; most frames none of them can fire.
    if pad.get_just_pressed().next().is_none() {
        return;
    }
    let pressed = |combination| fires(combination, |b| pad.pressed(b), |b| pad.just_pressed(b));
    if pressed(keys.overlay) {
        overlay.shown = !overlay.shown;
    }
    if pressed(keys.colliders) {
        let on = !(draw.colliders || draw.level);
        (draw.colliders, draw.level) = (on, on);
    }
    if pressed(keys.fly) {
        camera.active = !camera.active;
    }
    if pressed(keys.pause) {
        clock.toggle();
    }
    if pressed(keys.step) {
        clock.step(1);
    }
    if pressed(keys.slow) {
        let slow = clock.speed() == 1.0;
        clock.set_speed(if slow { keys.slow_speed } else { 1.0 });
    }
}

/// Stops, steps and slows the game's clock. Added by [`DebugPlugin`].
///
/// This is Bevy's own `Time<Virtual>` worked for you: [`DebugTime::pause`] pauses it,
/// [`DebugTime::set_speed`] sets its relative speed, and a step lets it run for one
/// frame. So what stops is everything that reads `Time` (the game's systems, fixed
/// steps, the engine's tweens, animations, cameras and timers), and what goes on is
/// everything that reads `Time<Real>`: the menus and fades of
/// [`UiPlugin`](crate::UiPlugin), and whatever of yours should work in a paused game.
/// Systems still run every frame, and see buttons as ever; a system that counts frames
/// instead of time does not stop.
///
/// When all of it is switched off again, the clock is put back as the game had it
/// (its own pause and speed).
///
/// ```ignore
/// fn freeze_on_hit(mut clock: ResMut<DebugTime>, hits: MessageReader<Hit>) {
///     if !hits.is_empty() {
///         clock.pause();      // look at it; SELECT + d-pad right goes on frame by frame
///     }
/// }
/// ```
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct DebugTime {
    paused: bool,
    /// Frames still to run before the clock stops again.
    steps: u32,
    speed: f32,
    /// The fly camera holds the clock.
    pub(crate) frozen: bool,
    /// How the game had its clock before this took it over: paused, and its speed.
    before: Option<(bool, f32)>,
}

impl Default for DebugTime {
    fn default() -> Self {
        DebugTime {
            paused: false,
            steps: 0,
            speed: 1.0,
            frozen: false,
            before: None,
        }
    }
}

impl DebugTime {
    /// Stops the game's clock from the next frame on.
    pub fn pause(&mut self) {
        self.paused = true;
    }

    /// Lets it run again.
    pub fn resume(&mut self) {
        self.paused = false;
        self.steps = 0;
    }

    /// Stops it if it runs, starts it if it is stopped.
    pub fn toggle(&mut self) {
        if self.paused {
            self.resume();
        } else {
            self.pause();
        }
    }

    /// Whether the clock is stopped.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Stops the clock, after letting it run for `frames` more frames: each of them
    /// moves the game on by one frame's time.
    pub fn step(&mut self, frames: u32) {
        self.paused = true;
        self.steps += frames;
    }

    /// How fast the game's clock runs: 1 is as ever, 0.25 a quarter of the speed. On
    /// top of a speed the game has set itself.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.max(0.0);
    }

    /// How fast the game's clock runs: 1 is as ever. See [`set_speed`](Self::set_speed).
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// What the clock should do this frame, given how the game had it: (paused, speed).
    /// Uses up one step.
    pub(crate) fn this_frame(&mut self, game: (bool, f32)) -> (bool, f32) {
        let stepping = self.steps > 0;
        self.steps = self.steps.saturating_sub(1);
        let held = (self.paused || self.frozen) && !stepping;
        (held || game.0, game.1 * self.speed)
    }

    /// Whether this has any say over the clock at the moment.
    fn in_use(&self) -> bool {
        self.paused || self.frozen || self.speed != 1.0
    }
}

/// Sets Bevy's `Time<Virtual>` for the frame that is starting.
fn clock(mut debug: ResMut<DebugTime>, mut time: ResMut<Time<Virtual>>) {
    if !debug.in_use() {
        // Hand the clock back as it was found, once.
        if debug.before.is_some()
            && let Some((paused, speed)) = debug.before.take()
        {
            if !paused {
                time.unpause();
            }
            time.set_relative_speed(speed);
        }
        return;
    }
    let game = *debug
        .before
        .get_or_insert((time.is_paused(), time.relative_speed()));
    let (paused, speed) = debug.this_frame(game);
    if paused != time.is_paused() {
        if paused {
            time.pause();
        } else {
            time.unpause();
        }
    }
    if speed != time.relative_speed() {
        time.set_relative_speed(speed);
    }
}

/// Level collision with no more triangles than this is drawn whole; of a larger one,
/// the triangles over the squares of ground round the camera.
const WHOLE_LEVEL: usize = 300;

/// Queues the outlines of colliders and level collision, when asked for.
fn outlines(
    mut draw: ResMut<DebugDraw>,
    colliders: Query<(&Collider, &GlobalTransform)>,
    scenes: Res<Scenes>,
    view: Res<View>,
) {
    if !draw.enabled || !(draw.colliders || draw.level) {
        return;
    }
    if draw.colliders {
        let (solid, trigger) = (draw.collider_color, draw.trigger_color);
        for (collider, at) in &colliders {
            let color = if collider.trigger { trigger } else { solid };
            let (low, high, radius) = collider.extent(at);
            match radius {
                Some(radius) => draw.sphere((low + high) / 2.0, radius, color),
                None => draw.aabb(low, high, color),
            }
        }
    }
    if draw.level {
        let color = draw.level_color;
        let eye = view.eye().translation;
        let mut triangle = |corners: &[bevy_math::Vec3; 3]| {
            for i in 0..3 {
                draw.line(corners[i], corners[(i + 1) % 3], color);
            }
        };
        for collision in scenes.collisions() {
            if collision.len() <= WHOLE_LEVEL {
                collision.triangles.iter().for_each(&mut triangle);
                continue;
            }
            let cell = collision.cell;
            for (dx, dz) in [-1.0, 0.0, 1.0]
                .into_iter()
                .flat_map(|dx| [-1.0, 0.0, 1.0].into_iter().map(move |dz| (dx, dz)))
            {
                collision
                    .near(eye.x + dx * cell, eye.z + dz * cell)
                    .for_each(&mut triangle);
            }
        }
    }
}

/// Draws what was asked for this frame over the finished picture, and the overlay.
#[allow(clippy::too_many_arguments)]
fn show(
    mut display: ResMut<Display>,
    mut draw: ResMut<DebugDraw>,
    mut overlay: ResMut<DebugOverlay>,
    view: Res<View>,
    camera_2d: Res<Camera2d>,
    stats: Res<FrameStats>,
    safe: Option<Res<SafeArea>>,
    (entities, archetypes): (Query<(), Without<IsResource>>, &Archetypes),
    mut cost: Local<u32>,
) {
    // Nothing asked for and nothing shown: nothing done, and nothing sent.
    if draw.is_empty() && !overlay.shown {
        if draw.drawn() != (0, 0) || draw.dropped() != 0 {
            draw.clear((0, 0));
        }
        *cost = 0;
        return;
    }
    let started = time::cycles();
    let free = display.free_texture_kb();
    let (screen, packet, font) = display.debug_parts();
    let drawn = if draw.enabled {
        draw.flush(screen, packet, font, &view, camera_2d.position)
    } else {
        (0, 0)
    };
    draw.clear(drawn);
    if overlay.shown {
        let profile = &stats.profile;
        let numbers = OverlayReadout {
            micros: overlay::phase_micros(&stats),
            budget_micros: overlay::budget_micros(screen.height),
            triangles: stats.triangles,
            vu1_meshes: profile.vu1_meshes,
            cpu_meshes: profile.cpu_meshes,
            culled_meshes: profile.culled_meshes,
            heap_used: ps2_rt::heap::used(),
            heap_peak: ps2_rt::heap::peak(),
            vram_free_kb: free,
            // (Bevy keeps each resource on an entity of its own: not counted.)
            entities: entities.iter().len() as u32,
            archetypes: archetypes.len() as u32,
            cost_micros: *cost,
            ..Default::default()
        };
        let safe = safe.map_or_else(SafeArea::default, |safe| *safe);
        overlay.draw(screen, packet, font, safe, numbers);
    }
    packet.send_and_finish();
    *cost = time::micros(time::cycles().wrapping_sub(started));
}

#[cfg(test)]
mod tests {
    use super::*;
    use GamepadButton::{LeftTrigger, RightTrigger, Select, Start};

    #[test]
    fn a_combination_fires_once_when_its_last_button_goes_down() {
        let combination = [Select, LeftTrigger, RightTrigger];
        let fires_with = |down: &[GamepadButton], just: &[GamepadButton]| {
            fires(&combination, |b| down.contains(&b), |b| just.contains(&b))
        };
        // Two of three held: nothing. The third goes down: it fires. Held on: once only.
        assert!(!fires_with(&[Select, LeftTrigger], &[LeftTrigger]));
        assert!(fires_with(&combination, &[RightTrigger]));
        assert!(!fires_with(&combination, &[]));
        // Another button going down while it is held does not fire it again.
        assert!(!fires_with(
            &[Select, LeftTrigger, RightTrigger, Start],
            &[Start]
        ));
        // An empty combination never fires.
        assert!(!fires(&[], |_| true, |_| true));
    }

    #[test]
    fn a_step_runs_the_clock_for_exactly_that_many_frames() {
        let mut clock = DebugTime::default();
        let game = (false, 1.0);
        assert_eq!(clock.this_frame(game), (false, 1.0));
        clock.pause();
        assert_eq!(clock.this_frame(game), (true, 1.0));
        clock.step(3);
        let ran: [bool; 5] = core::array::from_fn(|_| !clock.this_frame(game).0);
        assert_eq!(ran, [true, true, true, false, false]);
        assert!(clock.is_paused());
        clock.resume();
        assert_eq!(clock.this_frame(game), (false, 1.0));
        // A step from a running clock stops it afterwards.
        clock.step(1);
        assert_eq!(clock.this_frame(game), (false, 1.0));
        assert_eq!(clock.this_frame(game), (true, 1.0));
    }

    #[test]
    fn slow_motion_is_on_top_of_the_games_own_speed_and_pause() {
        let mut clock = DebugTime::default();
        clock.set_speed(0.25);
        assert_eq!(clock.this_frame((false, 1.0)), (false, 0.25));
        assert_eq!(clock.this_frame((false, 2.0)), (false, 0.5));
        // A game that had paused itself stays paused, whatever is stepped.
        clock.step(1);
        assert_eq!(clock.this_frame((true, 1.0)), (true, 0.25));
        clock.set_speed(-3.0);
        assert_eq!(clock.speed(), 0.0);
        // The fly camera holds the clock like a pause, and a step still gets through.
        let mut clock = DebugTime {
            frozen: true,
            ..Default::default()
        };
        assert!(clock.in_use());
        assert_eq!(clock.this_frame((false, 1.0)), (true, 1.0));
        clock.step(1);
        assert_eq!(clock.this_frame((false, 1.0)), (false, 1.0));
    }
}
