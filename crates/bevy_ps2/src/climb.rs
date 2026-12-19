//! Climbing: a character hanging from a ledge by its hands, moving along it, reaching up
//! to the next one, pulling itself up and letting go.
//!
//! [`Climb`] is plain data with one method a game calls every frame while its character
//! climbs ([`Climb::update`]); nothing runs unless a game calls it. It starts from a
//! [`Grab`] that [`vault_check`](crate::vault_check) found, and reads the level's
//! [`Ledges`] and [`Collision`] as it goes.
//!
//! The body hangs from the hands on a [`Spring`]: the hands hold a point of the ledge, the
//! place the feet should be is worked out from it (an arm's length below, out from the
//! wall), and the body is pulled there by a critically damped spring. So when the hands
//! move (along the ledge, up to the next one, over the top) the body follows smoothly,
//! lagging a little, and never swings past where it should be. Each move of the body is
//! swept through the level (a capsule a little slimmer than the character), so it cannot
//! pass through a wall.
//!
//! What it decides, and what is the game's: the engine knows ledges, room and springs; the
//! game decides when to grab (✕ near a ledge), which way the stick means, the animation,
//! and what happens after [`ClimbState::Dropped`] or [`ClimbState::ClimbedUp`] (falling,
//! walking).
use crate::grab::{Climber, Grab, Ledges, fits, landing};
use crate::scene::Collision;
use crate::spring::Spring;
use bevy_ecs::component::Component;
use bevy_math::{Vec2, Vec3};

/// What a climbing character is doing, for the game to pick an animation by and to know
/// when the climb is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClimbState {
    /// Hanging still from the ledge.
    Hanging,
    /// Moving along the ledge, hand over hand (this frame).
    Shuffling,
    /// The hands have taken a ledge above; the body is on its way up to hang from it.
    ReachingUp,
    /// Climbing over the top onto the floor above.
    PullingUp,
    /// Over: standing on the floor above, at [`Climb::feet`]. The game walks again.
    ClimbedUp,
    /// Over: let go. The game makes it fall, from [`Climb::feet`] with
    /// [`Climb::velocity`].
    Dropped,
}

/// The controls for one frame of climbing ([`Climb::update`]), as the game reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClimbInput {
    /// −1 to 1: along the ledge, to the character's left (−) or right (+). With a camera
    /// behind the climber, the left stick's x.
    pub side: f32,
    /// −1 to 1: up (+) or down. With ✕, up reaches for a ledge above (with `side`, up
    /// and across).
    pub up: f32,
    /// ✕ pressed this frame: reach up (with `up`), or pull up onto the top.
    pub jump: bool,
    /// □ pressed this frame: let go.
    pub let_go: bool,
}

/// How a character climbs: its size and reach, and how quickly it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClimbRules {
    /// The character's size and reach (the same as for [`vault_check`](crate::vault_check)).
    /// `hands_up` is how far below the hands the feet hang.
    pub body: Climber,
    /// Metres a second along a ledge.
    pub shuffle_speed: f32,
    /// How far above the hands the next ledge may be, in metres (and at least 0.25 m
    /// above, or it is the same one).
    pub reach_up: f32,
    /// How far to the side a ledge above may be, in metres.
    pub reach_side: f32,
    /// How far back from the ledge held (into the wall) a ledge above may be set.
    pub reach_in: f32,
    /// Two ledge pieces whose ends are closer than this, facing the same way, are one
    /// ledge to move along (the converter cuts long ledges where its lookup squares meet).
    pub join: f32,
    /// Half the width between the hands.
    pub grip: f32,
    /// The body hanging from the hands.
    pub hang: Spring,
    /// The hands moving to a new hold.
    pub hands: Spring,
    /// The body climbing over the top.
    pub pull: Spring,
}

impl Default for ClimbRules {
    fn default() -> Self {
        ClimbRules {
            body: Climber::default(),
            shuffle_speed: 0.9,
            reach_up: 1.1,
            reach_side: 0.6,
            reach_in: 0.6,
            join: 0.3,
            grip: 0.2,
            hang: Spring::settling(0.45),
            hands: Spring::settling(0.15),
            pull: Spring::settling(0.35),
        }
    }
}

