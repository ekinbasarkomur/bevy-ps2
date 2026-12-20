//! Point lights for moving things: a lantern, a torch, a fire.
//!
//! The vector unit's lit program knows three lights that shine from a direction, and
//! light from all around. It has no light at a place, and gets none here. Instead each
//! lit mesh is given its own set of those same inputs for the frame: the point lights
//! near it are folded into one light that shines from their side, with whatever does
//! not come from one side added to the light from all around. One light value per mesh,
//! not per corner: right for a crate or a character, wrong for a wall.
use super::{direct, lights_in_model};
use crate::Color;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Mat3, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::vu1::Lights;

/// A light at a place, that shines in all directions and fades with distance: a
/// lantern, a torch, a fire. It is at its entity's `Transform`; make it the child of
/// what carries it.
///
/// It lights the meshes that [`Sun`](super::Sun)s light: those not baked, once the
/// [`Ambient`](super::Ambient) resource exists. Each such mesh takes ONE amount of
/// light from it, worked out at the mesh's middle, so the whole mesh brightens and dims
/// together and is lit from the lantern's side. That reads well on things much smaller
/// than the light's range and is wrong on big ones: keep lit meshes within about a
/// third of `range` across, and bake a lantern's pool of light into the level itself.
///
/// All point lights near a mesh share one of the three directional lights. With three
/// [`Sun`](super::Sun)s there is none to spare and point lights only add light from all
/// around: use two suns at most where point lights matter.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Transform)]
#[component(on_add = enlist)]
pub struct PointLight {
    /// The light's colour.
    pub color: Color,
    /// How strong it is right at the light: 1 shows a surface that faces it in its
    /// full colour. May be more.
    pub brightness: f32,
    /// The distance in metres at which it has faded to nothing. A mesh at half this
    /// distance gets a quarter of the light.
    pub range: f32,
}

impl PointLight {
    /// A light of this colour at brightness 1 that reaches `range` metres.
    pub fn new(color: Color, range: f32) -> Self {
        PointLight {
            color,
            brightness: 1.0,
            range,
        }
    }
}

/// A [`PointLight`] of this frame, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lamp {
    at: Vec3,
    /// Red, green and blue as multipliers, at the light itself.
    color: [f32; 3],
    range: f32,
}

/// The first point light of a game puts [`list`] on the plugin's list of late jobs
/// (see [`crate::jobs`]): a game without one has none of this file's code.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<PointLight>(&mut world, list);
}

/// The point lights' job: lists them for the renderer, once each has its place in the
/// world. Only meshes under coloured lights take them: without an
/// [`Ambient`](super::Ambient) the list stays empty.
fn list(world: &mut World, state: &mut crate::jobs::State, _: core::time::Duration) {
    let coloured = world.contains_resource::<super::Ambient>();
    let Some(extra) = crate::render::extra(world) else {
        return;
    };
    extra.lights_for = Some(lights_for);
    let mut lamps = core::mem::take(&mut extra.lamps);
    lamps.clear();
    if coloured {
        type Lit<'w, 's> = Query<'w, 's, (&'static PointLight, &'static GlobalTransform)>;
        crate::jobs::with::<Lit>(world, state, |lights| {
            collect(
                &mut lamps,
                lights.iter().map(|(light, at)| (*light, at.translation())),
            );
        });
    }
    if let Some(extra) = crate::render::extra(world) {
        extra.lamps = lamps;
    }
}

/// Lists the frame's point lights; the ones that give no light are left out.
pub(crate) fn collect(lamps: &mut Vec<Lamp>, lights: impl Iterator<Item = (PointLight, Vec3)>) {
    lamps.clear();
    for (light, at) in lights {
        if light.range > 0.0 && light.brightness > 0.0 {
            let unit = |v: u8| v as f32 / 255.0 * light.brightness;
            lamps.push(Lamp {
                at,
                color: [
                    unit(light.color.0),
                    unit(light.color.1),
                    unit(light.color.2),
                ],
                range: light.range,
            });
        }
    }
}

/// How much of a light that does not come from one side arrives as light from all
/// around. (A light from one side lights half of a thing; spread all around it would
/// light all of it, so it is spread at half strength.)
const AROUND: f32 = 0.5;

/// How much of a point light is left at `distance`: all of it at the light, none at
/// `range`, falling off quickly at first (a quarter is left half-way).
pub(crate) fn falloff(distance: f32, range: f32) -> f32 {
    let left = (1.0 - distance / range.max(1e-6)).clamp(0.0, 1.0);
    left * left
}

