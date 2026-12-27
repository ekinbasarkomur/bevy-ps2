//! Animation layers: more animations over the one a player plays, each on part of the
//! body only.
//!
//! An [`AnimationLayers`] goes on the entity with the [`AnimationPlayer`]. Each of its
//! layers plays an animation of its own, at its own time and speed, with a weight that
//! can be held or eased, on the bones of a [`BoneMask`]: the upper body aims while the
//! legs walk, run or crouch, whatever animation the player gives them. A layer either
//! puts its pose in place of what is under it ([`LayerMode::Override`]) or adds its
//! change from the rest pose on top ([`LayerMode::Additive`]: a breath, a flinch, a
//! lean).
//!
//! What is under the layers (the *base*) is the player's animation, mixed with an
//! [`AnimationBlend`]'s if the entity has one. Layers are applied in the order of their
//! slots, each over the result of the ones before.
//!
//! A job (see [`crate::jobs`]): a game that makes no `AnimationLayers` has none of this
//! code, and players without one are moved as before. Every function here is
//! `#[inline]`, so that it is compiled only into a game that uses it (see the top of
//! `hits.rs` for why: a module's mere presence can change how the rest of the plugin
//! is split up and inlined).
use crate::animation::{AnimationBlend, arrive, mix, move_on, pose_base};
use crate::jobs::{self, State};
use crate::scene::{AnimationPlayer, BLEND, FREE, LAYERS, Object, SceneId, Scenes, advance};
use crate::tween::{Ease, ease_at};
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemState;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Quat, Vec3};
use bevy_transform::components::Transform;
use core::time::Duration;

/// How many layers one [`AnimationLayers`] can hold (slots `0..MAX_LAYERS`).
pub const MAX_LAYERS: usize = 8;

/// How many names one [`BoneMask`] can hold besides its [`BoneMask::bones`] list.
pub const MASK_NAMES: usize = 8;

/// How a name in a [`BoneMask`] picks bones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The bone and everything under it (its children, theirs, and so on).
    Below,
    /// The bone alone.
    Only,
    /// Takes the bone and everything under it back out.
    NotBelow,
}