/// A character climbing: what it holds, where its body is, and what it is doing.
///
/// ```ignore
/// // ✕ pressed while walking, and a ledge to grab in front:
/// if let Some(LedgeMove::Grab(grab)) = vault_check(&collision, &ledges, feet, facing, &rules.body) {
///     player.climb = Climb::start(&grab, &collision, &ledges, feet, &rules);
/// }
/// // Every frame while climbing:
/// let state = climb.update(&collision, &ledges, input, &rules, time.delta_secs());
/// transform.translation = climb.feet();
/// ```
///
/// No allocation; a few lookups of ledges and capsule tests a frame while it moves.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    state: ClimbState,
    /// The ledge piece held ([`Ledges::get`]).
    ledge: usize,
    /// The point of the ledge held, midway between the hands.
    held: Vec3,
    /// Out of the wall at the hold, and along the ledge.
    normal: Vec3,
    along: Vec3,
    /// Where the feet are to hang from the hold.
    hang: Vec3,
    /// Where the feet stand after climbing up from the hold, if there is room.
    up_to: Option<Vec3>,
    /// Where the hands hold, left and right: on the ledge, `grip` either side of `held`
    /// (or at its end).
    grips: [Vec3; 2],
    /// The hands and the feet, each moving on its spring.
    hands: [Vec3; 2],
    hands_velocity: [Vec3; 2],
    feet: Vec3,
    velocity: Vec3,
    /// Pulling up: past the edge's height yet.
    over: bool,
}

impl Climb {
    /// Takes hold of the ledge of a [`Grab`], for a character whose feet are at `feet`.
    /// `None` if the grab's point is not on any of `ledges`, or there is no room to hang
    /// there.
    pub fn start(
        grab: &Grab,
        collision: &Collision,
        ledges: &Ledges,
        feet: Vec3,
        rules: &ClimbRules,
    ) -> Option<Climb> {
        let point = ledges.nearest(grab.hands, 0.02)?;
        let hang = hang_from(collision, point.point, point.normal, &rules.body)?;
        let mut climb = Climb {
            state: ClimbState::Hanging,
            ledge: point.ledge,
            held: point.point,
            normal: point.normal,
            along: point.along,
            hang,
            up_to: landing(collision, point.point, point.normal, &rules.body).map(|(to, _)| to),
            grips: [point.point; 2],
            hands: [point.point; 2],
            hands_velocity: [Vec3::ZERO; 2],
            feet,
            velocity: Vec3::ZERO,
            over: false,
        };
        // The hands go straight to the ledge; the body is pulled up from where it is.
        climb.grip(ledges, rules);
        climb.hands = climb.grips;
        Some(climb)
    }

    /// One frame of climbing: reads the controls, moves the hold, and moves the body on
    /// its spring. Returns the state, as [`state`](Self::state) will.
    pub fn update(
        &mut self,
        collision: &Collision,
        ledges: &Ledges,
        input: ClimbInput,
        rules: &ClimbRules,
        seconds: f32,
    ) -> ClimbState {
        match self.state {
            ClimbState::Dropped | ClimbState::ClimbedUp => return self.state,
            ClimbState::PullingUp => {
                self.pull_up(collision, rules, seconds);
                return self.state;
            }
            _ => {}
        }
        if input.let_go {
            self.state = ClimbState::Dropped;
            return self.state;
        }
        if self.state != ClimbState::ReachingUp {
            self.state = ClimbState::Hanging;
            if input.jump {
                if input.up > 0.5
                    && let Some(next) = self.above(collision, ledges, input.side, rules)
                {
                    *self = Climb {
                        state: ClimbState::ReachingUp,
                        ..next
                    };
                    self.grip(ledges, rules);
                } else if self.up_to.is_some() {
                    self.state = ClimbState::PullingUp;
                    self.over = false;
                    self.pull_up(collision, rules, seconds);
                    return self.state;
                }
            } else if input.side.abs() > 0.2
                && self.shuffle(collision, ledges, input.side, rules, seconds)
            {
                self.state = ClimbState::Shuffling;
                self.grip(ledges, rules);
            }
        }
        self.move_hands(rules, seconds);
        let to = self.spring_body(collision, rules.hang, self.hang, seconds, rules);
        if self.state == ClimbState::ReachingUp
            && (to - self.hang).length_squared() < 0.03 * 0.03
            && (0..2).all(|i| (self.hands[i] - self.grips[i]).length_squared() < 0.02 * 0.02)
        {
            self.state = ClimbState::Hanging;
        }
        self.state
    }

