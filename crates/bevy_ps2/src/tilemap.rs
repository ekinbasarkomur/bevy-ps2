//! Tile maps: a level drawn from a grid of small pictures out of one texture.
//!
//! A [`TileMap`] holds one number per cell: 0 for nothing, `n` for frame `n - 1` of its
//! [`SpriteSheet`]. The numbers are allocated once, when the map is made. Each frame the
//! renderer sends only the tiles that are on screen, as one run of sprites.
use crate::Color;
use crate::jobs;
use crate::render::{PACKET_LIMIT, Place, half, half_color, placed};
use crate::sheet::SpriteSheet;
use crate::store::Store;
use alloc::vec;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Vec2, Vec3};
use bevy_platform::sync::Arc;
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::{Packet, Screen, Texture};

/// The highest tile number a map can hold.
pub const MAX_TILE: u16 = 1023;
/// The most cells a map can have (for example 256 by 256).
pub const MAX_CELLS: usize = 65536;

/// A grid of tiles from one texture.
///
/// The entity's `Transform` places the map's **top-left corner** (a map grows right and
/// down from there, like the text it was written as); `translation.z` is its layer, as
/// for a sprite. Rotation and scale are ignored: `tile_size` says how large a tile is.
/// A map moves with the [`crate::Camera2d`], more slowly or not at all with a
/// [`crate::Parallax`].
#[derive(Component, Clone, Debug)]
#[require(Transform)]
#[component(on_add = enlist)]
pub struct TileMap {
    /// The texture and the grid of tile pictures in it. Tile number `n` is frame `n - 1`.
    pub sheet: SpriteSheet,
    /// Width and height of one tile on screen, in pixels.
    pub tile_size: (u32, u32),
    /// Multiplies the texture's colour, as [`crate::Sprite::tint`] does.
    pub tint: Color,
    /// 255 = as opaque as the texture says, 0 = invisible.
    pub opacity: u8,
    columns: u32,
    rows: u32,
    /// One number per cell, row by row from the top.
    /// (Shared with the copy of the map the renderer is handed each frame, which is
    /// let go once the frame is drawn: the cells are not copied for it.)
    tiles: Arc<Vec<u16>>,
    /// One bit per tile number: whether that kind of tile blocks the way.
    solid: [u32; (MAX_TILE as usize + 1) / 32],
}

/// Why a map could not be read from text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileMapError {
    /// The text has no numbers in it.
    Empty,
    /// This row (counted from 0) is not as long as the first one.
    Ragged {
        /// The row that is too short or too long, counted from 0.
        row: u32,
    },
    /// What stands at this place is not a number from 0 to [`MAX_TILE`].
    BadNumber {
        /// The row it stands in, counted from 0.
        row: u32,
        /// Its place in that row, counted from 0.
        column: u32,
    },
    /// More than [`MAX_CELLS`] cells.
    TooLarge,
}

impl TileMap {
    /// An empty map of `columns` by `rows` cells.
    pub fn new(sheet: SpriteSheet, tile_size: (u32, u32), columns: u32, rows: u32) -> Self {
        let cells = columns as usize * rows as usize;
        assert!(cells <= MAX_CELLS, "a tile map holds at most 65536 cells");
        TileMap {
            sheet,
            tile_size,
            tint: ps2_gs::Rgb(255, 255, 255),
            opacity: 255,
            columns,
            rows,
            tiles: Arc::new(vec![0; cells]),
            solid: [0; (MAX_TILE as usize + 1) / 32],
        }
    }