/// Which bones a layer moves: names of bones (or of any objects of the scene) as they
/// are in Blender. Made without allocating, so it can be a constant or be made every
/// frame; it is matched against the scene's objects once, the first frame the layer
/// plays (and again only if it changes).
///
/// ```ignore
/// const UPPER: BoneMask = BoneMask::from_bone("spine_02");                // and below
/// const ARMS: BoneMask = BoneMask::bones(&["UpperArm.L", "LowerArm.L"]);  // just these
/// const TORSO: BoneMask = BoneMask::from_bone("Torso").except_below("Head");
/// ```
///
/// Names are applied in order: the list, then each name as it was added. A name that
/// the scene does not have picks nothing ([`Layer::mask_size`] says how many objects
/// were picked). A name made while the game runs (read from a file) must live as long
/// as the game: `String::leak` it once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoneMask {
    all: bool,
    list: &'static [&'static str],
    names: [(&'static str, Pick); MASK_NAMES],
    count: u8,
}

impl BoneMask {
    /// No bones.
    #[inline]
    pub const fn none() -> Self {
        BoneMask {
            all: false,
            list: &[],
            names: [("", Pick::Only); MASK_NAMES],
            count: 0,
        }
    }

    /// Every object of the scene: a layer over the whole body.
    #[inline]
    pub const fn all() -> Self {
        let mut mask = Self::none();
        mask.all = true;
        mask
    }

    /// The bone called `name` and everything under it.
    #[inline]
    pub const fn from_bone(name: &'static str) -> Self {
        Self::none().with(name, Pick::Below)
    }

    /// Exactly these bones, not what is under them.
    #[inline]
    pub const fn bones(list: &'static [&'static str]) -> Self {
        let mut mask = Self::none();
        mask.list = list;
        mask
    }

    /// Adds the bone `name` and everything under it.
    #[inline]
    pub const fn and_below(self, name: &'static str) -> Self {
        self.with(name, Pick::Below)
    }

    /// Adds the bone `name` alone.
    #[inline]
    pub const fn and_bone(self, name: &'static str) -> Self {
        self.with(name, Pick::Only)
    }

    /// Takes the bone `name` and everything under it back out.
    #[inline]
    pub const fn except_below(self, name: &'static str) -> Self {
        self.with(name, Pick::NotBelow)
    }

    /// Adds a name picked as `pick`. Past [`MASK_NAMES`] names, more are left out.
    #[inline]
    pub const fn with(mut self, name: &'static str, pick: Pick) -> Self {
        if (self.count as usize) < MASK_NAMES {
            self.names[self.count as usize] = (name, pick);
            self.count += 1;
        }
        self
    }

    /// Marks in `bits` (one bit an object, in file order) the objects this mask picks.
    #[inline]
    fn resolve(&self, objects: &[Object], bits: &mut Vec<u32>) {
        bits.clear();
        bits.resize(objects.len().div_ceil(32), if self.all { !0 } else { 0 });
        let set = |bits: &mut Vec<u32>, i: usize, on: bool| {
            if on {
                bits[i / 32] |= 1 << (i % 32);
            } else {
                bits[i / 32] &= !(1 << (i % 32));
            }
        };
        for (i, object) in objects.iter().enumerate() {
            if self.list.contains(&object.name.as_str()) {
                set(bits, i, true);
            }
        }
        // For each name: which objects are under it (a parent always comes before its
        // children in the file, so one pass finds them).
        let mut under: Vec<bool> = Vec::new();
        for &(name, pick) in &self.names[..self.count as usize] {
            under.clear();
            for object in objects {
                let below = object.name == name
                    || (pick != Pick::Only && object.parent.is_some_and(|p| under[p]));
                under.push(below);
            }
            for (i, &below) in under.iter().enumerate() {
                if below {
                    set(bits, i, pick != Pick::NotBelow);
                }
            }
        }
    }
}

/// How a layer's pose goes over what is under it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerMode {
    /// In place of it: at weight 1 the masked bones are posed by the layer's animation
    /// alone (a bone the animation does not move stands as in the file), in between
    /// they are mixed as [`AnimationBlend`] mixes.
    #[default]
    Override,
    /// On top of it: what the layer's animation changes from the rest pose (the pose in
    /// the file) is added, times the weight. Bones the animation does not move are
    /// left as they are.
    Additive,
}

/// A value going from one number to another over a time, along an easing curve.
#[derive(Clone, Copy, Debug)]
struct Fade {
    from: f32,
    to: f32,
    time: f32,
    length: f32,
}

impl Fade {
    /// Moves on by `seconds`; the value now, and whether the fade is over.
    #[inline]
    fn step(&mut self, seconds: f32, ease: Ease) -> (f32, bool) {
        self.time += seconds;
        if self.time >= self.length {
            return (self.to, true);
        }
        let share = ease_at(ease, self.time / self.length);
        (self.from + (self.to - self.from) * share, false)
    }
}

