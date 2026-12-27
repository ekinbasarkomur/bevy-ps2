//! Typed fields: what a kind or a property takes as parameters, declared once in Rust.
//!
//! A [`Field`] names a custom property, says what type its value has and what it is
//! when an object does not set it:
//!
//! ```ignore
//! const GUARD: &[Field] = &[
//!     Field::number("Speed", 2.0).range(0.0, 10.0).unit(Unit::MetresPerSecond)
//!         .about("How fast it walks its round"),
//!     Field::choice("Mood", &["calm", "alert"], "calm"),
//!     Field::flags("Team", &["red", "blue", "green"], 0b001),
//!     Field::color("Tint", Color(255, 255, 255)),
//!     Field::objects("Round").about("The points it walks between, in order"),
//! ];
//! ```
//!
//! The declaration does two things. In the game, a kind's function reads its
//! parameters through [`Fields`], which answers with the object's own value or else
//! the default declared here, so the default is written once. And for the tools, the
//! same declarations are written to `assets/properties.json` (`./x props <game>`, with
//! the `describe` feature of this crate), which the converter checks levels against and
//! the Blender add-on builds its panel from. The descriptions, ranges, units and groups
//! are kept only in a build with that feature: in a game they cost nothing.
//!
//! Rust says which fields exist and what their defaults are; Blender holds the values
//! that differ from the default. A value changed in Blender never changes the code.
//!
//! # What a value is in the scene file
//!
//! A scene file knows two kinds of value, a number and text ([`Value`]), and every type
//! here is one of them:
//!
//! | Type | Stored as |
//! |---|---|
//! | number, whole number, switch, angle | a number (an angle in radians, a switch as 1 or 0) |
//! | flags | a number: one bit for each name, the first name is bit 0 |
//! | text, multiline text, choice | text (a choice: the chosen name) |
//! | colour, vector, direction | text: its numbers with spaces between (`"1 0.5 0.25"`); a colour's are 0..1 as the screen shows them |
//! | an object | text: the object's name. A list of objects: the names with commas between |
//! | an asset | text: its name (a prop `Lantern`, a level `Yard`, a file `sounds/step`) |
//! | a list of texts | text, with commas between |
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason: a game
//! that uses none of it has none of it.
use crate::Color;
use crate::scene::{Properties, Value};
use alloc::vec::Vec;
use bevy_ecs::entity::Entity;
use bevy_math::{Vec2, Vec3};

/// What a number measures: how the Blender add-on shows it. The stored value is always
/// in the engine's units (metres, seconds, radians, 0..1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// A bare number.
    None,
    /// A distance or a size.
    Metres,
    /// A time.
    Seconds,
    /// A speed.
    MetresPerSecond,
    /// An angle: shown in degrees, stored in radians.
    Degrees,
    /// A turning speed: shown in degrees a second, stored in radians a second.
    DegreesPerSecond,
    /// A share: shown as a slider from 0 % to 100 %, stored as 0..1.
    Percent,
}

/// What an asset field names: the add-on's picker lists only what fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asset {
    /// A `PROP_` collection, by its name without the prefix.
    Prop,
    /// A `CH_` collection, by its name without the prefix.
    Character,
    /// A `PROP_` or `CH_` collection, by its whole name (`CH_Walker`): what
    /// [`Model`](crate::Model) takes.
    Scene,
    /// A level: a `LVL_` collection, by its name without the prefix.
    Level,
    /// A picture in the game's `assets/` folder, by its path without the ending.
    Texture,
    /// A short sound (`.wav`) in the game's `assets/` folder, by its path without the
    /// ending.
    Sound,
    /// A music file in the game's `assets/` folder, by its path without the ending.
    Music,
    /// An animation, by its name.
    Animation,
    /// A spawn point, by its name.
    SpawnPoint,
    /// One of the game's kinds, by its name.
    Kind,
}

/// The type of a field's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    Number,
    Whole,
    Switch,
    Text,
    Multiline,
    Choice,
    Flags,
    Color,
    ColorAlpha,
    Vector2,
    Vector3,
    Angle,
    Direction,
    /// Another object of the scene.
    Object,
    /// A mesh object of the scene.
    Mesh,
    Asset(Asset),
    /// For a property that is only there or not (`NoFog`): any value.
    Marker,
}