    /// What it is doing.
    pub fn state(&self) -> ClimbState {
        self.state
    }

    /// Where its feet are: put the character's `Transform` here.
    pub fn feet(&self) -> Vec3 {
        self.feet
    }

    /// How fast the body moves, in metres a second (for a fall after letting go).
    pub fn velocity(&self) -> Vec3 {
        self.velocity
    }

    /// The point of the ledge held, midway between the hands.
    pub fn held(&self) -> Vec3 {
        self.held
    }

    /// Where the feet are to hang from the hold: where the body's spring pulls it.
    pub fn hang(&self) -> Vec3 {
        self.hang
    }

    /// Where the hands are, left and right: the targets for the arms' IK. Each holds the
    /// ledge `grip` to its side of [`held`](Self::held) (no further than the ledge's
    /// end), and moves to a new hold on its spring.
    pub fn hands(&self) -> [Vec3; 2] {
        self.hands
    }

    /// Out of the wall at the hold (level, length 1): the character's back is this way.
    pub fn normal(&self) -> Vec3 {
        self.normal
    }

    /// The way the character faces: into the wall.
    pub fn facing(&self) -> Vec3 {
        -self.normal
    }

    /// The character's right along the ledge (level, length 1).
    pub fn right(&self) -> Vec3 {
        Vec3::Y.cross(self.normal)
    }

    /// The ledge piece held ([`Ledges::get`]).
    pub fn ledge(&self) -> usize {
        self.ledge
    }

    /// Where the feet would stand after pulling up from here; `None`: no room on top.
    pub fn up_to(&self) -> Option<Vec3> {
        self.up_to
    }

    /// Moves the hold along the ledge, onto the next piece at its end. False if it could
    /// not move (the end of the ledge, or no room to hang further on).
    fn shuffle(
        &mut self,
        collision: &Collision,
        ledges: &Ledges,
        side: f32,
        rules: &ClimbRules,
        seconds: f32,
    ) -> bool {
        let wanted =
            self.held + self.right() * (side.clamp(-1.0, 1.0) * rules.shuffle_speed * seconds);
        let Some((point, number, normal, along)) = self.on_ledge(ledges, wanted, rules) else {
            return false;
        };
        if (point - self.held).length_squared() < 1e-8 {
            return false;
        }
        let Some(hang) = hang_from(collision, point, normal, &rules.body) else {
            return false;
        };
        self.held = point;
        self.ledge = number;
        self.normal = normal;
        self.along = along;
        self.hang = hang;
        self.up_to = landing(collision, point, normal, &rules.body).map(|(to, _)| to);
        true
    }

    /// The point of the ledge held nearest `wanted`, or, past the end of its piece, of a
    /// piece that carries on from it (facing the same way, at the same height): the
    /// point, its piece, out of the wall and along it there.
    fn on_ledge(
        &self,
        ledges: &Ledges,
        wanted: Vec3,
        rules: &ClimbRules,
    ) -> Option<(Vec3, usize, Vec3, Vec3)> {
        let (point, _) = ledges.get(self.ledge)?.closest(wanted.into());
        let point = Vec3::from(point);
        if (point - wanted).length_squared() > 1e-6
            && let Some(next) = ledges
                .near(wanted, rules.join)
                .filter(|p| {
                    p.ledge != self.ledge
                        && p.normal.dot(self.normal) > 0.7
                        && (p.height - self.held.y).abs() < 0.15
                })
                .min_by(|a, b| a.distance.total_cmp(&b.distance))
        {
            return Some((next.point, next.ledge, next.normal, next.along));
        }
        Some((point, self.ledge, self.normal, self.along))
    }

    /// Where the hands are to hold, from where the hold is.
    fn grip(&mut self, ledges: &Ledges, rules: &ClimbRules) {
        let right = self.right() * rules.grip;
        let place = |wanted: Vec3| {
            self.on_ledge(ledges, wanted, rules)
                .map_or(self.held, |(point, ..)| point)
        };
        self.grips = [place(self.held - right), place(self.held + right)];
    }

    fn move_hands(&mut self, rules: &ClimbRules, seconds: f32) {
        for i in 0..2 {
            rules.hands.step(
                &mut self.hands[i],
                &mut self.hands_velocity[i],
                self.grips[i],
                seconds,
            );
        }
    }