/// One layer of an [`AnimationLayers`]: an animation on the bones of a mask.
#[derive(Debug)]
pub struct Layer {
    animation: Option<usize>,
    /// Seconds into the animation.
    pub time: f32,
    /// 1 is normal speed, 2 twice as fast, 0 paused, negative backwards. Not used while
    /// `in_step` is set. [`Layer::speed_to`] eases it.
    pub speed: f32,
    /// Start over at the end (true, the default) or stop on the last pose.
    pub repeat: bool,
    /// Keep the layer's animation as far through its length as the player's is
    /// through its own (as [`AnimationBlend::in_step`]). Off by default.
    pub in_step: bool,
    /// How much of the layer is applied: 0 none (the base exactly), 1 all of it.
    /// [`Layer::fade_to`] eases it.
    pub weight: f32,
    /// Override (the default) or additive.
    pub mode: LayerMode,
    /// The curve of [`Layer::fade_to`] and [`Layer::speed_to`]: `Ease::SmoothStep` by
    /// default.
    pub ease: Ease,
    weight_fade: Option<Fade>,
    speed_fade: Option<Fade>,
    mask: BoneMask,
    /// The mask matched against the scene: one bit an object, and how many are set.
    bits: Vec<u32>,
    picked: usize,
    /// The scene `bits` was made for; `None` until it is made (or after the mask
    /// changed).
    resolved: Option<SceneId>,
    /// The layer posed its bones last frame. When it then goes out (its weight comes
    /// to 0, it is stopped, its mask changes), the bones it alone moved are put back
    /// once: see [`Layer::leave`].
    shown: bool,
}

impl Default for Layer {
    #[inline]
    fn default() -> Self {
        Layer {
            animation: None,
            time: 0.0,
            speed: 1.0,
            repeat: true,
            in_step: false,
            weight: 0.0,
            mode: LayerMode::Override,
            ease: Ease::SmoothStep,
            weight_fade: None,
            speed_fade: None,
            mask: BoneMask::none(),
            bits: Vec::new(),
            picked: 0,
            resolved: None,
            shown: false,
        }
    }
}

impl Layer {
    /// Plays `animation` (a number from [`Scenes::animation`]) from its beginning;
    /// asking again for the one that plays changes nothing, so it can be called every
    /// frame.
    #[inline]
    pub fn play(&mut self, animation: usize) -> &mut Self {
        if self.animation != Some(animation) {
            (self.animation, self.time) = (Some(animation), 0.0);
        }
        self
    }

    /// Stops the layer: the base alone, as if it had weight 0.
    #[inline]
    pub fn stop(&mut self) {
        self.animation = None;
        self.weight_fade = None;
    }

    /// The animation the layer plays, if any.
    #[inline]
    pub fn animation(&self) -> Option<usize> {
        self.animation
    }

    /// Sets the bones the layer moves. The same mask again changes nothing.
    #[inline]
    pub fn mask(&mut self, mask: BoneMask) -> &mut Self {
        if self.mask != mask {
            self.mask = mask;
            self.resolved = None;
        }
        self
    }

    /// How many of the scene's objects the mask picked (0 until the layer has played a
    /// frame).
    #[inline]
    pub fn mask_size(&self) -> usize {
        self.picked
    }

    /// Whether the mask picked object number `object` (file order, as
    /// [`AnimationPlayer::entity`] counts).
    #[inline]
    pub fn masks(&self, object: usize) -> bool {
        self.bits
            .get(object / 32)
            .is_some_and(|word| word & (1 << (object % 32)) != 0)
    }

    /// Holds the weight at `weight` (0..1), ending any fade.
    #[inline]
    pub fn hold(&mut self, weight: f32) -> &mut Self {
        self.weight = weight.clamp(0.0, 1.0);
        self.weight_fade = None;
        self
    }

    /// Eases the weight to `weight` (0..1) over `seconds`, along [`Layer::ease`].
    /// Asking again for the weight it is already going to changes nothing.
    #[inline]
    pub fn fade_to(&mut self, weight: f32, seconds: f32) -> &mut Self {
        let weight = weight.clamp(0.0, 1.0);
        let going = self.weight_fade.map_or(self.weight, |fade| fade.to);
        if going != weight {
            self.weight_fade = Some(Fade {
                from: self.weight,
                to: weight,
                time: 0.0,
                length: seconds.max(1e-3),
            });
        }
        self
    }

    /// Eases the speed to `speed` over `seconds`, along [`Layer::ease`].
    #[inline]
    pub fn speed_to(&mut self, speed: f32, seconds: f32) -> &mut Self {
        let going = self.speed_fade.map_or(self.speed, |fade| fade.to);
        if going != speed {
            self.speed_fade = Some(Fade {
                from: self.speed,
                to: speed,
                time: 0.0,
                length: seconds.max(1e-3),
            });
        }
        self
    }