/// What a field is when nothing sets it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Preset {
    Number(f32),
    Text(&'static str),
    Numbers([f32; 4]),
}

/// What only the tools need to know about a field.
#[cfg(feature = "describe")]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Notes {
    pub(crate) about: &'static str,
    pub(crate) range: Option<(f32, f32)>,
    pub(crate) step: f32,
    pub(crate) unit: Unit,
    pub(crate) group: &'static str,
    pub(crate) list: bool,
    pub(crate) renamed_from: &'static str,
    pub(crate) companion_of: &'static str,
    pub(crate) on: &'static str,
}

/// One parameter of a kind or a property: its name, its type and its default. See the
/// [module](self).
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub(crate) name: &'static str,
    pub(crate) preset: Preset,
    /// The names of a choice or of flags.
    pub(crate) names: &'static [&'static str],
    #[cfg(feature = "describe")]
    pub(crate) kind: FieldType,
    #[cfg(feature = "describe")]
    pub(crate) notes: Notes,
}

/// Changes one of a field's notes in a build that keeps them, and nothing otherwise.
macro_rules! note {
    ($from:expr, $field:ident, $($change:tt)*) => {{
        #[cfg(feature = "describe")]
        {
            let mut $field = $from;
            $($change)*;
            $field
        }
        #[cfg(not(feature = "describe"))]
        $from
    }};
}

impl Field {
    #[allow(unused_variables)]
    const fn new(name: &'static str, kind: FieldType, preset: Preset) -> Field {
        Field {
            name,
            preset,
            names: &[],
            #[cfg(feature = "describe")]
            kind,
            #[cfg(feature = "describe")]
            notes: Notes {
                about: "",
                range: None,
                step: 0.0,
                unit: Unit::None,
                group: "",
                list: false,
                renamed_from: "",
                companion_of: "",
                on: "",
            },
        }
    }

    /// A number.
    #[inline]
    pub const fn number(name: &'static str, default: f32) -> Field {
        Field::new(name, FieldType::Number, Preset::Number(default))
    }

    /// A whole number.
    #[inline]
    pub const fn whole(name: &'static str, default: i32) -> Field {
        Field::new(name, FieldType::Whole, Preset::Number(default as f32))
    }

    /// On or off: a checkbox.
    #[inline]
    pub const fn switch(name: &'static str, default: bool) -> Field {
        let value = if default { 1.0 } else { 0.0 };
        Field::new(name, FieldType::Switch, Preset::Number(value))
    }

    /// A line of text.
    #[inline]
    pub const fn text(name: &'static str, default: &'static str) -> Field {
        Field::new(name, FieldType::Text, Preset::Text(default))
    }

    /// Text of several lines (a sign's words, a line of speech).
    #[inline]
    pub const fn multiline(name: &'static str, default: &'static str) -> Field {
        Field::new(name, FieldType::Multiline, Preset::Text(default))
    }

