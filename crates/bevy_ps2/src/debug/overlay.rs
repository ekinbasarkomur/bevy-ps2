//! The overlay: where the frame's time went, as bars, and a few counts.
use crate::Color;
use crate::render::FrameStats;
use crate::ui::{Anchor, SafeArea};
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use core::fmt::Write;
use ps2_gs::{Font, Packet, Screen};

/// Bars the overlay shows: the whole frame's work, then its parts.
pub const PHASES: usize = 9;

/// What each bar is called on screen.
const NAMES: [&str; PHASES] = [
    "WORK", "EARLY", "UPDATE", "LATE", "COLLECT", "CPU 3D", "VU SEND", "VU WAIT", "DRAW 2D",
];

/// Lines of text under the bars.
const LINES: i32 = 6;
/// Height of a row (a bar or a line of text) and the room round the panel's contents.
const ROW: i32 = 9;
const PAD: i32 = 4;
/// Widths: the names, the bars' track, the numbers.
const NAME_WIDTH: i32 = 7 * 8;
const TRACK: i32 = 120;
const NUMBER_WIDTH: i32 = 5 * 8;
/// Where on the track the budget line is: a frame that takes exactly its budget fills
/// the bar to here, and there is room to show one that takes a quarter more.
const BUDGET_AT: i32 = 96;
const WIDTH: i32 = PAD + NAME_WIDTH + PAD + TRACK + PAD + NUMBER_WIDTH + PAD;
const HEIGHT: i32 = PAD + (PHASES as i32 + LINES) * ROW + PAD;

/// The time a frame may take, in microseconds, on a screen this many pixels high:
/// 20 ms at 50 Hz (PAL, 512 lines), 16.7 ms at 60 Hz (NTSC, 448 lines).
pub(crate) fn budget_micros(screen_height: u32) -> u32 {
    if screen_height == 512 { 20_000 } else { 16_667 }
}

/// How many pixels long the bar for `micros` is, on a track `track` pixels long whose
/// `budget_at`-th pixel stands for `budget` microseconds. Something that took any time
/// at all shows at least one pixel; nothing is longer than the track.
pub(crate) fn bar_pixels(micros: u32, budget: u32, budget_at: i32, track: i32) -> i32 {
    if micros == 0 || budget == 0 {
        return 0;
    }
    let pixels = micros as u64 * budget_at as u64 / budget as u64;
    (pixels.min(track as u64) as i32).max(1)
}

/// The nine times the bars show, in the order of the bars, from the engine's
/// measurements.
pub(crate) fn phase_micros(stats: &FrameStats) -> [u32; PHASES] {
    let profile = &stats.profile;
    [
        stats.work_micros,
        profile.early_micros,
        profile.update_micros,
        profile.late_micros,
        profile.collect_micros,
        profile.cpu_micros,
        profile.vu1_queue_micros,
        profile.vu1_wait_micros,
        stats.draw_2d_micros,
    ]
}

/// What the overlay last showed, for a game or a test that wants the numbers themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OverlayReadout {
    /// The panel on the screen, in pixels from the top left: (left, top, right, bottom).
    pub rect: (i32, i32, i32, i32),
    /// Microseconds each bar stands for: the frame's whole work, then
    /// [`Profile`](crate::Profile)'s `early`, `update`, `late`, `collect`, `cpu`,
    /// `vu1_queue` and `vu1_wait`, then `draw_2d_micros`.
    pub micros: [u32; PHASES],
    /// How long each bar was drawn, in pixels.
    pub bars: [i32; PHASES],
    /// The time a frame may take: 20 000 at 50 Hz, 16 667 at 60 Hz.
    pub budget_micros: u32,
    /// 3D triangles handed to the graphics hardware in the last frame.
    pub triangles: u32,
    /// Meshes drawn by the vector unit, cut on the CPU, and skipped as out of view.
    pub vu1_meshes: u32,
    /// Meshes cut on the CPU.
    pub cpu_meshes: u32,
    /// Meshes skipped as out of view.
    pub culled_meshes: u32,
    /// Bytes of memory the game has allocated, and the most it ever had.
    pub heap_used: usize,
    /// The most bytes of memory the game ever had allocated.
    pub heap_peak: usize,
    /// Kilobytes of video memory free for textures.
    pub vram_free_kb: u32,
    /// Entities there are (not counting the ones Bevy keeps its resources on).
    pub entities: u32,
    /// How many different make-ups of entity there are: Bevy's archetypes, those of
    /// its resources included.
    pub archetypes: u32,
    /// Microseconds the frame before spent on debug drawing, this overlay included.
    pub cost_micros: u32,
}

impl OverlayReadout {
    /// Where bar number `phase`'s track is on the screen, in pixels from the top left:
    /// (left, top, right, bottom). The bar grows from the left.
    pub fn track(&self, phase: usize) -> (i32, i32, i32, i32) {
        let left = self.rect.0 + PAD + NAME_WIDTH + PAD;
        let top = self.rect.1 + PAD + phase as i32 * ROW;
        (left, top, left + TRACK, top + ROW - 1)
    }