    /// Whether the weight is being eased.
    #[inline]
    pub fn fading(&self) -> bool {
        self.weight_fade.is_some()
    }

    /// Sets how the layer goes over what is under it.
    #[inline]
    pub fn with_mode(&mut self, mode: LayerMode) -> &mut Self {
        self.mode = mode;
        self
    }

    /// The layer posed bones last frame and does not this frame (or will pose others):
    /// marks the bones of its mask that nothing under it moves as moved, so that the
    /// pose under it (`poses`: for such a bone, how it stands in the file) is written
    /// to them this once. Without this they would keep the layer's last pose, since
    /// only bones that something moves are written. A layer that stays out costs
    /// nothing: this runs in the one frame after it last showed.
    #[inline]
    fn leave(&mut self, poses: &mut [(Transform, u8)]) {
        if !self.shown {
            return;
        }
        self.shown = false;
        for (i, (_, moved)) in poses.iter_mut().enumerate() {
            if *moved == 0 && self.masks(i) {
                *moved = 4;
            }
        }
    }

    /// Moves the layer on by `seconds`.
    #[inline]
    fn move_on(&mut self, seconds: f32, length: f32, leader: Option<(f32, f32)>) {
        if let Some(fade) = &mut self.weight_fade {
            let (weight, over) = fade.step(seconds, self.ease);
            self.weight = weight;
            if over {
                self.weight_fade = None;
            }
        }
        if let Some(fade) = &mut self.speed_fade {
            let (speed, over) = fade.step(seconds, self.ease);
            self.speed = speed;
            if over {
                self.speed_fade = None;
            }
        }
        self.time = match leader {
            Some((time, of)) if self.in_step && of > 0.0 => time / of * length,
            _ => advance(self.time, seconds * self.speed, length, self.repeat),
        };
    }
}

/// Animations over the one the [`AnimationPlayer`] on the same entity plays, each on
/// part of the body. Put it on the entity with the player (the root a scene was spawned
/// under); an [`AnimationBlend`] beside it keeps working, under the layers.
///
/// ```ignore
/// const UPPER: usize = 0;          // the game numbers its layers: 0..MAX_LAYERS
/// commands.entity(hero).insert(AnimationLayers::new());
/// // later, every frame if you like:
/// layers.layer(UPPER, aim, weight, BoneMask::from_bone("spine_02"));
/// // or eased in once:
/// layers.layer(UPPER, aim, 0.0, BoneMask::from_bone("spine_02")).fade_to(1.0, 0.2);
/// // an additive layer: a breath on top of whatever plays
/// layers.layer(1, breathe, 1.0, BoneMask::all()).with_mode(LayerMode::Additive);
/// ```
///
/// A layer with weight 0, or no animation, leaves the base exactly as it is. Only the
/// bones that the base or a layer moves are touched, and a bone's `Transform` is only
/// written when it changes. Layers send no [`AnimationEvent`](crate::AnimationEvent)s;
/// the player's (and the blend's) still do.
#[derive(Component, Debug, Default)]
#[component(on_add = enlist_layers, on_remove = release_layers)]
pub struct AnimationLayers {
    layers: Vec<Layer>,
    /// The frame's pose of every object, and who moves it (kept to reuse the memory).
    poses: Vec<(Transform, u8)>,
    /// A layer's own pose of every object, and whether its animation moves it.
    own: Vec<(Transform, bool)>,
}

