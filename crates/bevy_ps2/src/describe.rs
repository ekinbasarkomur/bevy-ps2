//! Writes what a game has registered (its kinds with their fields, and the properties
//! it has described) for the tools: the game's half of `assets/properties.json`.
//!
//! Only in a PC build with the `describe` feature. When the environment names a file
//! in `PS2_PROPS`, the runner calls [`write_if_asked`] in place of running the game:
//! the registrations made while the `App` was built are written there as JSON and the
//! program ends. `./x props <game>` (and every `./x` build) does this and then
//! `tools/props.py` joins the result with the engine's own table
//! (`tools/engine-properties.json`). Rust is where kinds and fields are declared; the
//! file is only how the converter and the Blender add-on get to know them.
use crate::fields::{Asset, Field, FieldType, KindInfo, KindShape, Preset, Unit};
use crate::properties::PropertyComponents;
use bevy_app::App;
use std::fmt::Write;
use std::string::String;

fn quoted(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn number(out: &mut String, value: f32) {
    let value = if value.is_finite() { value } else { 0.0 };
    // (To the nearest hundred-thousandth: 90 degrees kept as radians and turned back
    // is 90 again, not 90.00001.)
    let rounded = (value as f64 * 1e5).round() / 1e5;
    let _ = write!(out, "{rounded}");
}

fn names(out: &mut String, list: &[&str]) {
    out.push('[');
    for (n, name) in list.iter().enumerate() {
        if n > 0 {
            out.push_str(", ");
        }
        quoted(out, name);
    }
    out.push(']');
}

fn type_name(kind: FieldType) -> (&'static str, Option<&'static str>) {
    match kind {
        FieldType::Number => ("number", None),
        FieldType::Whole => ("whole", None),
        FieldType::Switch => ("switch", None),
        FieldType::Text => ("text", None),
        FieldType::Multiline => ("multiline", None),
        FieldType::Choice => ("choice", None),
        FieldType::Flags => ("flags", None),
        FieldType::Color => ("color", None),
        FieldType::ColorAlpha => ("color_alpha", None),
        FieldType::Vector2 => ("vector2", None),
        FieldType::Vector3 => ("vector3", None),
        FieldType::Angle => ("angle", None),
        FieldType::Direction => ("direction", None),
        FieldType::Object => ("object", None),
        FieldType::Mesh => ("mesh", None),
        FieldType::Marker => ("marker", None),
        FieldType::Asset(asset) => (
            "asset",
            Some(match asset {
                Asset::Prop => "prop",
                Asset::Character => "character",
                Asset::Scene => "scene",
                Asset::Level => "level",
                Asset::Texture => "texture",
                Asset::Sound => "sound",
                Asset::Music => "music",
                Asset::Animation => "animation",
                Asset::SpawnPoint => "spawn_point",
                Asset::Kind => "kind",
            }),
        ),
    }
}

fn field(out: &mut String, field: &Field) {
    let (kind, asset) = type_name(field.kind);
    out.push_str("{\"name\": ");
    quoted(out, field.name);
    let _ = write!(out, ", \"type\": \"{kind}\"");
    if let Some(asset) = asset {
        let _ = write!(out, ", \"asset\": \"{asset}\"");
    }
    out.push_str(", \"default\": ");
    match (field.kind, field.preset) {
        (FieldType::Switch, Preset::Number(value)) => {
            out.push_str(if value != 0.0 { "true" } else { "false" })
        }
        (FieldType::Angle, Preset::Number(value)) => number(out, value.to_degrees()),
        (FieldType::Marker, _) => out.push_str("null"),
        (_, Preset::Number(value)) => number(out, value),
        (_, Preset::Text(text)) => quoted(out, text),
        (kind, Preset::Numbers(values)) => {
            let count = match kind {
                FieldType::Vector2 => 2,
                FieldType::ColorAlpha => 4,
                _ => 3,
            };
            out.push('[');
            for (n, value) in values[..count].iter().enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                number(out, *value);
            }
            out.push(']');
        }
    }
    if !field.names.is_empty() {
        out.push_str(", \"choices\": ");
        names(out, field.names);
    }
    let notes = &field.notes;
    out.push_str(", \"about\": ");
    quoted(out, notes.about);
    out.push_str(", \"group\": ");
    quoted(out, notes.group);
    if let Some((min, max)) = notes.range {
        out.push_str(", \"min\": ");
        number(out, min);
        out.push_str(", \"max\": ");
        number(out, max);
    }
    if notes.step > 0.0 {
        out.push_str(", \"step\": ");
        number(out, notes.step);
    }
    let unit = match notes.unit {
        Unit::None => "",
        Unit::Metres => "metres",
        Unit::Seconds => "seconds",
        Unit::MetresPerSecond => "metres_per_second",
        Unit::Degrees => "degrees",
        Unit::DegreesPerSecond => "degrees_per_second",
        Unit::Percent => "percent",
    };
    if !unit.is_empty() && field.kind != FieldType::Angle {
        let _ = write!(out, ", \"unit\": \"{unit}\"");
    }
    if notes.list {
        out.push_str(", \"list\": true");
    }
    if !notes.renamed_from.is_empty() {
        let old: std::vec::Vec<&str> = crate::fields::parts(notes.renamed_from).collect();
        out.push_str(", \"renamed_from\": ");
        names(out, &old);
    }
    if !notes.companion_of.is_empty() {
        out.push_str(", \"companion_of\": ");
        quoted(out, notes.companion_of);
    }
    if !notes.on.is_empty() {
        out.push_str(", \"on\": ");
        quoted(out, notes.on);
    }
    out.push('}');
}