    /// The column of pixels the budget line is in.
    pub fn budget_x(&self) -> i32 {
        self.rect.0 + PAD + NAME_WIDTH + PAD + BUDGET_AT
    }
}

/// The overlay: a panel with one bar for each part of the frame's time against the
/// time a frame may take, and counts of triangles, meshes, memory and entities.
/// Added by [`DebugPlugin`](crate::DebugPlugin); hidden until `shown` is set or the
/// button combination of [`DebugKeys`](crate::DebugKeys) is pressed.
///
/// Hidden, it costs one look at `shown` a frame. It is drawn straight to the screen
/// after everything else, without entities of its own, so it changes none of the
/// counts it shows.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct DebugOverlay {
    /// Whether the overlay is drawn. False by default.
    pub shown: bool,
    /// Where on the screen the panel is; inside the [`SafeArea`] unless the anchor says
    /// otherwise. The default is the top left.
    pub anchor: Anchor,
    pub(crate) readout: OverlayReadout,
}

impl Default for DebugOverlay {
    fn default() -> Self {
        DebugOverlay {
            shown: false,
            anchor: Anchor::TOP_LEFT,
            readout: OverlayReadout::default(),
        }
    }
}

impl DebugOverlay {
    /// The colours it is drawn in: the panel, a bar's empty track, the bars, the bar
    /// of a frame that took too long, and the budget line.
    pub const PANEL: Color = ps2_gs::Rgb(16, 16, 32);
    /// The colour of a bar's empty track.
    pub const TRACK: Color = ps2_gs::Rgb(48, 48, 72);
    /// The colour of the bars.
    pub const BAR: Color = ps2_gs::Rgb(64, 208, 96);
    /// The colour of the bar of a frame that took too long.
    pub const OVER: Color = ps2_gs::Rgb(240, 64, 48);
    /// The colour of the budget line.
    pub const BUDGET: Color = ps2_gs::Rgb(255, 255, 255);
    const INK: Color = ps2_gs::Rgb(232, 232, 232);

    /// The panel's width and height in pixels.
    pub const SIZE: (i32, i32) = (WIDTH, HEIGHT);

    /// What it showed when it was last drawn. All zeros until it has been shown.
    pub fn readout(&self) -> &OverlayReadout {
        &self.readout
    }

    /// The panel's top left corner on a screen of `screen` pixels.
    pub(crate) fn corner(&self, screen: Vec2, safe: SafeArea) -> (i32, i32) {
        // The panel hangs down and to the right from its own point.
        let (width, height) = (WIDTH as f32, HEIGHT as f32);
        let at = self
            .anchor
            .position(screen, safe, Vec2::new(0.0, -height), Vec2::new(width, 0.0));
        (
            (screen.x / 2.0 + at.x) as i32,
            (screen.y / 2.0 - at.y) as i32,
        )
    }

    /// Draws the panel and notes what it shows.
    pub(crate) fn draw(
        &mut self,
        screen: &Screen,
        packet: &mut Packet,
        font: &Font,
        safe: SafeArea,
        numbers: OverlayReadout,
    ) {
        let size = Vec2::new(screen.width as f32, screen.height as f32);
        let (left, top) = self.corner(size, safe);
        let mut readout = OverlayReadout {
            rect: (left, top, left + WIDTH, top + HEIGHT),
            ..numbers
        };
        screen.rect(packet, left, top, left + WIDTH, top + HEIGHT, Self::PANEL);
        let budget = readout.budget_micros;
        for phase in 0..PHASES {
            let micros = readout.micros[phase];
            let (x0, y0, x1, y1) = readout.track(phase);
            let pixels = bar_pixels(micros, budget, BUDGET_AT, TRACK);
            readout.bars[phase] = pixels;
            screen.rect(packet, x0, y0, x1, y1, Self::TRACK);
            if pixels > 0 {
                let color = if micros > budget {
                    Self::OVER
                } else {
                    Self::BAR
                };
                screen.rect(packet, x0, y0, x0 + pixels, y1, color);
            }
            font.draw(screen, packet, NAMES[phase], left + PAD, y0, 1, Self::INK);
            // Milliseconds with one decimal: "12.3".
            let mut number = Line::default();
            let tenths = (micros + 50) / 100;
            let _ = write!(number, "{:>3}.{}", tenths / 10, tenths % 10);
            font.draw(screen, packet, number.text(), x1 + PAD, y0, 1, Self::INK);
        }
        // The budget line, down all the bars.
        let (x, first, last) = (
            readout.budget_x(),
            readout.track(0).1,
            readout.track(PHASES - 1).3,
        );
        screen.rect(packet, x, first, x + 1, last, Self::BUDGET);
        let mut y = top + PAD + PHASES as i32 * ROW;
        let mut line = |text: core::fmt::Arguments| {
            let mut buffer = Line::default();
            let _ = buffer.write_fmt(text);
            font.draw(screen, packet, buffer.text(), left + PAD, y, 1, Self::INK);
            y += ROW;
        };
        let r = &readout;
        line(format_args!("TRIANGLES {}", r.triangles));
        line(format_args!(
            "MESH VU {} CPU {} OUT {}",
            r.vu1_meshes, r.cpu_meshes, r.culled_meshes
        ));
        line(format_args!(
            "HEAP {}K PEAK {}K",
            r.heap_used / 1024,
            r.heap_peak / 1024
        ));
        line(format_args!("VIDEO MEMORY FREE {}K", r.vram_free_kb));
        line(format_args!(
            "ENTITIES {} KINDS {}",
            r.entities, r.archetypes
        ));
        line(format_args!("DEBUG DRAWING {} US", r.cost_micros));
        self.readout = readout;
    }
}