impl AnimationLayers {
    /// No layers yet.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The layer in `slot` (`0..MAX_LAYERS`), made if it is not there yet: plays
    /// `animation` (from its beginning if it was not playing it), on the bones of
    /// `mask`, held at `weight`. Every part changes only if it differs, so this can be
    /// called every frame. Panics if `slot` is not below [`MAX_LAYERS`].
    #[inline]
    pub fn layer(
        &mut self,
        slot: usize,
        animation: usize,
        weight: f32,
        mask: BoneMask,
    ) -> &mut Layer {
        let layer = self.slot(slot);
        layer.play(animation).mask(mask).hold(weight);
        layer
    }

    /// The layer in `slot`, made (empty: no animation, weight 0) if it is not there
    /// yet. Panics if `slot` is not below [`MAX_LAYERS`].
    #[inline]
    pub fn slot(&mut self, slot: usize) -> &mut Layer {
        assert!(slot < MAX_LAYERS, "layer slot {slot} is past MAX_LAYERS");
        while self.layers.len() <= slot {
            self.layers.push(Layer::default());
        }
        &mut self.layers[slot]
    }

    /// The layer in `slot`, if it has been made.
    #[inline]
    pub fn get(&self, slot: usize) -> Option<&Layer> {
        self.layers.get(slot)
    }

    /// The same, to change.
    #[inline]
    pub fn get_mut(&mut self, slot: usize) -> Option<&mut Layer> {
        self.layers.get_mut(slot)
    }

    /// Stops every layer: the base alone.
    #[inline]
    pub fn stop_all(&mut self) {
        for layer in &mut self.layers {
            layer.stop();
        }
    }
}

#[inline]
fn enlist_layers(mut world: DeferredWorld, context: HookContext) {
    // From now on this job moves the entity's player (and its blend).
    if let Some(mut player) = world.get_mut::<AnimationPlayer>(context.entity) {
        player.driven = LAYERS;
    }
    jobs::enlist::<AnimationLayers>(&mut world, run_layers);
}

#[inline]
fn release_layers(mut world: DeferredWorld, context: HookContext) {
    let blended = world.get::<AnimationBlend>(context.entity).is_some();
    let Some(mut player) = world.get_mut::<AnimationPlayer>(context.entity) else {
        return;
    };
    player.driven = if blended { BLEND } else { FREE };
    // The bones that only the layers moved go back to how they stand in the file, as
    // they do when one layer goes out ([`Layer::leave`]): nothing else will write them
    // again, and they would keep the last layered pose. The bones the base moves too
    // are posed by the player from the next frame on.
    let scene = player.scene;
    let mut object = 0;
    loop {
        let moved = world
            .get::<AnimationLayers>(context.entity)
            .and_then(|layers| layers.poses.get(object))
            .map(|pose| pose.1);
        let Some(moved) = moved else {
            break;
        };
        if moved == 4
            && let Some(bone) = world
                .get::<AnimationPlayer>(context.entity)
                .and_then(|player| player.entities.get(object).copied())
            && let Some(rest) = world
                .get_resource::<Scenes>()
                .and_then(|scenes| scenes.objects_of(scene).get(object))
                .map(|object| object.transform)
            && let Some(mut transform) = world.get_mut::<Transform>(bone)
            && *transform != rest
        {
            *transform = rest;
        }
        object += 1;
    }
}

type LayerState = SystemState<(
    Res<'static, Scenes>,
    Query<
        'static,
        'static,
        (
            &'static mut AnimationPlayer,
            Option<&'static mut AnimationBlend>,
            &'static mut AnimationLayers,
        ),
    >,
    Query<'static, 'static, &'static mut Transform>,
)>;

