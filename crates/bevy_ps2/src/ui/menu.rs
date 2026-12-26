//! Menus worked with the d-pad: which item has the focus, moving it, changing values.
//!
//! A [`Menu`] is an entity whose children are its [`MenuItem`]s, in the order they were
//! added. The plugin places the items under the menu, writes each one's [`Text`] (its
//! label, its value, and whether the focus is on it) and sends a message when the
//! player chooses a button, changes a value or goes back.
use super::{Dir, Pressed};
use crate::Color;
use crate::render::{Parallax, Text};
use alloc::string::String;
use bevy_ecs::hierarchy::Children;
use bevy_ecs::message::{Message, MessageWriter};
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_transform::components::Transform;
use core::fmt::Write;

/// How a menu's items look.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MenuStyle {
    /// The size of the text an item is given if it has none: see [`Text::scale`].
    pub scale: i32,
    /// The colour of an item, and of the item the focus is on.
    pub plain: Color,
    /// The colour of the item the focus is on.
    pub focused: Color,
    /// Written before and after the item the focus is on; `("", "")` for nothing.
    pub marks: (&'static str, &'static str),
}

impl Default for MenuStyle {
    fn default() -> Self {
        MenuStyle {
            scale: 2,
            plain: ps2_gs::Rgb(150, 156, 200),
            focused: ps2_gs::Rgb(255, 232, 150),
            marks: ("* ", " *"),
        }
    }
}

/// A menu: its children that have a [`MenuItem`] are its items, the first at the menu's
/// own place and the others below it (and beside it, with more than one column).
///
/// Every field may be changed at any time. Set `focus` to move the focus from code, and
/// `active` to false while another menu or a [`TextBox`](super::TextBox) has the
/// controller.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[require(Transform)]
pub struct Menu {
    /// Which item the focus is on, counted from 0.
    pub focus: usize,
    /// Items in a row. 1 is a list: up and down move, left and right change values.
    /// With more, left and right move too (on an item that has no value).
    pub columns: usize,
    /// Rows shown at once; 0 = all of them. A menu with more rows than this scrolls to
    /// keep the focus in view.
    pub rows: usize,
    /// The first row shown. The plugin sets it; read it to draw "more above" arrows.
    pub scroll: usize,
    /// Past the last item the focus goes round to the first (true) or stops (false).
    pub wrap: bool,
    /// Whether the menu listens to the controller.
    pub active: bool,
    /// Pixels from one column to the next and from one row to the next.
    pub spacing: Vec2,
    /// How the items look: text size, colours, the marks round the focused item.
    pub style: MenuStyle,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            focus: 0,
            columns: 1,
            rows: 0,
            scroll: 0,
            wrap: true,
            active: true,
            spacing: Vec2::new(160.0, 40.0),
            style: MenuStyle::default(),
        }
    }
}

impl Menu {
    /// A list of items `row_height` pixels apart.
    pub fn list(row_height: f32) -> Self {
        Menu {
            spacing: Vec2::new(0.0, row_height),
            ..Menu::default()
        }
    }

    /// A grid of items, `columns` to a row, `spacing` pixels apart.
    pub fn grid(columns: usize, spacing: Vec2) -> Self {
        Menu {
            columns: columns.max(1),
            spacing,
            ..Menu::default()
        }
    }

    /// The same menu showing `rows` rows at a time: it scrolls if it has more.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// The same menu with this look.
    pub fn style(mut self, style: MenuStyle) -> Self {
        self.style = style;
        self
    }

    /// The same menu with a focus that stops at the first and last item.
    pub fn no_wrap(mut self) -> Self {
        self.wrap = false;
        self
    }
}

/// What kind of item a [`MenuItem`] is, with its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Widget {
    /// Confirm chooses it: [`MenuChosen`].
    Button,
    /// On or off; confirm, left and right switch it: [`MenuChanged`] with 1 or 0.
    Toggle(bool),
    /// A number from `min` to `max`; left and right change it by `step`:
    /// [`MenuChanged`] with the new value.
    Slider {
        /// The number it holds now.
        value: i32,
        /// The smallest number it can hold.
        min: i32,
        /// The largest number it can hold.
        max: i32,
        /// How much one push to the left or right changes it.
        step: i32,
    },
}