    /// One of `names`: a dropdown. Read with [`Fields::choice`] (the name's number) or
    /// [`Fields::text`] (the name).
    #[inline]
    pub const fn choice(
        name: &'static str,
        names: &'static [&'static str],
        default: &'static str,
    ) -> Field {
        let mut field = Field::new(name, FieldType::Choice, Preset::Text(default));
        field.names = names;
        field
    }

    /// Any of `names` (24 at most): a checkbox each, stored as one number with a bit
    /// for each name, the first name being bit 0. For collision layers and teams.
    #[inline]
    pub const fn flags(name: &'static str, names: &'static [&'static str], default: u32) -> Field {
        let mut field = Field::new(name, FieldType::Flags, Preset::Number(default as f32));
        field.names = names;
        field
    }

    /// A colour.
    #[inline]
    pub const fn color(name: &'static str, default: Color) -> Field {
        let Color(r, g, b) = default;
        let of = [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0];
        Field::new(name, FieldType::Color, Preset::Numbers(of))
    }

    /// A colour with an opacity (255: solid).
    #[inline]
    pub const fn color_alpha(name: &'static str, default: Color, alpha: u8) -> Field {
        let Color(r, g, b) = default;
        let of = [
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            alpha as f32 / 255.0,
        ];
        Field::new(name, FieldType::ColorAlpha, Preset::Numbers(of))
    }

    /// Two numbers.
    #[inline]
    pub const fn vector2(name: &'static str, default: [f32; 2]) -> Field {
        let of = [default[0], default[1], 0.0, 0.0];
        Field::new(name, FieldType::Vector2, Preset::Numbers(of))
    }

    /// Three numbers: an offset or a size. The default here and the value read are in
    /// the game's axes (y is up); in Blender the three numbers are in Blender's (z is
    /// up), and the converter turns them, as the exporter turns an object's place.
    #[inline]
    pub const fn vector3(name: &'static str, default: [f32; 3]) -> Field {
        let of = [default[0], default[1], default[2], 0.0];
        Field::new(name, FieldType::Vector3, Preset::Numbers(of))
    }

    /// An angle. `default_degrees` is in degrees, as the add-on shows it; the value
    /// read in the game ([`Fields::number`]) is in radians.
    #[inline]
    pub const fn angle(name: &'static str, default_degrees: f32) -> Field {
        let radians = default_degrees * (core::f32::consts::PI / 180.0);
        Field::new(name, FieldType::Angle, Preset::Number(radians)).unit(Unit::Degrees)
    }

    /// A direction: three numbers of length 1. Axes as for [`Field::vector3`].
    #[inline]
    pub const fn direction(name: &'static str, default: [f32; 3]) -> Field {
        let of = [default[0], default[1], default[2], 0.0];
        Field::new(name, FieldType::Direction, Preset::Numbers(of))
    }

    /// Another object of the scene, picked in Blender and read as an `Entity`
    /// ([`Fields::entity`]). With [`Field::list`], several ([`Fields::entities`]).
    #[inline]
    pub const fn object(name: &'static str) -> Field {
        Field::new(name, FieldType::Object, Preset::Text(""))
    }

    /// Several other objects, in order: `Field::object(name).list()`.
    #[inline]
    pub const fn objects(name: &'static str) -> Field {
        Field::object(name).list()
    }

    /// A mesh object of the scene: as [`Field::object`], and the picker shows only
    /// meshes.
    #[inline]
    pub const fn mesh(name: &'static str) -> Field {
        Field::new(name, FieldType::Mesh, Preset::Text(""))
    }

    /// The name of an asset of one sort: a prop, a level, a sound and so on. Read with
    /// [`Fields::text`].
    #[inline]
    pub const fn asset(name: &'static str, what: Asset, default: &'static str) -> Field {
        Field::new(name, FieldType::Asset(what), Preset::Text(default))
    }

    /// A property that is only there or not, whatever its value.
    #[inline]
    pub const fn marker(name: &'static str) -> Field {
        Field::new(name, FieldType::Marker, Preset::Number(0.0))
    }

    /// Several values in place of one, in order, written with commas between: for
    /// text, objects and assets. Read with [`Fields::list`] or [`Fields::entities`].
    #[inline]
    pub const fn list(self) -> Field {
        note!(self, field, field.notes.list = true)
    }

    /// What the field is for: the tooltip in Blender. (For the tools only.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn about(self, about: &'static str) -> Field {
        note!(self, field, field.notes.about = about)
    }

    /// The least and the most a number may be (an angle's in degrees). The add-on does
    /// not let a value past them and the converter warns of one. (For the tools only:
    /// the game does not clamp.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn range(self, min: f32, max: f32) -> Field {
        note!(self, field, field.notes.range = Some((min, max)))
    }

    /// How much a click on the add-on's arrows changes a number. (For the tools only.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn step(self, step: f32) -> Field {
        note!(self, field, field.notes.step = step)
    }

    /// What a number measures. (For the tools only.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn unit(self, unit: Unit) -> Field {
        note!(self, field, field.notes.unit = unit)
    }

    /// The heading the add-on shows the field under; `"Patrol/Timing"` is the
    /// sub-heading `Timing` under `Patrol`. Fields stay in the order they are declared
    /// in. (For the tools only.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn group(self, group: &'static str) -> Field {
        note!(self, field, field.notes.group = group)
    }

    /// The name the property had before, or several with commas between: the add-on
    /// and the converter then say what an old file should call it, and the add-on's
    /// "Fix renamed" does it. (For the tools only: the game reads the new name.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn renamed_from(self, old: &'static str) -> Field {
        note!(self, field, field.notes.renamed_from = old)
    }

    /// For a field described with `app.describe`: it belongs beside the property
    /// `main` (as `SpawnAt` beside `LevelExit`), and the add-on shows it there. (For
    /// the tools only.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn companion_of(self, main: &'static str) -> Field {
        note!(self, field, field.notes.companion_of = main)
    }

    /// Which objects the property is for, in a few words ("a mesh object"). (For the
    /// tools only.)
    #[inline]
    #[allow(unused_variables)]
    pub const fn on(self, what: &'static str) -> Field {
        note!(self, field, field.notes.on = what)
    }

    /// The field's name: the custom property it reads.
    #[inline]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// How the add-on draws an object of a kind that has no mesh of its own: the shape of