/// Moves and poses every player that has [`AnimationLayers`].
#[inline]
fn run_layers(world: &mut World, state: &mut State, delta: Duration) {
    let state = state.get_or_insert_with(|| Box::new(LayerState::new(world)));
    let Some(state) = state.downcast_mut::<LayerState>() else {
        return;
    };
    let seconds = delta.as_secs_f32();
    let Ok((scenes, mut players, mut transforms)) = state.get_mut(world) else {
        return;
    };
    for (mut player, blend, mut layers) in &mut players {
        // (A player spawned after the layers were added.)
        if player.driven != LAYERS {
            player.driven = LAYERS;
        }
        let player = &mut *player;
        let mut blend = blend.map(Mut::into_inner);
        let layers = &mut *layers;
        let clips = scenes.clips_of(player.scene);
        let objects = scenes.objects_of(player.scene);
        let stamp = move_on(player, blend.as_deref_mut(), clips, seconds);
        if player.fresh {
            player.fresh = false;
            for (object, &entity) in objects.iter().zip(&player.entities) {
                if let Ok(mut transform) = transforms.get_mut(entity) {
                    *transform = object.transform;
                }
            }
        }
        let leader = player
            .animation
            .and_then(|index| clips.get(index))
            .map(|clip| (player.time, clip.length));
        for layer in &mut layers.layers {
            if let Some(clip) = layer.animation.and_then(|index| clips.get(index)) {
                layer.move_on(seconds, clip.length, leader);
            }
        }
        pose_base(
            player,
            blend.as_deref_mut(),
            clips,
            objects,
            &mut layers.poses,
        );
        let (poses, own) = (&mut layers.poses, &mut layers.own);
        for layer in &mut layers.layers {
            let weight = layer.weight;
            let clip = layer
                .animation
                .and_then(|index| clips.get(index))
                .filter(|_| weight > 0.0);
            let Some(clip) = clip else {
                // Out: what it alone moved goes back, in the frame it went.
                layer.leave(poses);
                continue;
            };
            if layer.resolved != Some(player.scene) {
                // (Another mask: the bones of the old one first.)
                layer.leave(poses);
                layer.mask.resolve(objects, &mut layer.bits);
                layer.picked = layer.bits.iter().map(|w| w.count_ones() as usize).sum();
                layer.resolved = Some(player.scene);
            }
            if layer.picked == 0 {
                continue;
            }
            // The layer's own pose of the masked objects, over the rest pose.
            own.clear();
            own.extend(objects.iter().map(|object| (object.transform, false)));
            let bits = &layer.bits;
            clip.pose(layer.time, |object, value| {
                if bits[object / 32] & (1 << (object % 32)) != 0
                    && let Some(pose) = own.get_mut(object)
                {
                    value.apply(&mut pose.0);
                    pose.1 = true;
                }
            });
            for (i, ((base, moved), (mine, by_layer))) in
                poses.iter_mut().zip(own.iter()).enumerate()
            {
                if bits[i / 32] & (1 << (i % 32)) == 0 {
                    continue;
                }
                match layer.mode {
                    LayerMode::Override => {
                        if *moved == 0 && !by_layer {
                            continue;
                        }
                        *base = if weight >= 1.0 {
                            *mine
                        } else {
                            mix(base, mine, weight)
                        };
                    }
                    LayerMode::Additive => {
                        if !by_layer {
                            continue;
                        }
                        *base = add(base, &objects[i].transform, mine, weight);
                    }
                }
                *moved |= 4;
            }
            layer.shown = true;
        }
        // Only what the base or a layer moves is touched: the rest is the game's.
        for ((now, moved), &entity) in layers.poses.iter().zip(&player.entities) {
            if *moved == 0 {
                continue;
            }
            if let Ok(mut transform) = transforms.get_mut(entity)
                && *transform != *now
            {
                *transform = *now;
            }
        }
        if let Some(blend) = blend {
            let mixing = blend.animation().is_some_and(|index| index < clips.len());
            arrive(player, blend, stamp, mixing);
        }
    }
}