impl Widget {
    /// A push to the left (−1) or the right (1): the new value, if that changed it.
    fn nudge(&mut self, way: i32) -> Option<i32> {
        match self {
            Widget::Button => None,
            Widget::Toggle(on) => {
                *on = !*on;
                Some(*on as i32)
            }
            Widget::Slider {
                value,
                min,
                max,
                step,
            } => {
                let next = value
                    .saturating_add(way * *step)
                    .clamp(*min, (*max).max(*min));
                (next != *value).then(|| {
                    *value = next;
                    next
                })
            }
        }
    }
}

/// One item of a [`Menu`]: spawn it as a child of the menu's entity. The plugin gives it
/// a [`Text`] in the menu's style (or uses the one it has, keeping its size) and
/// rewrites that text when the label, the value or the focus changes: `PLAY`,
/// `MUSIC < ON >`, `VOLUME < 7 >`.
#[derive(Component, Clone, Debug)]
#[require(Transform)]
pub struct MenuItem {
    /// The item's words, written before its value.
    pub label: String,
    /// What kind of item it is, and the value it holds.
    pub widget: Widget,
    /// Its place in the menu, set by the plugin.
    index: usize,
    /// What its text was last written for: (has the focus, is in view).
    drawn: Option<(bool, bool)>,
}

impl MenuItem {
    fn new(label: impl Into<String>, widget: Widget) -> Self {
        MenuItem {
            label: label.into(),
            widget,
            index: 0,
            drawn: None,
        }
    }

    /// An item to choose.
    pub fn button(label: impl Into<String>) -> Self {
        Self::new(label, Widget::Button)
    }

    /// An item that is on or off.
    pub fn toggle(label: impl Into<String>, on: bool) -> Self {
        Self::new(label, Widget::Toggle(on))
    }

    /// An item with a number from `min` to `max`, changed one at a time.
    pub fn slider(label: impl Into<String>, value: i32, min: i32, max: i32) -> Self {
        Self::new(
            label,
            Widget::Slider {
                value: value.clamp(min, max.max(min)),
                min,
                max,
                step: 1,
            },
        )
    }

    /// The same slider changed by `step` at a time.
    pub fn step(mut self, by: i32) -> Self {
        if let Widget::Slider { step, .. } = &mut self.widget {
            *step = by;
        }
        self
    }

    /// Its place in the menu, counted from 0 (0 until the menu has first been shown).
    pub fn index(&self) -> usize {
        self.index
    }

    /// A slider's number; 1 or 0 for a toggle; 0 for a button.
    pub fn value(&self) -> i32 {
        match self.widget {
            Widget::Button => 0,
            Widget::Toggle(on) => on as i32,
            Widget::Slider { value, .. } => value,
        }
    }

    /// Whether a toggle is on.
    pub fn is_on(&self) -> bool {
        self.widget == Widget::Toggle(true)
    }

    /// Writes the item's words as the menu shows them.
    fn write(&self, out: &mut String, focused: bool, marks: (&str, &str)) {
        out.clear();
        if focused {
            out.push_str(marks.0);
        }
        out.push_str(&self.label);
        let gap = if self.label.is_empty() { "" } else { " " };
        // Writing to a `String` cannot fail.
        let _ = match self.widget {
            Widget::Button => Ok(()),
            Widget::Toggle(true) => write!(out, "{gap}< ON >"),
            Widget::Toggle(false) => write!(out, "{gap}< OFF >"),
            Widget::Slider { value, .. } => write!(out, "{gap}< {value} >"),
        };
        if focused {
            out.push_str(marks.1);
        }
    }
}