/// Blender's empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KindShape {
    PlainAxes,
    Arrows,
    SingleArrow,
    Circle,
    Cube,
    Sphere,
    Cone,
}

/// What the tools show of a kind: handed to `app.describe_kind`. In a game it is a
/// name and nothing else; only a build with the `describe` feature keeps the rest.
///
/// ```ignore
/// app.describe_kind(
///     KindInfo::new("Guard")
///         .about("A bot that walks a round")
///         .group("Bots")
///         .shape(KindShape::Cone, 1.0)
///         .color(Color(220, 60, 60))
///         .model("CH_Guard"),
/// );
/// ```
#[derive(Clone, Copy, Debug)]
pub struct KindInfo {
    pub(crate) name: &'static str,
    #[cfg(feature = "describe")]
    pub(crate) about: &'static str,
    #[cfg(feature = "describe")]
    pub(crate) group: &'static str,
    #[cfg(feature = "describe")]
    pub(crate) shape: Option<(KindShape, f32)>,
    #[cfg(feature = "describe")]
    pub(crate) color: Option<Color>,
    #[cfg(feature = "describe")]
    pub(crate) model: &'static str,
}

impl KindInfo {
    /// For the kind `name`.
    #[inline]
    pub const fn new(name: &'static str) -> KindInfo {
        KindInfo {
            name,
            #[cfg(feature = "describe")]
            about: "",
            #[cfg(feature = "describe")]
            group: "",
            #[cfg(feature = "describe")]
            shape: None,
            #[cfg(feature = "describe")]
            color: None,
            #[cfg(feature = "describe")]
            model: "",
        }
    }

    /// What the kind is, in a sentence: the tooltip in Blender.
    #[inline]
    #[allow(unused_variables)]
    pub const fn about(self, about: &'static str) -> KindInfo {
        note!(self, kind, kind.about = about)
    }

    /// The heading the kind is listed under in Blender's Add menu and the add-on's
    /// dropdown.
    #[inline]
    #[allow(unused_variables)]
    pub const fn group(self, group: &'static str) -> KindInfo {
        note!(self, kind, kind.group = group)
    }

    /// The shape and size (metres) of the empty that "Add → bevy-ps2 → <kind>" makes.
    #[inline]
    #[allow(unused_variables)]
    pub const fn shape(self, shape: KindShape, size: f32) -> KindInfo {
        note!(self, kind, kind.shape = Some((shape, size)))
    }

    /// The colour objects of the kind are drawn in in Blender's 3D view (with the
    /// viewport's colour set to "Object"), and of the add-on's label.
    #[inline]
    #[allow(unused_variables)]
    pub const fn color(self, color: Color) -> KindInfo {
        note!(self, kind, kind.color = Some(color))
    }

    /// The collection the kind looks like in the game (`CH_Guard`, `PROP_Crate`):
    /// "Add → bevy-ps2 → <kind>" then makes an instance of it, so the object is seen
    /// in Blender as it will be in the game.
    #[inline]
    #[allow(unused_variables)]
    pub const fn model(self, collection: &'static str) -> KindInfo {
        note!(self, kind, kind.model = collection)
    }