fn fields(out: &mut String, list: &[Field], indent: &str) {
    out.push('[');
    for (n, one) in list.iter().enumerate() {
        out.push_str(if n > 0 { ",\n" } else { "\n" });
        out.push_str(indent);
        field(out, one);
    }
    if !list.is_empty() {
        out.push('\n');
        out.push_str(&indent[2..]);
    }
    out.push(']');
}

/// The game's registrations as JSON: `kind_property`, `kinds`, `properties` (the ones
/// described with `app.describe`), `registered` (the names of every property rule) and
/// `settings` (the game-wide values given with `app.property_default`).
pub fn game_json(rules: Option<&PropertyComponents>) -> String {
    let mut out = String::from("{\n");
    let empty = PropertyComponents::default();
    let rules = rules.unwrap_or(&empty);
    out.push_str(" \"kind_property\": ");
    quoted(&mut out, rules.kind_property());
    out.push_str(",\n \"kinds\": [");
    for (n, (name, list)) in rules.kind_rules().enumerate() {
        out.push_str(if n > 0 { ",\n  {" } else { "\n  {" });
        out.push_str("\"name\": ");
        quoted(&mut out, name);
        let info = rules
            .kinds_about
            .iter()
            .rev()
            .find(|info| info.name == name)
            .copied()
            .unwrap_or(KindInfo::new(name));
        out.push_str(", \"about\": ");
        quoted(&mut out, info.about);
        out.push_str(", \"group\": ");
        quoted(&mut out, info.group);
        if let Some((shape, size)) = info.shape {
            let shape = match shape {
                KindShape::PlainAxes => "PLAIN_AXES",
                KindShape::Arrows => "ARROWS",
                KindShape::SingleArrow => "SINGLE_ARROW",
                KindShape::Circle => "CIRCLE",
                KindShape::Cube => "CUBE",
                KindShape::Sphere => "SPHERE",
                KindShape::Cone => "CONE",
            };
            let _ = write!(out, ", \"shape\": \"{shape}\", \"size\": ");
            number(&mut out, size);
        }
        if let Some(crate::Color(r, g, b)) = info.color {
            out.push_str(", \"color\": [");
            for (n, part) in [r, g, b].into_iter().enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                number(&mut out, part as f32 / 255.0);
            }
            out.push(']');
        }
        if !info.model.is_empty() {
            out.push_str(", \"model\": ");
            quoted(&mut out, info.model);
        }
        out.push_str(", \"fields\": ");
        fields(&mut out, list, "    ");
        out.push('}');
    }
    out.push_str("\n ],\n \"properties\": ");
    fields(&mut out, &rules.described, "   ");
    out.push_str(",\n \"registered\": ");
    let registered: std::vec::Vec<&str> = rules.rule_names().collect();
    names(&mut out, &registered);
    // The game-wide values (`app.property_default`), as they are stored.
    out.push_str(",\n \"settings\": {");
    for (n, (name, value)) in rules.settings.iter().enumerate() {
        out.push_str(if n > 0 { ", " } else { "" });
        quoted(&mut out, name);
        out.push_str(": ");
        match value {
            crate::Value::Number(value) => number(&mut out, *value),
            crate::Value::Text(text) => quoted(&mut out, text),
        }
    }
    out.push_str("}\n}\n");
    out
}

