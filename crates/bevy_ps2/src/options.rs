//! What a game decides about the screen before it opens: the TV standard, what the
//! game's clock follows, and the shape of the picture.
//!
//! A game that decides nothing gets what it always got: the console's own TV standard,
//! a clock that tells real time, and a 4:3 picture.
use bevy_ecs::prelude::*;
use core::time::Duration;
use ps2_gs::Region;

/// The display options a game chooses. Insert it **before** [`Ps2Plugin`](crate::Ps2Plugin)
/// is added, because the plugin opens the screen:
///
/// ```ignore
/// App::new()
///     .insert_resource(DisplaySettings {
///         clock: Clock::Frame,
///         aspect: Aspect::Wide,
///         ..Default::default()
///     })
///     .add_plugins(Ps2Plugin)
/// ```
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DisplaySettings {
    /// The TV standard: `None` is the console's own (on a PC and the web: PAL, or what
    /// `PS2_REGION` says), `Some` puts out that one whatever the console is.
    pub region: Option<Region>,
    /// What the game's `Time` follows.
    pub clock: Clock,
    /// The shape of the TV the picture is drawn for. This one can also be changed
    /// later, with [`Display::set_aspect`](crate::Display::set_aspect).
    pub aspect: Aspect,
}

/// What Bevy's `Time` follows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Clock {
    /// Real time: on a console the CPU's cycle counter, so a frame that came late counts
    /// for as long as it took. The default.
    #[default]
    Real,
    /// The TV's frames: every update moves `Time` by exactly one frame, 1/50 s on a PAL
    /// screen and 1/60 s on an NTSC one, and `FixedUpdate` runs once per update. The same
    /// run then gives the same numbers every time, on every platform. A frame that comes
    /// late slows the game down instead of making it jump.
    Frame,
}

/// The shape of the TV the picture is drawn for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Aspect {
    /// 4:3. The default.
    #[default]
    Standard,
    /// 16:9. The picture has the same pixels; the TV, set to wide, stretches them
    /// sideways, and the 3D camera sees a third more to the left and right to make up
    /// for it. 2D things are not changed: see [`Aspect::squeeze`].
    Wide,
}

impl Aspect {
    /// Width over height of the TV's picture: 4/3 or 16/9.
    pub const fn ratio(self) -> f32 {
        match self {
            Aspect::Standard => 4.0 / 3.0,
            Aspect::Wide => 16.0 / 9.0,
        }
    }

    /// What to multiply the width of a 2D thing by for it to look as wide on this
    /// screen as it does on a 4:3 one: 1, or 0.75 on a wide screen, where the TV makes
    /// every pixel a third wider.
    pub const fn squeeze(self) -> f32 {
        match self {
            Aspect::Standard => 1.0,
            Aspect::Wide => 0.75,
        }
    }
}

/// The length of one TV frame, the step of [`Clock::Frame`]: 20 ms at 50 Hz, a sixtieth
/// of a second (to the nanosecond below) at 60 Hz.
pub(crate) fn frame_period(region: Region) -> Duration {
    Duration::from_nanos(1_000_000_000 / region.hz() as u64)
}

/// What [`DisplaySettings`] said when the screen was opened, to notice one that comes
/// too late.
#[derive(Resource)]
pub(crate) struct Asked(pub Option<DisplaySettings>);

/// PC: the same choices from the environment, for trying a game another way without
/// changing it. `PS2_CLOCK=frame` or `real`, `PS2_ASPECT=wide` or `standard`; they win
/// over what the game asked for. (The TV standard has `PS2_REGION`, which only decides
/// when the game leaves the choice open.)
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
pub(crate) fn from_environment(mut settings: DisplaySettings) -> DisplaySettings {
    let var = |name: &str| std::env::var(name).ok().map(|value| value.to_lowercase());
    match var("PS2_CLOCK").as_deref() {
        Some("frame") => settings.clock = Clock::Frame,
        Some("real") => settings.clock = Clock::Real,
        Some(other) => ps2_rt::println!("PS2_CLOCK={other} is neither frame nor real: ignored"),
        None => {}
    }
    match var("PS2_ASPECT").as_deref() {
        Some("wide") => settings.aspect = Aspect::Wide,
        Some("standard") => settings.aspect = Aspect::Standard,
        Some(other) => {
            ps2_rt::println!("PS2_ASPECT={other} is neither wide nor standard: ignored")
        }
        None => {}
    }
    settings
}