    /// The kind's name.
    #[inline]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// A number written as text: digits with an optional sign, decimal point and exponent.
/// (Much smaller than the standard library's reader, which a console program would
/// carry for the sake of numbers nobody writes.)
#[inline]
pub(crate) fn parse_number(text: &str) -> Option<f32> {
    let bytes = text.as_bytes();
    let (mut at, mut sign) = (0, 1.0f32);
    match bytes.first() {
        Some(b'-') => (at, sign) = (1, -1.0),
        Some(b'+') => at = 1,
        _ => {}
    }
    let (mut value, mut scale, mut digits, mut after) = (0.0f32, 1.0f32, 0, false);
    while at < bytes.len() {
        match bytes[at] {
            digit @ b'0'..=b'9' => {
                value = value * 10.0 + (digit - b'0') as f32;
                if after {
                    scale *= 10.0;
                }
                digits += 1;
            }
            b'.' if !after => after = true,
            b'e' | b'E' => break,
            _ => return None,
        }
        at += 1;
    }
    if digits == 0 {
        return None;
    }
    let mut value = sign * value / scale;
    if at < bytes.len() {
        // An exponent: a whole number of tens.
        let (mut power, mut down) = (0u32, false);
        at += 1;
        match bytes.get(at) {
            Some(b'-') => (at, down) = (at + 1, true),
            Some(b'+') => at += 1,
            _ => {}
        }
        if at >= bytes.len() {
            return None;
        }
        while at < bytes.len() {
            match bytes[at] {
                digit @ b'0'..=b'9' => power = (power * 10 + (digit - b'0') as u32).min(60),
                _ => return None,
            }
            at += 1;
        }
        for _ in 0..power {
            value = if down { value / 10.0 } else { value * 10.0 };
        }
    }
    Some(value)
}

/// The parts of a list written as text: split at commas, spaces round each part
/// dropped, empty parts left out.
#[inline]
pub(crate) fn parts(text: &str) -> impl Iterator<Item = &str> {
    text.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
}

#[inline]
fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

impl Value {
    /// The value as `N` numbers: text with that many numbers in it, with spaces or
    /// commas between (how a vector or a colour arrives), or for `N` = 1 a number.
    #[inline]
    pub fn numbers<const N: usize>(&self) -> Option<[f32; N]> {
        let mut out = [0.0; N];
        match self {
            Value::Number(value) if N == 1 => out[0] = *value,
            Value::Number(_) => return None,
            Value::Text(text) => {
                let mut found = 0;
                for part in text
                    .split(|c: char| c == ',' || c.is_ascii_whitespace())
                    .filter(|part| !part.is_empty())
                {
                    if found == N {
                        return None;
                    }
                    out[found] = parse_number(part)?;
                    found += 1;
                }
                if found != N {
                    return None;
                }
            }
        }
        Some(out)
    }

    /// The value as a colour: three or four numbers from 0 to 1 (a fourth, the
    /// opacity, is left out here; see [`Value::color_alpha`]).
    #[inline]
    pub fn color(&self) -> Option<Color> {
        self.color_alpha().map(|(color, _)| color)
    }

    /// The value as a colour and its opacity (255 when there are only three numbers).
    #[inline]
    pub fn color_alpha(&self) -> Option<(Color, u8)> {
        let [r, g, b, a] = match self.numbers::<4>() {
            Some(four) => four,
            None => {
                let [r, g, b] = self.numbers::<3>()?;
                [r, g, b, 1.0]
            }
        };
        Some((Color(byte(r), byte(g), byte(b)), byte(a)))
    }

    /// The value as three numbers.
    #[inline]
    pub fn vector3(&self) -> Option<Vec3> {
        self.numbers::<3>().map(Vec3::from_array)
    }

    /// The value as two numbers.
    #[inline]
    pub fn vector2(&self) -> Option<Vec2> {
        self.numbers::<2>().map(Vec2::from_array)
    }

    /// The value as flags: a number whose bits are the names that are switched on.
    #[inline]
    pub fn flags(&self) -> Option<u32> {
        self.number().map(|number| number as u32)
    }