/// The player chose a button: confirm was pressed with the focus on it.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuChosen {
    /// The menu's entity.
    pub menu: Entity,
    /// The chosen item's entity.
    pub item: Entity,
    /// The item's place in the menu.
    pub index: usize,
}

/// The player changed a toggle (`value` 1 or 0) or a slider (its new number).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuChanged {
    /// The menu's entity.
    pub menu: Entity,
    /// The changed item's entity.
    pub item: Entity,
    /// The item's place in the menu.
    pub index: usize,
    /// The new value: 1 or 0 for a toggle, the number for a slider.
    pub value: i32,
}

/// The player pressed back while this menu was active.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuBack {
    /// The menu's entity.
    pub menu: Entity,
}

/// Where the focus goes from `focus` in a menu of `count` items, `columns` to a row.
pub(crate) fn move_focus(
    focus: usize,
    count: usize,
    columns: usize,
    dir: Dir,
    wrap: bool,
) -> usize {
    if count == 0 {
        return 0;
    }
    let columns = columns.max(1);
    let focus = focus.min(count - 1);
    let (row, column) = (focus / columns, focus % columns);
    let last_row = (count - 1) / columns;
    // The item in this row and column, or the last one if the row stops short of it.
    let at = |row: usize, column: usize| (row * columns + column).min(count - 1);
    match dir {
        Dir::Up if row > 0 => focus - columns,
        Dir::Up if wrap => at(last_row, column),
        Dir::Down if row < last_row => at(row + 1, column),
        Dir::Down if wrap => column,
        Dir::Left if column > 0 => focus - 1,
        Dir::Left if wrap => at(row, columns - 1),
        Dir::Right if column + 1 < columns && focus + 1 < count => focus + 1,
        Dir::Right if wrap => row * columns,
        _ => focus,
    }
}

/// The first row to show so that `row` is among the `shown` rows in view (0 = all are).
pub(crate) fn scroll_to(scroll: usize, row: usize, shown: usize, rows: usize) -> usize {
    if shown == 0 || rows <= shown {
        return 0;
    }
    let scroll = if row < scroll {
        row
    } else if row >= scroll + shown {
        row + 1 - shown
    } else {
        scroll
    };
    scroll.min(rows - shown)
}

/// Moves the focus, changes values and sends the messages, for every active menu.
pub(crate) fn navigate(
    pressed: Res<Pressed>,
    mut menus: Query<(Entity, &mut Menu, &Children)>,
    mut items: Query<&mut MenuItem>,
    mut chosen: MessageWriter<MenuChosen>,
    mut changed: MessageWriter<MenuChanged>,
    mut back: MessageWriter<MenuBack>,
) {
    if pressed.step.is_none() && !pressed.confirm && !pressed.back {
        return;
    }
    for (menu, mut state, children) in &mut menus {
        if !state.active {
            continue;
        }
        if pressed.back {
            back.write(MenuBack { menu });
        }
        let count = children
            .iter()
            .filter(|child| items.contains(*child))
            .count();
        if count == 0 {
            continue;
        }
        let focus = state.focus.min(count - 1);
        let Some(item) = children
            .iter()
            .filter(|child| items.contains(*child))
            .nth(focus)
        else {
            continue;
        };
        let Ok(mut focused) = items.get_mut(item) else {
            continue;
        };
        let has_value = focused.widget != Widget::Button;
        let mut next = focus;
        let mut value = None;
        match pressed.step {
            Some(Dir::Left) if has_value => {
                value = focused.bypass_change_detection().widget.nudge(-1)
            }
            Some(Dir::Right) if has_value => {
                value = focused.bypass_change_detection().widget.nudge(1)
            }
            Some(dir) => next = move_focus(focus, count, state.columns, dir, state.wrap),
            None => {}
        }
        if pressed.confirm {
            match focused.widget {
                Widget::Button => {
                    chosen.write(MenuChosen {
                        menu,
                        item,
                        index: focus,
                    });
                }
                Widget::Toggle(_) => value = focused.bypass_change_detection().widget.nudge(1),
                Widget::Slider { .. } => {}
            }
        }
        if let Some(value) = value {
            // Marks the item as changed, so that its text is written again.
            focused.set_changed();
            changed.write(MenuChanged {
                menu,
                item,
                index: focus,
                value,
            });
        }
        if next != state.focus {
            state.focus = next;
        }
    }
}