/// `base` with what `pose` changes from `rest` added, times `weight`: the turn after
/// the base's own, the move and the scale on top of the base's.
#[inline]
fn add(base: &Transform, rest: &Transform, pose: &Transform, weight: f32) -> Transform {
    let mut turn = rest.rotation.inverse() * pose.rotation;
    if turn.w < 0.0 {
        turn = -turn;
    }
    let turn = if weight >= 1.0 {
        turn
    } else {
        (Quat::IDENTITY + (turn - Quat::IDENTITY) * weight).normalize()
    };
    let grow = pose.scale / rest.scale.max(Vec3::splat(1e-6));
    Transform {
        translation: base.translation + (pose.translation - rest.translation) * weight,
        rotation: (base.rotation * turn).normalize(),
        scale: base.scale * (Vec3::ONE + (grow - Vec3::ONE) * weight),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    fn objects(list: &[(&str, Option<usize>)]) -> Vec<Object> {
        list.iter()
            .map(|&(name, parent)| Object::for_test(String::from(name), parent))
            .collect()
    }

    fn picked(mask: BoneMask, objects: &[Object]) -> Vec<usize> {
        let mut bits = Vec::new();
        mask.resolve(objects, &mut bits);
        (0..objects.len())
            .filter(|&i| bits[i / 32] & (1 << (i % 32)) != 0)
            .collect()
    }

    #[test]
    fn a_mask_picks_a_bone_and_what_is_under_it() {
        // Root ─ Hips ─ Spine ─ Head
        //             │       └ Arm ─ Hand
        //             └ Leg
        let o = objects(&[
            ("Root", None),
            ("Hips", Some(0)),
            ("Spine", Some(1)),
            ("Head", Some(2)),
            ("Arm", Some(2)),
            ("Hand", Some(4)),
            ("Leg", Some(1)),
        ]);
        assert_eq!(picked(BoneMask::from_bone("Spine"), &o), [2, 3, 4, 5]);
        assert_eq!(
            picked(BoneMask::from_bone("Spine").except_below("Arm"), &o),
            [2, 3]
        );
        assert_eq!(picked(BoneMask::bones(&["Arm", "Leg"]), &o), [4, 6]);
        assert_eq!(
            picked(BoneMask::bones(&["Leg"]).and_bone("Spine"), &o),
            [2, 6]
        );
        assert_eq!(picked(BoneMask::all().except_below("Hips"), &o), [0]);
        assert_eq!(picked(BoneMask::from_bone("Tail"), &o), []);
        assert_eq!(picked(BoneMask::none(), &o), []);
    }

    #[test]
    fn a_mask_over_more_than_32_objects() {
        let mut list: Vec<(String, Option<usize>)> = Vec::new();
        list.push((String::from("Root"), None));
        for i in 1..70 {
            list.push((alloc::format!("B{i}"), Some(i - 1)));
        }
        let o: Vec<Object> = list
            .into_iter()
            .map(|(name, parent)| Object::for_test(name, parent))
            .collect();
        assert_eq!(
            picked(BoneMask::from_bone("B40"), &o),
            (40..70).collect::<Vec<_>>()
        );
    }

    #[test]
    fn an_additive_layer_adds_its_change_from_rest() {
        let rest = Transform::from_xyz(0.0, 1.0, 0.0).with_rotation(Quat::from_rotation_x(0.3));
        let base = Transform::from_xyz(2.0, 1.0, 0.0).with_rotation(Quat::from_rotation_y(0.5));
        // The layer's pose: 0.2 rad more about x, 0.5 m higher.
        let pose = Transform::from_xyz(0.0, 1.5, 0.0).with_rotation(Quat::from_rotation_x(0.5));
        let full = add(&base, &rest, &pose, 1.0);
        assert!((full.translation - Vec3::new(2.0, 1.5, 0.0)).length() < 1e-5);
        let want = Quat::from_rotation_y(0.5) * Quat::from_rotation_x(0.2);
        assert!(full.rotation.angle_between(want) < 1e-4);
        // At weight 0 the base exactly; the rest pose itself adds nothing.
        let none = add(&base, &rest, &pose, 0.0);
        assert!(none.rotation.angle_between(base.rotation) < 1e-5);
        assert_eq!(none.translation, base.translation);
        let same = add(&base, &rest, &rest, 1.0);
        assert!(same.rotation.angle_between(base.rotation) < 1e-5);
        assert_eq!(same.scale, base.scale);
    }

    #[test]
    fn removing_the_layers_puts_back_the_bones_they_alone_moved() {
        use crate::scene::{FREE, LAYERS};
        let mut world = World::new();
        let mut scenes = Scenes::default();
        let scene = scenes.add_objects_for_test(
            ["Hips", "Arm", "Torso"]
                .map(|name| Object::for_test(name.into(), None))
                .into(),
        );
        world.insert_resource(scenes);
        // Three bones, each somewhere a layered pose left it.
        let posed = Transform::from_xyz(5.0, 0.0, 0.0);
        let bones: Vec<Entity> = (0..3).map(|_| world.spawn(posed).id()).collect();
        let figure = world
            .spawn((
                AnimationPlayer {
                    scene,
                    entities: bones.clone(),
                    animation: None,
                    time: 0.0,
                    speed: 1.0,
                    repeat: true,
                    fresh: false,
                    span: Default::default(),
                    driven: FREE,
                },
                AnimationLayers {
                    // Last frame: the base alone moved the hips, a layer alone the
                    // arm, both the torso.
                    poses: alloc::vec![(posed, 1), (posed, 4), (posed, 5)],
                    ..AnimationLayers::default()
                },
            ))
            .id();
        assert_eq!(world.get::<AnimationPlayer>(figure).unwrap().driven, LAYERS);
        world.entity_mut(figure).remove::<AnimationLayers>();
        let at = |bone: usize| *world.get::<Transform>(bones[bone]).unwrap();
        // The arm is back as it stands in the file; the player poses the other two.
        assert_eq!(at(1), Transform::IDENTITY);
        assert_eq!((at(0), at(2)), (posed, posed));
        assert_eq!(world.get::<AnimationPlayer>(figure).unwrap().driven, FREE);
    }

    #[test]
    fn a_layer_that_goes_out_puts_back_the_bones_it_alone_moved() {
        // Four bones; the mask picks 1, 2 and 3; the base moves 0 and 1.
        let mut layer = Layer {
            bits: alloc::vec![0b1110],
            picked: 3,
            ..Layer::default()
        };
        let rest = Transform::from_xyz(1.0, 2.0, 3.0);
        let poses = || alloc::vec![(rest, 1), (rest, 1), (rest, 0), (rest, 0)];
        // It never showed: nothing to put back.
        let mut now = poses();
        layer.leave(&mut now);
        assert_eq!(
            now.iter().map(|pose| pose.1).collect::<Vec<_>>(),
            [1, 1, 0, 0]
        );
        // It showed last frame: the masked bones the base does not move are marked,
        // to be written as they stand in the file; the rest are as they were.
        layer.shown = true;
        let mut now = poses();
        layer.leave(&mut now);
        assert_eq!(
            now.iter().map(|pose| pose.1).collect::<Vec<_>>(),
            [1, 1, 4, 4]
        );
        assert!(now.iter().all(|pose| pose.0 == rest));
        // Once only.
        assert!(!layer.shown);
        let mut now = poses();
        layer.leave(&mut now);
        assert_eq!(
            now.iter().map(|pose| pose.1).collect::<Vec<_>>(),
            [1, 1, 0, 0]
        );
    }

    #[test]
    fn fades_end_on_their_value() {
        let mut layer = Layer::default();
        layer.fade_to(1.0, 0.5);
        assert!(layer.fading());
        layer.move_on(0.25, 1.0, None);
        assert!((layer.weight - 0.5).abs() < 1e-5, "{}", layer.weight); // smooth step at half
        layer.move_on(0.3, 1.0, None);
        assert_eq!(layer.weight, 1.0);
        assert!(!layer.fading());
        layer.speed_to(2.0, 1.0);
        layer.move_on(2.0, 1.0, None);
        assert_eq!(layer.speed, 2.0);
    }
}