    /// The parts of a list: text split at commas, without the spaces round each part.
    /// (A number has no parts.)
    #[inline]
    pub fn list(&self) -> impl Iterator<Item = &str> {
        parts(self.text().unwrap_or(""))
    }
}

/// Finds an object of the scene by its name: what [`Fields::entity`] asks.
pub(crate) type Lookup<'a> = &'a dyn Fn(&str) -> Option<Entity>;

/// A kind's parameters as its function reads them: each is the object's own value if
/// it has one, or else the game-wide value (`app.property_default`), or else the
/// default the [`Field`] declares.
///
/// ```ignore
/// app.kind("Guard", GUARD, |entity, fields| {
///     entity.insert((
///         MoveIntent::default().speeds(fields.number("Speed"), 5.0, 1.0),
///         Patrol { points: fields.entities("Round"), next: 0 },
///     ));
/// });
/// ```
///
/// A name that is neither declared nor set on the object reads as 0, off, empty.
pub struct Fields<'a> {
    pub(crate) properties: &'a Properties,
    pub(crate) fields: &'static [Field],
    pub(crate) settings: &'a [(&'static str, Value)],
    pub(crate) lookup: Lookup<'a>,
    /// Properties whose names are looked up one scene further out: the ones a copy's
    /// marker has set (see `kinds.rs`).
    pub(crate) outer: Option<(&'a Properties, Lookup<'a>)>,
}