    /// The nearest ledge above within reach, facing the same way, with room to hang from
    /// it: this climb, holding it. With `side` (the stick), the point aimed at is that
    /// far to the side, up to `reach_side`: a reach up and across.
    fn above(
        &self,
        collision: &Collision,
        ledges: &Ledges,
        side: f32,
        rules: &ClimbRules,
    ) -> Option<Climb> {
        let middle = self.held
            + Vec3::Y * (rules.reach_up * 0.5)
            + self.right() * (side.clamp(-1.0, 1.0) * rules.reach_side);
        let search = Vec2::new(
            rules.reach_side.max(rules.reach_in) * 2.0,
            rules.reach_up * 0.5,
        )
        .length();
        let mut best: Option<(f32, Climb)> = None;
        for p in ledges.near(middle, search + 0.01) {
            let off = p.point - self.held;
            let inward = -off.dot(self.normal);
            if off.y < 0.25
                || off.y > rules.reach_up
                || p.normal.dot(self.normal) < 0.7
                || off.dot(self.along).abs() > rules.reach_side + 0.01
                || !(-0.2..=rules.reach_in).contains(&inward)
                || best.is_some_and(|(d, _)| p.distance >= d)
            {
                continue;
            }
            let Some(hang) = hang_from(collision, p.point, p.normal, &rules.body) else {
                continue;
            };
            best = Some((
                p.distance,
                Climb {
                    ledge: p.ledge,
                    held: p.point,
                    normal: p.normal,
                    along: p.along,
                    hang,
                    up_to: landing(collision, p.point, p.normal, &rules.body).map(|(to, _)| to),
                    ..*self
                },
            ));
        }
        best.map(|(_, climb)| climb)
    }

    /// Over the top: up beside the edge until the feet are above it, then in onto the
    /// floor.
    fn pull_up(&mut self, collision: &Collision, rules: &ClimbRules, seconds: f32) {
        let Some(up_to) = self.up_to else {
            self.state = ClimbState::Hanging;
            return;
        };
        // The feet go a little above the floor, so that they clear its edge, and land
        // on it at the end.
        let above = up_to.y + CLEAR;
        let target = if self.over {
            Vec3 { y: above, ..up_to }
        } else {
            Vec3 {
                y: above,
                ..self.hang
            }
        };
        self.move_hands(rules, seconds);
        let feet = self.spring_body(collision, rules.pull, target, seconds, rules);
        if !self.over && feet.y >= up_to.y {
            self.over = true;
        }
        if self.over && (feet - target).length_squared() < 0.01 * 0.01 {
            self.feet = up_to;
            self.velocity = Vec3::ZERO;
            self.state = ClimbState::ClimbedUp;
        }
    }

    /// Moves the body on `spring` towards `target`, swept through the level: it slides
    /// along what it touches. Returns where the feet are now.
    fn spring_body(
        &mut self,
        collision: &Collision,
        spring: Spring,
        target: Vec3,
        seconds: f32,
        rules: &ClimbRules,
    ) -> Vec3 {
        let mut to = self.feet;
        spring.step(&mut to, &mut self.velocity, target, seconds);
        let (lift, radius, half) = capsule(&rules.body);
        // Up to three passes: to what it touches, then along it.
        let mut motion = to - self.feet;
        for _ in 0..3 {
            let length = motion.length();
            if length < 1e-6 {
                break;
            }
            let from = self.feet + lift;
            let Some(hit) = collision.sweep_capsule(from, from + motion, radius, half) else {
                self.feet += motion;
                break;
            };
            self.feet += motion * ((hit.distance - 0.002).max(0.0) / length);
            let rest = motion * (1.0 - hit.time);
            motion = rest - hit.normal * rest.dot(hit.normal).min(0.0);
            self.velocity -= hit.normal * self.velocity.dot(hit.normal).min(0.0);
        }
        self.feet
    }
}

/// How far above the floor on top the feet go while pulling up, in metres.
const CLEAR: f32 = 0.03;

/// The capsule the body is swept as: from the feet to its middle, radius, half height (a
/// little slimmer than the character and lifted off its feet, as [`fits`] tests it).
fn capsule(body: &Climber) -> (Vec3, f32, f32) {
    let half = (body.height * 0.5 - body.radius).max(0.0);
    (
        Vec3::Y * (half + body.radius + 0.02),
        (body.radius - 0.02).max(0.01),
        half,
    )
}