/// Places every menu's items and writes the text of those that changed.
pub(crate) fn show(
    mut commands: Commands,
    mut menus: Query<(&mut Menu, &Children, Option<&Parallax>)>,
    mut items: Query<(&mut MenuItem, &mut Transform, Option<&mut Text>)>,
) {
    for (mut menu, children, parallax) in &mut menus {
        let count = children
            .iter()
            .filter(|child| items.contains(*child))
            .count();
        if count == 0 {
            continue;
        }
        let columns = menu.columns.max(1);
        let focus = menu.focus.min(count - 1);
        let scroll = scroll_to(
            menu.scroll,
            focus / columns,
            menu.rows,
            count.div_ceil(columns),
        );
        if menu.focus != focus {
            menu.focus = focus;
        }
        if menu.scroll != scroll {
            menu.scroll = scroll;
        }
        let mut index = 0;
        for child in children.iter() {
            let Ok((mut item, mut transform, text)) = items.get_mut(child) else {
                continue;
            };
            let (row, column) = (index / columns, index % columns);
            let visible = menu.rows == 0 || (row >= scroll && row < scroll + menu.rows);
            let focused = index == focus;
            // A row out of view keeps its place in the list; only its words go.
            let shown_row = row as f32 - scroll as f32;
            let (x, y) = (column as f32 * menu.spacing.x, -shown_row * menu.spacing.y);
            if transform.translation.x != x || transform.translation.y != y {
                transform.translation.x = x;
                transform.translation.y = y;
            }
            let stale = item.is_changed() || item.drawn != Some((focused, visible));
            // (Our own notes on the item are not a change to it.)
            let item = item.bypass_change_detection();
            item.index = index;
            index += 1;
            if !stale {
                continue;
            }
            // A new item follows the camera as its menu does (an anchored menu stays put).
            if item.drawn.is_none()
                && let Some(parallax) = parallax
            {
                commands.entity(child).insert(*parallax);
            }
            item.drawn = Some((focused, visible));
            let color = if focused {
                menu.style.focused
            } else {
                menu.style.plain
            };
            match text {
                Some(mut text) => {
                    if visible {
                        item.write(&mut text.text, focused, menu.style.marks);
                    } else {
                        text.text.clear();
                    }
                    text.color = color;
                }
                None => {
                    let mut words = String::new();
                    if visible {
                        item.write(&mut words, focused, menu.style.marks);
                    }
                    commands
                        .entity(child)
                        .insert(Text::new(words, menu.style.scale, color));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_focus_moves_through_a_list_and_wraps_or_stops() {
        assert_eq!(move_focus(0, 3, 1, Dir::Down, true), 1);
        assert_eq!(move_focus(2, 3, 1, Dir::Down, true), 0);
        assert_eq!(move_focus(0, 3, 1, Dir::Up, true), 2);
        assert_eq!(move_focus(2, 3, 1, Dir::Down, false), 2);
        assert_eq!(move_focus(0, 3, 1, Dir::Up, false), 0);
        // A list has nowhere to go sideways.
        assert_eq!(move_focus(1, 3, 1, Dir::Left, true), 1);
        assert_eq!(move_focus(1, 3, 1, Dir::Right, false), 1);
        // No items, or a focus past the end.
        assert_eq!(move_focus(4, 0, 1, Dir::Down, true), 0);
        assert_eq!(move_focus(9, 3, 1, Dir::Up, true), 1);
    }

    #[test]
    fn the_focus_moves_through_a_grid() {
        // Seven items, three to a row:   0 1 2 / 3 4 5 / 6
        assert_eq!(move_focus(0, 7, 3, Dir::Right, true), 1);
        assert_eq!(move_focus(2, 7, 3, Dir::Right, true), 0);
        assert_eq!(move_focus(2, 7, 3, Dir::Right, false), 2);
        assert_eq!(move_focus(3, 7, 3, Dir::Left, true), 5);
        assert_eq!(move_focus(1, 7, 3, Dir::Down, true), 4);
        // Down from 4 or 5: the last row stops short, so the last item.
        assert_eq!(move_focus(4, 7, 3, Dir::Down, true), 6);
        assert_eq!(move_focus(6, 7, 3, Dir::Down, true), 0);
        assert_eq!(move_focus(6, 7, 3, Dir::Down, false), 6);
        assert_eq!(move_focus(1, 7, 3, Dir::Up, true), 6);
        assert_eq!(move_focus(0, 7, 3, Dir::Up, true), 6);
        // The last row has one item: right and left stay on it.
        assert_eq!(move_focus(6, 7, 3, Dir::Right, true), 6);
        assert_eq!(move_focus(6, 7, 3, Dir::Left, true), 6);
    }

    #[test]
    fn a_long_list_scrolls_to_keep_the_focus_in_view() {
        // Eight rows, three in view.
        assert_eq!(scroll_to(0, 0, 3, 8), 0);
        assert_eq!(scroll_to(0, 2, 3, 8), 0);
        assert_eq!(scroll_to(0, 3, 3, 8), 1);
        assert_eq!(scroll_to(1, 7, 3, 8), 5);
        assert_eq!(scroll_to(5, 4, 3, 8), 4);
        assert_eq!(scroll_to(5, 0, 3, 8), 0);
        // Everything fits, or nothing is cut off: no scrolling.
        assert_eq!(scroll_to(2, 2, 3, 3), 0);
        assert_eq!(scroll_to(2, 5, 0, 8), 0);
        // The list got shorter under a scrolled view.
        assert_eq!(scroll_to(5, 3, 3, 4), 1);
    }

    #[test]
    fn a_slider_steps_between_its_ends() {
        let mut slider = MenuItem::slider("VOLUME", 7, 0, 10).step(2).widget;
        assert_eq!(slider.nudge(1), Some(9));
        assert_eq!(slider.nudge(1), Some(10));
        assert_eq!(slider.nudge(1), None);
        assert_eq!(slider.nudge(-1), Some(8));
        let mut low = MenuItem::slider("", -3, -3, 3).widget;
        assert_eq!(low.nudge(-1), None);
        assert_eq!(low.nudge(1), Some(-2));
        // A value outside its ends is brought inside when the slider is made.
        assert_eq!(MenuItem::slider("", 50, 0, 10).value(), 10);
    }

    #[test]
    fn a_toggle_switches_either_way() {
        let mut toggle = Widget::Toggle(false);
        assert_eq!(toggle.nudge(-1), Some(1));
        assert_eq!(toggle.nudge(-1), Some(0));
        assert_eq!(Widget::Button.nudge(1), None);
    }

    #[test]
    fn items_are_written_with_their_value_and_the_focus() {
        let mut out = String::new();
        let marks = ("* ", " *");
        MenuItem::button("PLAY").write(&mut out, true, marks);
        assert_eq!(out, "* PLAY *");
        MenuItem::button("PLAY").write(&mut out, false, marks);
        assert_eq!(out, "PLAY");
        MenuItem::toggle("MUSIC", true).write(&mut out, false, marks);
        assert_eq!(out, "MUSIC < ON >");
        MenuItem::toggle("MUSIC", false).write(&mut out, true, ("", ""));
        assert_eq!(out, "MUSIC < OFF >");
        MenuItem::slider("VOLUME", 7, 0, 10).write(&mut out, true, marks);
        assert_eq!(out, "* VOLUME < 7 > *");
        MenuItem::slider("", -2, -5, 5).write(&mut out, false, marks);
        assert_eq!(out, "< -2 >");
    }
}