    /// Reads a map from text: one line per row, numbers separated by commas, 0 for an
    /// empty cell and `n` for frame `n - 1` of the sheet. Spaces, empty lines and a comma
    /// at the end of a line are ignored. This is what Tiled writes inside a layer's
    /// `<data encoding="csv">`, for a map with one tileset.
    ///
    /// ```ignore
    /// let map = TileMap::from_csv(sheet, (32, 32), include_str!("level.csv"))?;
    /// ```
    pub fn from_csv(
        sheet: SpriteSheet,
        tile_size: (u32, u32),
        text: &str,
    ) -> Result<Self, TileMapError> {
        let lines = || text.lines().map(str::trim).filter(|line| !line.is_empty());
        let fields = |line: &str| line.trim_end_matches(',').split(',').count() as u32;
        let rows = lines().count() as u32;
        let columns = lines().next().map_or(0, fields);
        if rows == 0 || columns == 0 {
            return Err(TileMapError::Empty);
        }
        if columns as usize * rows as usize > MAX_CELLS {
            return Err(TileMapError::TooLarge);
        }
        let mut map = TileMap::new(sheet, tile_size, columns, rows);
        let tiles = Arc::make_mut(&mut map.tiles);
        for (row, line) in lines().enumerate() {
            let row = row as u32;
            if fields(line) != columns {
                return Err(TileMapError::Ragged { row });
            }
            for (column, field) in line.trim_end_matches(',').split(',').enumerate() {
                let column = column as u32;
                let tile = field
                    .trim()
                    .parse::<u16>()
                    .ok()
                    .filter(|tile| *tile <= MAX_TILE)
                    .ok_or(TileMapError::BadNumber { row, column })?;
                tiles[(row * columns + column) as usize] = tile;
            }
        }
        Ok(map)
    }

    /// The same map with these tile numbers marked as solid; see [`TileMap::set_solid`].
    pub fn with_solid(mut self, tiles: &[u16]) -> Self {
        for tile in tiles {
            self.set_solid(*tile, true);
        }
        self
    }

    /// Says whether every cell holding tile number `tile` blocks the way. Tile 0 (an
    /// empty cell) is never solid.
    pub fn set_solid(&mut self, tile: u16, solid: bool) {
        if tile == 0 || tile > MAX_TILE {
            return;
        }
        let (word, bit) = (tile as usize / 32, 1 << (tile % 32));
        if solid {
            self.solid[word] |= bit;
        } else {
            self.solid[word] &= !bit;
        }
    }

    /// Whether tile number `tile` is marked as solid.
    pub fn is_solid(&self, tile: u16) -> bool {
        tile <= MAX_TILE && self.solid[tile as usize / 32] >> (tile % 32) & 1 == 1
    }

    /// How many cells the map is wide.
    pub fn columns(&self) -> u32 {
        self.columns
    }

    /// How many cells the map is high.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// Width and height of the whole map on screen, in pixels.
    pub fn size(&self) -> Vec2 {
        Vec2::new(
            (self.columns * self.tile_size.0) as f32,
            (self.rows * self.tile_size.1) as f32,
        )
    }

    /// The tile number in a cell; 0 if the cell is empty or outside the map.
    pub fn tile(&self, column: u32, row: u32) -> u16 {
        if column < self.columns && row < self.rows {
            self.tiles[(row * self.columns + column) as usize]
        } else {
            0
        }
    }

    /// Puts tile number `tile` (0 = nothing) in a cell. Outside the map nothing happens.
    pub fn set_tile(&mut self, column: u32, row: u32, tile: u16) {
        if column < self.columns && row < self.rows {
            // (In place, unless a copy of the map still shares the cells.)
            let tiles = Arc::make_mut(&mut self.tiles);
            tiles[(row * self.columns + column) as usize] = tile.min(MAX_TILE);
        }
    }

    /// A point of the world in the map's own pixels: from its top-left corner, x right
    /// and y down. `at` is the map entity's `Transform`.
    fn local(&self, at: &Transform, point: Vec2) -> Vec2 {
        Vec2::new(point.x - at.translation.x, at.translation.y - point.y)
    }

    /// The cell (column, row) under a point of the world, or `None` outside the map.
    /// `at` is the map entity's `Transform`.
    pub fn cell_at(&self, at: &Transform, point: Vec2) -> Option<(u32, u32)> {
        let local = self.local(at, point);
        if local.x < 0.0 || local.y < 0.0 || self.tile_size.0 == 0 || self.tile_size.1 == 0 {
            return None;
        }
        let cell = (
            local.x as u32 / self.tile_size.0,
            local.y as u32 / self.tile_size.1,
        );
        (cell.0 < self.columns && cell.1 < self.rows).then_some(cell)
    }