/// The world's lights as a mesh with its middle at `middle` and a ball of `radius`
/// around it gets them: `lights` with the point lights in reach folded in.
///
/// Every lamp in reach gives its colour times its [`falloff`]. The lamps together
/// become one light from a direction: from where they are, weighed by how bright each
/// is. What they give from opposite sides cancels out of that light and is added to
/// the light from all around instead, at half strength; so is the light of a lamp
/// inside the mesh's own ball, the more the nearer it is to the middle (there is no
/// "side" a light in the middle shines from). The one light goes into a directional
/// light that no sun uses; with all three in use it goes all around as well.
///
/// Nothing jumps as lights and meshes move: no light takes another's place, and each
/// share above changes smoothly.
pub(crate) fn fold(lights: &Lights, lamps: &[Lamp], middle: Vec3, radius: f32) -> Lights {
    // The light from one side, summed: its colour, and its direction weighed by
    // brightness (with the sum of the weights, to see how much cancelled).
    let (mut side, mut towards, mut weight) = ([0.0f32; 3], Vec3::ZERO, 0.0f32);
    // The light from all around.
    let mut around = [0.0f32; 3];
    for lamp in lamps {
        let to = lamp.at - middle;
        let distance_squared = to.length_squared();
        if distance_squared >= lamp.range * lamp.range {
            continue;
        }
        let distance = ps2_rt::float::sqrt(distance_squared);
        let left = falloff(distance, lamp.range);
        // Inside the mesh's ball the light has less and less of a side.
        let sided = (distance / radius.max(1e-3)).min(1.0);
        let power = lamp.color[0].max(lamp.color[1]).max(lamp.color[2]) * left * sided;
        if distance > 1e-6 {
            towards += to * (power / distance);
        }
        weight += power;
        for k in 0..3 {
            side[k] += lamp.color[k] * left * sided;
            around[k] += lamp.color[k] * left * (1.0 - sided);
        }
    }
    let mut lights = *lights;
    // How much of the sided light really comes from one side (1: all of it).
    let length = ps2_rt::float::sqrt(towards.length_squared());
    let together = if weight > 1e-6 { length / weight } else { 0.0 };
    let free = (0..3).find(|&i| lights.colors[i] == [0.0; 3]);
    let together = match free {
        Some(slot) if together > 1e-6 => {
            lights.towards[slot] = direct(towards).to_array();
            lights.colors[slot] = side.map(|v| v * together);
            together
        }
        // No directional light to spare (or nothing from a side): all of it goes around.
        _ => 0.0,
    };
    for k in 0..3 {
        let more = (around[k] + side[k] * (1.0 - together)) * AROUND;
        lights.sky[k] += more;
        lights.ground[k] += more;
    }
    lights
}

/// The lights as one mesh sees them, point lights folded in and all of it brought into
/// the mesh's own space. (Out of line: only meshes in a game with point lights come here.)
#[inline(never)]
pub(crate) fn lights_for(
    lights: &Lights,
    lamps: &[Lamp],
    middle: Vec3,
    radius: f32,
    back: Mat3,
) -> Lights {
    lights_in_model(&fold(lights, lamps, middle, radius), back)
}

#[cfg(test)]
mod tests {
    use super::super::{Ambient, Sun, coloured_lights, light_on};
    use super::*;