impl<'a> Fields<'a> {
    /// The object's properties as they are, set ones only.
    #[inline]
    pub fn properties(&self) -> &'a Properties {
        self.properties
    }

    /// Whether the object itself sets `name` (and so does not use the default).
    #[inline]
    pub fn is_set(&self, name: &str) -> bool {
        self.properties.has(name)
    }

    #[inline]
    fn preset(&self, name: &str) -> Option<Preset> {
        self.fields
            .iter()
            .find(|field| field.name == name)
            .map(|field| field.preset)
    }

    #[inline]
    fn value(&self, name: &str) -> Option<&Value> {
        self.properties.get(name).or_else(|| {
            self.settings
                .iter()
                .find(|(setting, _)| *setting == name)
                .map(|(_, value)| value)
        })
    }

    /// A number (a whole number, a switch as 1 or 0, an angle in radians, flags).
    #[inline]
    pub fn number(&self, name: &str) -> f32 {
        if let Some(number) = self.value(name).and_then(Value::number) {
            return number;
        }
        match self.preset(name) {
            Some(Preset::Number(number)) => number,
            _ => 0.0,
        }
    }

    /// A whole number.
    #[inline]
    pub fn whole(&self, name: &str) -> i32 {
        self.number(name) as i32
    }

    /// A switch.
    #[inline]
    pub fn switch(&self, name: &str) -> bool {
        match self.value(name) {
            Some(value) => value.is_on(),
            None => self.number(name) != 0.0,
        }
    }

    /// Flags: the bits of the names that are switched on.
    #[inline]
    pub fn flags(&self, name: &str) -> u32 {
        self.number(name) as u32
    }

    /// Text: a line, several lines, a choice's name or an asset's name.
    #[inline]
    pub fn text(&self, name: &str) -> &str {
        if let Some(text) = self.value(name).and_then(Value::text) {
            return text;
        }
        match self.preset(name) {
            Some(Preset::Text(text)) => text,
            _ => "",
        }
    }

    /// A choice as the number of the chosen name among the field's names (0 for the
    /// first). A name that is not among them counts as the default.
    #[inline]
    pub fn choice(&self, name: &str) -> usize {
        let Some(field) = self.fields.iter().find(|field| field.name == name) else {
            return 0;
        };
        let place = |text: &str| field.names.iter().position(|name| *name == text);
        let preset = match field.preset {
            Preset::Text(text) => text,
            _ => "",
        };
        place(self.text(name))
            .or_else(|| place(preset))
            .unwrap_or(0)
    }

    #[inline]
    fn numbers<const N: usize>(&self, name: &str) -> [f32; N] {
        if let Some(numbers) = self.value(name).and_then(Value::numbers::<N>) {
            return numbers;
        }
        let mut out = [0.0; N];
        if let Some(Preset::Numbers(preset)) = self.preset(name) {
            out.copy_from_slice(&preset[..N]);
        }
        out
    }

    /// A colour.
    #[inline]
    pub fn color(&self, name: &str) -> Color {
        self.color_alpha(name).0
    }

    /// A colour and its opacity.
    #[inline]
    pub fn color_alpha(&self, name: &str) -> (Color, u8) {
        if let Some(color) = self.value(name).and_then(Value::color_alpha) {
            return color;
        }
        match self.preset(name) {
            Some(Preset::Numbers([r, g, b, a])) => (Color(byte(r), byte(g), byte(b)), byte(a)),
            _ => (Color(255, 255, 255), 255),
        }
    }

    /// Two numbers.
    #[inline]
    pub fn vector2(&self, name: &str) -> Vec2 {
        Vec2::from_array(self.numbers(name))
    }

    /// Three numbers: a vector or a direction.
    #[inline]
    pub fn vector3(&self, name: &str) -> Vec3 {
        Vec3::from_array(self.numbers(name))
    }

    /// The parts of a list of texts.
    #[inline]
    pub fn list(&self, name: &str) -> impl Iterator<Item = &str> {
        parts(self.text(name))
    }

    /// Finds `name` where the property `field` was written: in the copy's level for a
    /// value its marker set, otherwise in the object's own scene.
    #[inline]
    fn find(&self, field: &str, name: &str) -> Option<Entity> {
        match self.outer {
            Some((set, lookup)) if set.has(field) => lookup(name),
            _ => (self.lookup)(name),
        }
    }

    /// The entity of the object a [`Field::object`] names, once the scene is spawned.
    /// `None` when the field is empty, or names an object that is not in the scene (a
    /// line says so).
    #[inline]
    pub fn entity(&self, name: &str) -> Option<Entity> {
        let target = self.text(name);
        if target.is_empty() {
            return None;
        }
        let found = self.find(name, target);
        if found.is_none() {
            ps2_rt::println!("{}: there is no object called '{}'", name, target);
        }
        found
    }

    /// The entities of the objects a [`Field::objects`] names, in order (the ones that
    /// are not in the scene left out, with a line for each).
    #[inline]
    pub fn entities(&self, name: &str) -> Vec<Entity> {
        let mut out = Vec::new();
        for target in parts(self.text(name)) {
            match self.find(name, target) {
                Some(entity) => out.push(entity),
                None => ps2_rt::println!("{}: there is no object called '{}'", name, target),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    fn text(text: &str) -> Value {
        Value::Text(String::from(text))
    }

    #[test]
    fn numbers_are_read_from_text() {
        assert_eq!(parse_number("12"), Some(12.0));
        assert_eq!(parse_number("-0.25"), Some(-0.25));
        assert_eq!(parse_number("+3."), Some(3.0));
        assert_eq!(parse_number(".5"), Some(0.5));
        assert_eq!(parse_number("1.5e2"), Some(150.0));
        assert_eq!(parse_number("2e-1"), Some(0.2));
        for wrong in ["", "-", ".", "1.2.3", "abc", "1e", "1x"] {
            assert_eq!(parse_number(wrong), None, "{wrong}");
        }
        assert_eq!(text("1 0.5 0.25").numbers::<3>(), Some([1.0, 0.5, 0.25]));
        assert_eq!(text("1, 2").numbers::<2>(), Some([1.0, 2.0]));
        assert_eq!(text("1 2").numbers::<3>(), None);
        assert_eq!(text("1 2 3 4").numbers::<3>(), None);
        assert_eq!(Value::Number(4.0).numbers::<1>(), Some([4.0]));
        assert_eq!(Value::Number(4.0).numbers::<2>(), None);
    }

    #[test]
    fn colours_vectors_flags_and_lists() {
        assert_eq!(text("1 0.5 0").color(), Some(Color(255, 128, 0)));
        assert_eq!(
            text("0 0 1 0.5").color_alpha(),
            Some((Color(0, 0, 255), 128))
        );
        assert_eq!(text("red").color(), None);
        assert_eq!(text("1 2 3").vector3(), Some(Vec3::new(1.0, 2.0, 3.0)));
        assert_eq!(text("1 2").vector2(), Some(Vec2::new(1.0, 2.0)));
        assert_eq!(Value::Number(5.0).flags(), Some(0b101));
        let value = text("Post.A, Post.B ,,Gate");
        let list: Vec<&str> = value.list().collect();
        assert_eq!(list, ["Post.A", "Post.B", "Gate"]);
        assert_eq!(Value::Number(1.0).list().count(), 0);
    }

    const GUARD: &[Field] = &[
        Field::number("Speed", 2.0)
            .range(0.0, 10.0)
            .unit(Unit::MetresPerSecond),
        Field::whole("Lives", 3),
        Field::switch("Armed", true),
        Field::choice("Mood", &["calm", "alert", "angry"], "alert"),
        Field::flags("Team", &["red", "blue"], 0b10),
        Field::color("Tint", Color(255, 0, 0)),
        Field::vector3("Offset", [0.0, 1.0, 0.0]),
        Field::angle("Cone", 90.0),
        Field::text("Label", "guard").about("What the sign says"),
        Field::objects("Round"),
        Field::object("Home"),
    ];

    #[test]
    fn fields_answer_with_the_object_the_setting_or_the_default() {
        let nothing = |_: &str| None;
        let set = Properties(alloc::vec![
            (String::from("Speed"), Value::Number(4.0)),
            (String::from("Mood"), text("angry")),
            (String::from("Tint"), text("0 1 0")),
            (String::from("Armed"), Value::Number(0.0)),
        ]);
        let settings = [("Speed", Value::Number(3.0)), ("Lives", Value::Number(9.0))];
        let fields = Fields {
            properties: &set,
            fields: GUARD,
            settings: &settings,
            lookup: &nothing,
            outer: None,
        };
        // The object's own value wins over the game-wide one, which wins over the default.
        assert_eq!(fields.number("Speed"), 4.0);
        assert_eq!(fields.whole("Lives"), 9);
        assert!(!fields.switch("Armed"));
        assert_eq!(fields.choice("Mood"), 2);
        assert_eq!(fields.text("Mood"), "angry");
        assert_eq!(fields.flags("Team"), 0b10);
        assert_eq!(fields.color("Tint"), Color(0, 255, 0));
        assert_eq!(fields.vector3("Offset"), Vec3::Y);
        assert!((fields.number("Cone") - core::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(fields.text("Label"), "guard");
        assert!(fields.is_set("Speed") && !fields.is_set("Lives"));
        // Undeclared and unset: nothing.
        assert_eq!(fields.number("Weight"), 0.0);
        assert_eq!(fields.text("Weight"), "");
        assert_eq!(fields.entity("Home"), None);
        assert!(fields.entities("Round").is_empty());
        // A choice that is not among the names counts as the default.
        let odd = Properties(alloc::vec![(String::from("Mood"), text("sleepy"))]);
        let fields = Fields {
            properties: &odd,
            fields: GUARD,
            settings: &[],
            lookup: &nothing,
            outer: None,
        };
        assert_eq!(fields.choice("Mood"), 1);
        assert_eq!(fields.number("Speed"), 2.0);
    }

    #[test]
    fn objects_are_found_where_their_names_were_written() {
        let (post, gate) = (Entity::from_raw_u32(1), Entity::from_raw_u32(2));
        let inner = |name: &str| if name == "Post" { post } else { None };
        let outer = |name: &str| if name == "Gate" { gate } else { None };
        let merged = Properties(alloc::vec![
            (String::from("Home"), text("Gate")),
            (String::from("Round"), text("Post, Nowhere")),
        ]);
        let from_marker = Properties(alloc::vec![(String::from("Home"), text("Gate"))]);
        let fields = Fields {
            properties: &merged,
            fields: GUARD,
            settings: &[],
            lookup: &inner,
            outer: Some((&from_marker, &outer)),
        };
        assert_eq!(fields.entity("Home"), gate);
        assert_eq!(fields.entities("Round"), [post.unwrap()]);
    }
}