    /// The tile number under a point of the world; 0 for an empty cell or outside the map.
    pub fn tile_at(&self, at: &Transform, point: Vec2) -> u16 {
        self.cell_at(at, point)
            .map_or(0, |(column, row)| self.tile(column, row))
    }

    /// Whether the tile under a point of the world is solid.
    pub fn solid_at(&self, at: &Transform, point: Vec2) -> bool {
        self.is_solid(self.tile_at(at, point))
    }

    /// Whether a rectangle of the world, `size` pixels large and centred on `centre`
    /// (as a [`crate::Quad`] or [`crate::Sprite`] is), overlaps a solid tile. Touching a
    /// tile's edge is not overlapping it.
    pub fn blocked(&self, at: &Transform, centre: Vec2, size: Vec2) -> bool {
        if self.tile_size.0 == 0 || self.tile_size.1 == 0 {
            return false;
        }
        // The rectangle in the map's pixels, y down.
        let middle = self.local(at, centre);
        let (low, high) = (middle - size / 2.0, middle + size / 2.0);
        let (tile_w, tile_h) = (self.tile_size.0 as f32, self.tile_size.1 as f32);
        // The cells it reaches into: from the one its low edge is in to the one its
        // high edge is in, not counting a cell it only touches.
        let first = |low: f32, tile: f32| bevy_math::ops::floor(low / tile).max(0.0) as u32;
        let end = |high: f32, tile: f32, count: u32| {
            (bevy_math::ops::ceil(high / tile).max(0.0) as u32).min(count)
        };
        for row in first(low.y, tile_h)..end(high.y, tile_h, self.rows) {
            for column in first(low.x, tile_w)..end(high.x, tile_w, self.columns) {
                if self.is_solid(self.tile(column, row)) {
                    return true;
                }
            }
        }
        false
    }

    /// The columns and rows that show on a screen `screen` pixels large when the map's
    /// top-left corner is at `corner` on it (in screen pixels): (first column, first
    /// row, one past the last column, one past the last row).
    pub(crate) fn visible(&self, corner: (i32, i32), screen: (i32, i32)) -> (u32, u32, u32, u32) {
        let span = |corner: i32, tile: u32, count: u32, screen: i32| {
            let tile = tile.max(1) as i32;
            let first = (-corner).div_euclid(tile).clamp(0, count as i32);
            let end = (screen - corner + tile - 1)
                .div_euclid(tile)
                .clamp(first, count as i32);
            (first as u32, end as u32)
        };
        let (c0, c1) = span(corner.0, self.tile_size.0, self.columns, screen.0);
        let (r0, r1) = span(corner.1, self.tile_size.1, self.rows, screen.1);
        (c0, r0, c1, r1)
    }
}

/// A tile map as its job lists it for the renderer: the map (sharing its cells), where
/// its top-left corner is in the 2D world, and how much of the camera's movement it
/// follows.
pub(crate) struct Listed {
    pub map: TileMap,
    pub at: Vec3,
    pub follows: Vec2,
}

/// [`draw`], through a pointer.
pub(crate) type Draw =
    fn(&TileMap, (i32, i32), &Screen, &mut Packet, &Store<(Texture, u32, u32)>) -> u32;

/// The first tile map of a game puts [`list`] on the plugin's list of late jobs (see
/// [`crate::jobs`]): a game without one has no code for drawing one.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late::<TileMap>(&mut world, list);
}

/// The tile maps' job: lists them for the renderer, once each has its place.
fn list(world: &mut World, state: &mut jobs::State, _: Duration) {
    let Some(flat) = crate::render::flat(world) else {
        return;
    };
    flat.draw_map = Some(draw);
    let mut maps = core::mem::take(&mut flat.maps);
    maps.clear();
    jobs::each::<(&TileMap, Place)>(world, state, |(map, place)| {
        let (at, _, follows) = placed(place);
        // Grows until it has held the most maps there have been at once.
        maps.push(Listed {
            map: map.clone(),
            at,
            follows,
        });
    });
    if let Some(flat) = crate::render::flat(world) {
        flat.maps = maps;
    }
}