    fn near(a: [f32; 3], b: [f32; 3]) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-3)
    }

    /// The frame's lamps from (light, place) pairs.
    fn lamps(lights: &[(PointLight, Vec3)]) -> Vec<Lamp> {
        let mut lamps = Vec::new();
        collect(&mut lamps, lights.iter().copied());
        lamps
    }

    /// Dark surroundings with `suns` white suns shining straight down.
    fn world(suns: usize) -> Lights {
        coloured_lights(
            &Ambient::flat(Color(0, 0, 0)),
            (0..suns).map(|_| (Sun::new(Color(255, 255, 255)), Vec3::NEG_Y)),
        )
    }

    const WARM: Color = Color(255, 128, 0);

    #[test]
    fn light_falls_off_to_nothing_at_its_range() {
        assert_eq!(falloff(0.0, 8.0), 1.0);
        assert_eq!(falloff(4.0, 8.0), 0.25);
        assert_eq!(falloff(8.0, 8.0), 0.0);
        assert_eq!(falloff(20.0, 8.0), 0.0);
        assert!(falloff(2.0, 8.0) > falloff(3.0, 8.0));
    }

    #[test]
    fn a_lamp_lights_the_side_of_a_thing_that_faces_it() {
        // 4 m along +x from a small crate, range 8: a quarter of its light arrives.
        let lamps = lamps(&[(PointLight::new(WARM, 8.0), Vec3::new(4.0, 0.0, 0.0))]);
        let lit = fold(&world(0), &lamps, Vec3::ZERO, 0.5);
        assert!(near(
            light_on(&lit, Vec3::X),
            [0.25, 0.25 * 128.0 / 255.0, 0.0]
        ));
        assert!(near(light_on(&lit, Vec3::NEG_X), [0.0; 3]));
    }

    #[test]
    fn a_lamp_out_of_range_changes_nothing() {
        let lamps = lamps(&[(PointLight::new(WARM, 8.0), Vec3::new(9.0, 0.0, 0.0))]);
        assert_eq!(fold(&world(2), &lamps, Vec3::ZERO, 0.5), world(2));
        // Neither does one that is switched off.
        let off = PointLight {
            brightness: 0.0,
            ..PointLight::new(WARM, 8.0)
        };
        assert!(self::lamps(&[(off, Vec3::X)]).is_empty());
    }

    #[test]
    fn the_suns_keep_their_places() {
        let lamps = lamps(&[(PointLight::new(WARM, 8.0), Vec3::new(4.0, 0.0, 0.0))]);
        // Two suns: the lamp takes the third light.
        let two = world(2);
        let lit = fold(&two, &lamps, Vec3::ZERO, 0.5);
        assert_eq!(lit.colors[..2], two.colors[..2]);
        assert_eq!(lit.towards[..2], two.towards[..2]);
        assert!(near(lit.towards[2], [1.0, 0.0, 0.0]));
        assert_eq!((lit.sky, lit.ground), (two.sky, two.ground));
        // Three suns: none gives way, and the lamp's light comes from all around, at
        // half strength.
        let three = world(3);
        let lit = fold(&three, &lamps, Vec3::ZERO, 0.5);
        assert_eq!((lit.colors, lit.towards), (three.colors, three.towards));
        assert!(near(lit.sky, [0.125, 0.125 * 128.0 / 255.0, 0.0]));
        assert_eq!(lit.sky, lit.ground);
    }

    #[test]
    fn two_lamps_make_one_light_from_between_them() {
        let white = PointLight::new(Color(255, 255, 255), 8.0);
        // Equally far along +x and along +z.
        let lamps = lamps(&[
            (white, Vec3::new(4.0, 0.0, 0.0)),
            (white, Vec3::new(0.0, 0.0, 4.0)),
        ]);
        let lit = fold(&world(0), &lamps, Vec3::ZERO, 0.5);
        let d = core::f32::consts::FRAC_1_SQRT_2;
        assert!(near(lit.towards[0], [d, 0.0, d]));
        // A quarter of each arrives: half a light in all. The part that pulls the same
        // way (0.707 of it) shines from between them; the rest comes from all around.
        assert!(near(lit.colors[0], [0.5 * d; 3]));
        assert!(near(lit.sky, [0.5 * (1.0 - d) * AROUND; 3]));
        // Lamps on opposite sides cancel: no side at all, only light from all around.
        let opposite = self::lamps(&[
            (white, Vec3::new(4.0, 0.0, 0.0)),
            (white, Vec3::new(-4.0, 0.0, 0.0)),
        ]);
        let lit = fold(&world(0), &opposite, Vec3::ZERO, 0.5);
        assert_eq!(lit.colors, [[0.0; 3]; 3]);
        assert!(near(lit.sky, [0.5 * AROUND; 3]));
    }

    #[test]
    fn a_lamp_inside_a_thing_lights_it_from_all_around() {
        let white = PointLight::new(Color(255, 255, 255), 8.0);
        // In the very middle: nothing from a side.
        let lit = fold(&world(0), &lamps(&[(white, Vec3::ZERO)]), Vec3::ZERO, 1.0);
        assert_eq!(lit.colors, [[0.0; 3]; 3]);
        assert!(near(lit.sky, [AROUND; 3]));
        // Half-way to the ball's edge: half from its side, half from all around.
        let lamp = lamps(&[(white, Vec3::new(0.5, 0.0, 0.0))]);
        let lit = fold(&world(0), &lamp, Vec3::ZERO, 1.0);
        let left = falloff(0.5, 8.0);
        assert!(near(lit.colors[0], [left * 0.5; 3]));
        assert!(near(lit.sky, [left * 0.5 * AROUND; 3]));
    }

    #[test]
    fn nothing_jumps_as_a_lamp_passes_by() {
        // A lamp carried past a crate, through its ball and out of range on the far
        // side: the light on a face changes by small steps only.
        let white = PointLight::new(Color(255, 255, 255), 3.0);
        let mut last: Option<[f32; 3]> = None;
        for step in 0..=800 {
            let x = -4.0 + step as f32 * 0.01;
            let lamp = lamps(&[(white, Vec3::new(x, 0.2, 0.0))]);
            let lit = fold(&world(2), &lamp, Vec3::ZERO, 0.5);
            let now = light_on(&lit, Vec3::new(0.6, 0.0, 0.8));
            if let Some(last) = last {
                assert!((now[0] - last[0]).abs() < 0.05, "x = {x}: {last:?} {now:?}");
            }
            last = Some(now);
        }
    }

    #[test]
    fn the_folded_lights_follow_the_mesh_into_its_own_space() {
        let lamps = lamps(&[(PointLight::new(WARM, 8.0), Vec3::new(0.0, 0.0, -4.0))]);
        // A mesh turned a quarter turn about y: its +x is the world's −z.
        let turn = Mat3::from_rotation_y(core::f32::consts::FRAC_PI_2);
        let there = lights_for(&world(0), &lamps, Vec3::ZERO, 0.5, turn.inverse());
        assert!(near(there.towards[0], [1.0, 0.0, 0.0]));
    }
}