/// Where the feet hang from the ledge point `top` (out of the wall `normal`): an arm's
/// length below and a radius out from the wall; pushed further out (up to half a metre)
/// if something sticks out of the wall below; else standing on a floor under the hands.
/// `None` if there is no room for the body in any of those.
fn hang_from(collision: &Collision, top: Vec3, normal: Vec3, body: &Climber) -> Option<Vec3> {
    let out = |push: f32| top + normal * (body.radius + 0.02 + push);
    let low = top.y - body.hands_up;
    for step in 0..=5 {
        let feet = Vec3 {
            y: low,
            ..out(step as f32 * 0.1)
        };
        if fits(collision, feet, body) {
            return Some(feet);
        }
    }
    // A floor between: the feet stand on it (a ledge low enough to hold standing up, or a
    // foothold).
    let feet = out(0.0);
    let floor = collision.ground(Vec3::new(feet.x, top.y - 0.5, feet.z), 0.0)?;
    let feet = Vec3::new(feet.x, floor.max(low), feet.z);
    fits(collision, feet, body).then_some(feet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grab::{LedgeMove, LedgeRules, vault_check};
    use alloc::vec::Vec;

    /// The twelve triangles of a box (as in grab.rs's tests).
    fn block(low: Vec3, high: Vec3) -> [[Vec3; 3]; 12] {
        let corner = |i: usize| {
            Vec3::new(
                if i & 1 == 0 { low.x } else { high.x },
                if i & 2 == 0 { low.y } else { high.y },
                if i & 4 == 0 { low.z } else { high.z },
            )
        };
        const FACES: [[usize; 4]; 6] = [
            [1, 3, 7, 5],
            [0, 4, 6, 2],
            [2, 6, 7, 3],
            [0, 1, 5, 4],
            [4, 5, 7, 6],
            [0, 2, 3, 1],
        ];
        let mut out = [[Vec3::ZERO; 3]; 12];
        for (n, f) in FACES.iter().enumerate() {
            out[n * 2] = [corner(f[0]), corner(f[1]), corner(f[2])];
            out[n * 2 + 1] = [corner(f[0]), corner(f[2]), corner(f[3])];
        }
        out
    }

    /// Ground, a wall 3.1 m high facing −x at x = 4, and a shelf on it 2.1 m up.
    fn wall() -> (Collision, Ledges) {
        let boxes = [
            (Vec3::new(-10.0, -1.0, -10.0), Vec3::new(10.0, 0.0, 10.0)),
            (Vec3::new(4.0, 0.0, -5.0), Vec3::new(6.0, 3.1, 5.0)),
            (Vec3::new(3.6, 2.0, -3.0), Vec3::new(4.0, 2.1, 3.0)),
        ];
        let triangles: Vec<[Vec3; 3]> = boxes.iter().flat_map(|&(l, h)| block(l, h)).collect();
        let collision = Collision::from_triangles(triangles);
        let ledges = Ledges::find(&collision, &LedgeRules::default());
        (collision, ledges)
    }

    fn grab(collision: &Collision, ledges: &Ledges, rules: &ClimbRules) -> Climb {
        let feet = Vec3::new(2.9, 0.0, -2.0);
        let Some(LedgeMove::Grab(grab)) =
            vault_check(collision, ledges, feet, Vec3::X, &rules.body)
        else {
            panic!("no grab");
        };
        Climb::start(&grab, collision, ledges, feet, rules).expect("no room to hang")
    }

    fn run(
        climb: &mut Climb,
        world: &(Collision, Ledges),
        rules: &ClimbRules,
        input: ClimbInput,
        frames: u32,
        mut each: impl FnMut(&Climb),
    ) {
        for _ in 0..frames {
            climb.update(&world.0, &world.1, input, rules, 0.02);
            each(climb);
        }
    }

    #[test]
    fn hangs_below_the_shelf_without_passing_the_hang_point() {
        let world = wall();
        let rules = ClimbRules::default();
        let mut climb = grab(&world.0, &world.1, &rules);
        assert!((climb.held() - Vec3::new(3.6, 2.1, -2.0)).length() < 1e-4);
        let hang = climb.hang();
        assert!((hang.y - 0.1).abs() < 1e-4 && (hang.x - (3.6 - 0.37)).abs() < 1e-4);
        run(&mut climb, &world, &rules, ClimbInput::default(), 50, |c| {
            assert!(c.feet().y <= hang.y + 1e-5 && c.feet().x <= hang.x + 1e-5);
        });
        assert!((climb.feet() - hang).length() < 0.01);
        assert_eq!(climb.state(), ClimbState::Hanging);
    }

    #[test]
    fn shuffles_across_pieces_and_stops_at_the_end() {
        let world = wall();
        let rules = ClimbRules::default();
        let mut climb = grab(&world.0, &world.1, &rules);
        // Facing +x, the right is +z. The shelf is cut at z = 0 (a lookup square's edge).
        assert!(climb.right().dot(Vec3::Z) > 0.99);
        let first = climb.ledge();
        let right = ClimbInput {
            side: 1.0,
            ..Default::default()
        };
        run(&mut climb, &world, &rules, right, 100, |c| {
            assert!((c.held().x - 3.6).abs() < 1e-4 && (c.held().y - 2.1).abs() < 1e-4);
        });
        assert!(climb.ledge() != first, "still on piece {first}");
        assert!(
            (climb.held().z - (-2.0 + 0.9 * 2.0)).abs() < 0.02,
            "{}",
            climb.held()
        );
        // On to the end of the shelf, and no further.
        run(&mut climb, &world, &rules, right, 300, |_| {});
        assert!((climb.held().z - 3.0).abs() < 1e-3, "{}", climb.held());
        assert_eq!(climb.state(), ClimbState::Hanging);
    }

    #[test]
    fn reaches_up_to_the_top_and_pulls_up() {
        let world = wall();
        let rules = ClimbRules::default();
        let mut climb = grab(&world.0, &world.1, &rules);
        run(
            &mut climb,
            &world,
            &rules,
            ClimbInput::default(),
            40,
            |_| {},
        );
        // The shelf has no room on top to stand: ✕ alone does nothing.
        assert!(climb.up_to().is_none());
        let up = ClimbInput {
            up: 1.0,
            jump: true,
            ..Default::default()
        };
        climb.update(&world.0, &world.1, up, &rules, 0.02);
        assert_eq!(climb.state(), ClimbState::ReachingUp);
        assert!((climb.held() - Vec3::new(4.0, 3.1, -2.0)).length() < 1e-4);
        // Pushed out past the shelf below.
        let hang = climb.hang();
        assert!(hang.x < 3.6 - 0.33 && (hang.y - 1.1).abs() < 1e-4, "{hang}");
        run(&mut climb, &world, &rules, ClimbInput::default(), 60, |c| {
            assert!(c.feet().y <= hang.y + 1e-5);
        });
        assert_eq!(climb.state(), ClimbState::Hanging);
        let up_to = climb.up_to().expect("room on top");
        let jump = ClimbInput {
            jump: true,
            ..Default::default()
        };
        climb.update(&world.0, &world.1, jump, &rules, 0.02);
        assert_eq!(climb.state(), ClimbState::PullingUp);
        run(
            &mut climb,
            &world,
            &rules,
            ClimbInput::default(),
            100,
            |c| {
                assert!(c.feet().y <= up_to.y + CLEAR + 1e-5);
            },
        );
        assert_eq!(climb.state(), ClimbState::ClimbedUp);
        assert_eq!(climb.feet(), up_to);
        assert!((up_to.y - 3.1).abs() < 1e-3 && up_to.x > 4.0);
    }

    #[test]
    fn lets_go() {
        let world = wall();
        let rules = ClimbRules::default();
        let mut climb = grab(&world.0, &world.1, &rules);
        run(&mut climb, &world, &rules, ClimbInput::default(), 5, |_| {});
        let drop = ClimbInput {
            let_go: true,
            ..Default::default()
        };
        assert_eq!(
            climb.update(&world.0, &world.1, drop, &rules, 0.02),
            ClimbState::Dropped
        );
    }

    #[test]
    fn the_same_at_50_and_60_frames_a_second() {
        let world = wall();
        let rules = ClimbRules::default();
        let at = |rate: u32| {
            let mut climb = grab(&world.0, &world.1, &rules);
            for _ in 0..rate {
                climb.update(
                    &world.0,
                    &world.1,
                    ClimbInput::default(),
                    &rules,
                    1.0 / rate as f32,
                );
            }
            climb.feet()
        };
        assert!((at(50) - at(60)).length() < 1e-4);
    }
}