/// One line of the overlay's text, put together without allocating: as many characters
/// as fit across the panel, the rest left out.
struct Line {
    len: usize,
    bytes: [u8; Line::MOST],
}

impl Default for Line {
    fn default() -> Self {
        Line {
            len: 0,
            bytes: [0; Line::MOST],
        }
    }
}

impl Line {
    const MOST: usize = ((WIDTH - 2 * PAD) / 8) as usize;

    fn text(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl Write for Line {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for byte in text.bytes().filter(u8::is_ascii) {
            if self.len == Line::MOST {
                break;
            }
            self.bytes[self.len] = byte;
            self.len += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_is_as_long_as_its_share_of_the_budget() {
        // Half the budget: half way to the budget line. All of it: on the line.
        assert_eq!(bar_pixels(10_000, 20_000, 96, 120), 48);
        assert_eq!(bar_pixels(20_000, 20_000, 96, 120), 96);
        assert_eq!(bar_pixels(16_667, 16_667, 96, 120), 96);
        // Over the budget it passes the line, and stops at the end of the track.
        assert_eq!(bar_pixels(22_500, 20_000, 96, 120), 108);
        assert_eq!(bar_pixels(25_000, 20_000, 96, 120), 120);
        assert_eq!(bar_pixels(u32::MAX, 20_000, 96, 120), 120);
        // Nothing is nothing; next to nothing still shows.
        assert_eq!(bar_pixels(0, 20_000, 96, 120), 0);
        assert_eq!(bar_pixels(3, 20_000, 96, 120), 1);
        assert_eq!(bar_pixels(100, 0, 96, 120), 0);
    }

    #[test]
    fn the_budget_is_the_tv_frame() {
        assert_eq!(budget_micros(512), 20_000);
        assert_eq!(budget_micros(448), 16_667);
    }

    #[test]
    fn the_panel_stays_inside_the_safe_area() {
        let (screen, safe) = (Vec2::new(640.0, 512.0), SafeArea::default());
        let mut overlay = DebugOverlay::default();
        assert_eq!(overlay.corner(screen, safe), (32, 24));
        overlay.anchor = Anchor::BOTTOM_RIGHT;
        assert_eq!(
            overlay.corner(screen, safe),
            (640 - 32 - WIDTH, 512 - 24 - HEIGHT)
        );
        overlay.anchor = Anchor::TOP_RIGHT.edge();
        assert_eq!(overlay.corner(screen, safe), (640 - WIDTH, 0));
        // On the shorter NTSC screen too.
        overlay.anchor = Anchor::BOTTOM_LEFT;
        let ntsc = Vec2::new(640.0, 448.0);
        assert_eq!(overlay.corner(ntsc, safe), (32, 448 - 24 - HEIGHT));
    }

    #[test]
    fn the_tracks_are_inside_the_panel_and_one_under_another() {
        let readout = OverlayReadout {
            rect: (32, 24, 32 + WIDTH, 24 + HEIGHT),
            ..Default::default()
        };
        let mut bottom = readout.rect.1;
        for phase in 0..PHASES {
            let (x0, y0, x1, y1) = readout.track(phase);
            assert!(x0 > readout.rect.0 && x1 < readout.rect.2);
            assert!(y0 >= bottom && y1 > y0 && y1 < readout.rect.3);
            bottom = y1;
        }
        let x = readout.budget_x();
        assert!(x > readout.track(0).0 && x < readout.track(0).2);
    }

    #[test]
    fn a_line_of_text_keeps_what_fits() {
        let mut line = Line::default();
        let _ = write!(line, "HEAP {}K PEAK {}K", 1234, 5678);
        assert_eq!(line.text(), "HEAP 1234K PEAK 5678K");
        let mut line = Line::default();
        for _ in 0..20 {
            let _ = write!(line, "0123456789");
        }
        assert_eq!(line.text().len(), Line::MOST);
    }
}