/// Draws the part of a map that is on screen, with its top-left corner at (x, y) in
/// screen pixels. Returns how many tiles that was.
fn draw(
    map: &TileMap,
    (x, y): (i32, i32),
    screen: &Screen,
    packet: &mut Packet,
    textures: &Store<(Texture, u32, u32)>,
) -> u32 {
    // (A texture that has been unloaded: nothing to show.)
    let Some((texture, ..)) = textures.get(map.sheet.texture.0) else {
        return 0;
    };
    let (tint, alpha) = (half_color(map.tint), half(map.opacity));
    let (width, height) = (map.tile_size.0 as i32, map.tile_size.1 as i32);
    let on_screen = (screen.width as i32, screen.height as i32);
    let (first_column, first_row, columns, rows) = map.visible((x, y), on_screen);
    // One run of sprites for the whole map: the texture and colour are sent
    // once (again after the packet has been sent off, to be safe).
    let (mut begun, mut drawn) = (false, 0);
    for row in first_row..rows {
        let top = y + row as i32 * height;
        for column in first_column..columns {
            let tile = map.tile(column, row);
            if tile == 0 {
                continue;
            }
            if !begun {
                screen.sprites_begin(packet, texture, tint, alpha);
                begun = true;
            }
            let left = x + column as i32 * width;
            screen.sprites_add(
                packet,
                (left, top, left + width, top + height),
                map.sheet.region(tile as u32 - 1),
                (false, false),
            );
            drawn += 1;
            if packet.quadwords() > PACKET_LIMIT {
                packet.send();
                begun = false;
            }
        }
    }
    drawn
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::TextureId;

    fn sheet() -> SpriteSheet {
        SpriteSheet::grid(TextureId::for_tests(0), 16, 16, 4, 4)
    }

    /// Four columns by three rows, 32-pixel tiles, with its corner at (-64, 48):
    /// ```text
    /// . . . .
    /// . . 2 .
    /// 1 1 1 1
    /// ```
    fn map() -> (TileMap, Transform) {
        let map = TileMap::from_csv(sheet(), (32, 32), "0,0,0,0\n0,0,2,0\n1,1,1,1\n")
            .unwrap()
            .with_solid(&[1]);
        (map, Transform::from_xyz(-64.0, 48.0, 0.0))
    }

    #[test]
    fn csv_is_read_row_by_row() {
        let (map, _) = map();
        assert_eq!((map.columns(), map.rows()), (4, 3));
        assert_eq!(map.tile(2, 1), 2);
        assert_eq!(map.tile(0, 2), 1);
        assert_eq!(map.tile(0, 0), 0);
        // Outside the map: nothing.
        assert_eq!(map.tile(4, 0), 0);
        assert_eq!(map.size(), Vec2::new(128.0, 96.0));
    }

    #[test]
    fn csv_forgives_spaces_blank_lines_and_trailing_commas() {
        let map = TileMap::from_csv(sheet(), (8, 8), "\n 1, 2 ,3,\r\n\n4,5,6,\n").unwrap();
        assert_eq!((map.columns(), map.rows()), (3, 2));
        assert_eq!(map.tile(1, 0), 2);
        assert_eq!(map.tile(2, 1), 6);
    }

    #[test]
    fn csv_errors_say_where() {
        let read = |text| TileMap::from_csv(sheet(), (8, 8), text).map(|_| ());
        assert_eq!(read(""), Err(TileMapError::Empty));
        assert_eq!(read("1,2\n3\n"), Err(TileMapError::Ragged { row: 1 }));
        assert_eq!(
            read("1,2\n3,x\n"),
            Err(TileMapError::BadNumber { row: 1, column: 1 })
        );
        assert_eq!(
            read("1,-1\n"),
            Err(TileMapError::BadNumber { row: 0, column: 1 })
        );
        assert_eq!(
            read("1,1024\n"),
            Err(TileMapError::BadNumber { row: 0, column: 1 })
        );
    }

    #[test]
    fn points_of_the_world_find_their_cells() {
        let (map, at) = map();
        // The corner itself is cell (0, 0); y goes down the rows.
        assert_eq!(map.cell_at(&at, Vec2::new(-64.0, 48.0)), Some((0, 0)));
        assert_eq!(map.cell_at(&at, Vec2::new(10.0, 10.0)), Some((2, 1)));
        assert_eq!(map.tile_at(&at, Vec2::new(10.0, 10.0)), 2);
        assert_eq!(map.tile_at(&at, Vec2::new(-60.0, -40.0)), 1);
        // Left of, above, right of and below the map.
        assert_eq!(map.cell_at(&at, Vec2::new(-65.0, 0.0)), None);
        assert_eq!(map.cell_at(&at, Vec2::new(0.0, 49.0)), None);
        assert_eq!(map.cell_at(&at, Vec2::new(64.0, 0.0)), None);
        assert_eq!(map.cell_at(&at, Vec2::new(0.0, -48.5)), None);
        assert_eq!(map.tile_at(&at, Vec2::new(500.0, 500.0)), 0);
    }

    #[test]
    fn only_marked_tiles_are_solid() {
        let (mut map, at) = map();
        assert!(map.solid_at(&at, Vec2::new(0.0, -30.0)));
        assert!(!map.solid_at(&at, Vec2::new(10.0, 10.0)));
        assert!(!map.solid_at(&at, Vec2::new(-60.0, 40.0)));
        map.set_solid(2, true);
        assert!(map.solid_at(&at, Vec2::new(10.0, 10.0)));
        map.set_solid(2, false);
        assert!(!map.solid_at(&at, Vec2::new(10.0, 10.0)));
        // An empty cell cannot be made solid.
        map.set_solid(0, true);
        assert!(!map.is_solid(0));
    }

    #[test]
    fn a_rectangle_is_blocked_by_what_it_overlaps_not_what_it_touches() {
        let (map, at) = map();
        // The floor's top is at y = -16. A 20x20 box standing on it touches it only.
        assert!(!map.blocked(&at, Vec2::new(0.0, -6.0), Vec2::splat(20.0)));
        assert!(map.blocked(&at, Vec2::new(0.0, -6.5), Vec2::splat(20.0)));
        // Up in the air.
        assert!(!map.blocked(&at, Vec2::new(-40.0, 30.0), Vec2::splat(20.0)));
        // Tile 2 is not solid, so the box may stand in it.
        assert!(!map.blocked(&at, Vec2::new(16.0, 0.0), Vec2::splat(20.0)));
        // Outside the map there is nothing to bump into, even half outside.
        assert!(!map.blocked(&at, Vec2::new(-300.0, -30.0), Vec2::splat(20.0)));
        assert!(map.blocked(&at, Vec2::new(-70.0, -30.0), Vec2::splat(20.0)));
        assert!(!map.blocked(&at, Vec2::new(0.0, -200.0), Vec2::splat(20.0)));
    }

    #[test]
    fn set_tile_changes_one_cell() {
        let (mut map, at) = map();
        map.set_tile(1, 0, 1);
        assert_eq!(map.tile(1, 0), 1);
        assert!(map.solid_at(&at, Vec2::new(-20.0, 40.0)));
        map.set_tile(9, 9, 1); // outside: ignored
    }

    #[test]
    fn only_the_cells_on_screen_are_listed() {
        // 100 by 50 cells of 32 pixels on a 640x512 screen.
        let map = TileMap::new(sheet(), (32, 32), 100, 50);
        // Corner at the screen's corner: 20 columns and 16 rows show.
        assert_eq!(map.visible((0, 0), (640, 512)), (0, 0, 20, 16));
        // Moved 40 pixels left and 10 up: column 0 has gone, column 21 is partly in.
        assert_eq!(map.visible((-40, -10), (640, 512)), (1, 0, 22, 17));
        // Moved right and down: the screen's left and top show nothing.
        assert_eq!(map.visible((100, 500), (640, 512)), (0, 0, 17, 1));
        // The map's far end.
        assert_eq!(map.visible((-3000, -1500), (640, 512)), (93, 46, 100, 50));
        // Not on screen at all.
        let (c0, r0, c1, r1) = map.visible((700, 0), (640, 512));
        assert!(c0 == c1 || r0 == r1);
        let (c0, r0, c1, r1) = map.visible((-4000, 0), (640, 512));
        assert!(c0 == c1 || r0 == r1);
    }
}