/// If the environment names a file in `PS2_PROPS`: writes the game's registrations
/// there and ends the program.
pub(crate) fn write_if_asked(app: &App) {
    let Ok(path) = std::env::var("PS2_PROPS") else {
        return;
    };
    let json = game_json(app.world().get_resource::<PropertyComponents>());
    match std::fs::write(&path, json) {
        Ok(()) => std::process::exit(0),
        Err(error) => {
            std::eprintln!("describe: could not write the list of properties: {error}");
            std::process::exit(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::properties::PropertyApp;
    use crate::{Color, Fields};

    const GUARD: &[Field] = &[
        Field::number("Speed", 2.0)
            .range(0.0, 10.0)
            .step(0.5)
            .unit(Unit::MetresPerSecond)
            .group("Patrol")
            .about("How fast it \"walks\""),
        Field::angle("Cone", 90.0).range(0.0, 180.0),
        Field::choice("Mood", &["calm", "alert"], "calm"),
        Field::flags("Team", &["red", "blue"], 2),
        Field::color("Tint", Color(255, 0, 0)),
        Field::objects("Round").renamed_from("Path, Route"),
        Field::asset("Step", Asset::Sound, "sounds/step"),
        Field::switch("Armed", true),
    ];

    #[test]
    fn the_registrations_as_json() {
        let mut app = App::new();
        app.kind("Guard", GUARD, |_, _: &Fields| {})
            .describe_kind(
                KindInfo::new("Guard")
                    .about("A bot")
                    .group("Bots")
                    .shape(KindShape::Cone, 1.5)
                    .color(Color(255, 0, 0))
                    .model("CH_Guard"),
            )
            .property_with("Points", |value, _| value.number().map(|_| crate::NoFog))
            .describe(Field::whole("Points", 10).range(0.0, 100.0))
            .describe(Field::text("Team", "").companion_of("Points"));
        let json = game_json(app.world().get_resource::<PropertyComponents>());
        for part in [
            r#""kind_property": "Kind""#,
            r#"{"name": "Guard", "about": "A bot", "group": "Bots", "shape": "CONE", "size": 1.5, "color": [1, 0, 0], "model": "CH_Guard", "fields": ["#,
            r#"{"name": "Speed", "type": "number", "default": 2, "about": "How fast it \"walks\"", "group": "Patrol", "min": 0, "max": 10, "step": 0.5, "unit": "metres_per_second"}"#,
            r#"{"name": "Cone", "type": "angle", "default": 90, "about": "", "group": "", "min": 0, "max": 180}"#,
            r#"{"name": "Mood", "type": "choice", "default": "calm", "choices": ["calm", "alert"], "about": "", "group": ""}"#,
            r#"{"name": "Team", "type": "flags", "default": 2, "choices": ["red", "blue"]"#,
            r#"{"name": "Tint", "type": "color", "default": [1, 0, 0]"#,
            r#"{"name": "Round", "type": "object", "default": "", "about": "", "group": "", "list": true, "renamed_from": ["Path", "Route"]}"#,
            r#"{"name": "Step", "type": "asset", "asset": "sound", "default": "sounds/step""#,
            r#"{"name": "Armed", "type": "switch", "default": true"#,
            r#"{"name": "Points", "type": "whole", "default": 10, "about": "", "group": "", "min": 0, "max": 100}"#,
            r#""companion_of": "Points"}"#,
            r#""registered": ["Points"]"#,
        ] {
            assert!(json.contains(part), "{part}\n{json}");
        }
        // Nothing registered: still a whole file.
        let none = game_json(None);
        assert!(none.contains("\"kinds\": [\n ]") && none.contains("\"registered\": []"));
    }
}