/// Makes Bevy's clock step by one TV frame per update ([`Clock::Frame`]). Bevy has the
/// means itself: `TimeUpdateStrategy::ManualDuration`. `Time<Real>` then steps the same
/// way, `Time<Virtual>` follows it (so pausing and `set_relative_speed` still work), and
/// with a fixed step as long as a frame `FixedUpdate` runs exactly once per update.
pub(crate) fn use_frame_clock(app: &mut bevy_app::App, region: Region) {
    let period = frame_period(region);
    app.insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(period))
        .insert_resource(bevy_time::Time::<bevy_time::Fixed>::from_duration(period));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_app::{App, FixedUpdate, Update};
    use bevy_time::{Fixed, Time, TimePlugin, TimeUpdateStrategy};

    #[test]
    fn a_frame_is_a_fiftieth_or_a_sixtieth() {
        assert_eq!(frame_period(Region::Pal), Duration::from_millis(20));
        assert_eq!(frame_period(Region::Ntsc), Duration::from_nanos(16_666_666));
        // Fifty and sixty of them are a second, to within a millionth.
        let second = |region: Region| frame_period(region).as_secs_f32() * region.hz() as f32;
        assert!((second(Region::Pal) - 1.0).abs() < 1e-6);
        assert!((second(Region::Ntsc) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_wide_screen_is_a_third_wider() {
        assert!((Aspect::Wide.ratio() / Aspect::Standard.ratio() - 4.0 / 3.0).abs() < 1e-6);
        assert!((Aspect::Wide.ratio() * Aspect::Wide.squeeze() - 4.0 / 3.0).abs() < 1e-6);
        assert_eq!(Aspect::Standard.squeeze(), 1.0);
    }

    #[derive(Resource, Default)]
    struct Seen {
        deltas: alloc::vec::Vec<f32>,
        fixed_steps: u32,
        travelled: f32,
    }

    /// An app with the frame clock of a region, run for `frames` updates.
    fn run(region: Region, frames: u32) -> Seen {
        let mut app = App::new();
        app.add_plugins(TimePlugin).init_resource::<Seen>();
        use_frame_clock(&mut app, region);
        app.add_systems(Update, |time: Res<Time>, mut seen: ResMut<Seen>| {
            seen.deltas.push(time.delta_secs());
            // Something that moves 100 units a second.
            seen.travelled += 100.0 * time.delta_secs();
        })
        .add_systems(FixedUpdate, |mut seen: ResMut<Seen>| seen.fixed_steps += 1);
        for _ in 0..frames {
            app.update();
        }
        app.world_mut().remove_resource::<Seen>().unwrap()
    }

    #[test]
    fn the_frame_clock_steps_one_frame_per_update() {
        let pal = run(Region::Pal, 51);
        // Nothing has passed in the first update; after it, every step is one frame.
        assert_eq!(pal.deltas[0], 0.0);
        assert!(pal.deltas[1..].iter().all(|delta| *delta == 0.02));
        // One fixed step for each frame that passed.
        assert_eq!(pal.fixed_steps, 50);
        let ntsc = run(Region::Ntsc, 61);
        assert!(
            ntsc.deltas[1..]
                .iter()
                .all(|delta| *delta == ntsc.deltas[1])
        );
        assert!((ntsc.deltas[1] - 1.0 / 60.0).abs() < 1e-7);
        assert_eq!(ntsc.fixed_steps, 60);
    }

    #[test]
    fn a_second_is_as_long_at_50_as_at_60() {
        // 50 PAL frames and 60 NTSC frames: the same second, the same distance.
        let (pal, ntsc) = (run(Region::Pal, 51), run(Region::Ntsc, 61));
        assert!((pal.travelled - 100.0).abs() < 1e-3, "{}", pal.travelled);
        assert!((ntsc.travelled - 100.0).abs() < 1e-3, "{}", ntsc.travelled);
    }

    #[test]
    fn two_runs_are_the_same_to_the_bit() {
        let (one, two) = (run(Region::Ntsc, 200), run(Region::Ntsc, 200));
        assert_eq!(one.travelled.to_bits(), two.travelled.to_bits());
        assert_eq!(one.deltas, two.deltas);
    }

    #[test]
    fn the_fixed_step_is_the_frame() {
        let mut app = App::new();
        app.add_plugins(TimePlugin);
        use_frame_clock(&mut app, Region::Ntsc);
        assert_eq!(
            app.world().resource::<Time<Fixed>>().timestep(),
            frame_period(Region::Ntsc)
        );
        assert!(matches!(
            app.world().resource::<TimeUpdateStrategy>(),
            TimeUpdateStrategy::ManualDuration(step) if *step == frame_period(Region::Ntsc)
        ));
    }
}
