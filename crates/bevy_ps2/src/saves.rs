//! Saved games on the memory card.
//!
//! ```ignore
//! app.insert_resource(Saves::new("SLUS_990.02", "Pebble Rally"));
//!
//! fn save(mut saves: ResMut<Saves>) {
//!     saves.store("progress", &[3, 1, 4]).unwrap();
//!     let back = saves.load("progress").unwrap();
//! }
//! ```
//!
//! On the console a save lives in the game's own folder on the card in slot 1
//! (`mc0:/BASLUS-99002/` for the game ID above), next to the two files the console's
//! browser needs to list it: `icon.sys` (the title and how the icon is lit) and `icon.icn`
//! (the icon itself, a small 3D model; the one written here is a plain gem). With a
//! loader's virtual memory card (OPL's VMC) the same code writes to that instead.
//!
//! On a PC saves go to `saves/<folder>/` in the folder the game runs in. On the web they
//! go to the browser's storage for the page (`localStorage`) and are there again on the
//! next visit, in the same browser.
//!
//! Writing takes a moment (a memory card stores some tens of kilobytes per second), and
//! the game stands still meanwhile: show "saving" before you call [`Saves::store`], and
//! keep saves small. Never switch the console off during a write.
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use ps2_rt::fs;

/// Why saving or loading did not work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// The folder could not be made or written to: no memory card, a full or
    /// unformatted one, or a platform without saves.
    NoCard,
    /// There is no save by that name (or no card to look on).
    NotFound,
    /// The name is not usable as a file name: use up to 31 letters, digits, `-` or `_`.
    BadName,
}

/// The game's saves. Insert one as a resource; see the module documentation.
#[derive(Resource)]
pub struct Saves {
    /// The folder's path including the device, without a trailing slash.
    folder: String,
    title: String,
    /// Whether the folder and its icon files are known to exist.
    prepared: bool,
}

impl Saves {
    /// `game_id` is the disc's ID (`SLUS_990.02`): the folder is named after it, which is
    /// how the console matches saves to games. `title` is shown in the console's browser
    /// (up to 32 letters, digits and spaces).
    pub fn new(game_id: &str, title: &str) -> Saves {
        // "SLUS_990.02" -> "BASLUS-99002": region prefix, "_" becomes "-", no dot.
        let mut name = String::from("BA");
        for c in game_id.chars() {
            match c {
                '_' => name.push('-'),
                '.' => {}
                c => name.push(c.to_ascii_uppercase()),
            }
        }
        #[cfg(target_arch = "mips64")]
        let folder = format!("mc0:/{name}");
        #[cfg(not(target_arch = "mips64"))]
        let folder = format!("host:saves/{name}");
        Saves {
            folder,
            title: String::from(title),
            prepared: false,
        }
    }

    fn path(&self, name: &str) -> Result<String, SaveError> {
        let fine = !name.is_empty()
            && name.len() <= 31
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if fine {
            Ok(format!("{}/{name}", self.folder))
        } else {
            Err(SaveError::BadName)
        }
    }

    /// Writes a save, replacing one of the same name. The first call also makes the
    /// game's folder and its icon.
    pub fn store(&mut self, name: &str, data: &[u8]) -> Result<(), SaveError> {
        let path = self.path(name)?;
        if !self.prepared {
            load_card_driver();
            fs::make_dir(&self.folder).map_err(|_| SaveError::NoCard)?;
            // The icon files are for the console's browser, which only a memory card
            // has. They are written only if they are missing: they never change.
            if cfg!(target_arch = "mips64")
                && fs::read(&format!("{}/icon.sys", self.folder)).is_err()
            {
                fs::write(&format!("{}/icon.icn", self.folder), &icon())
                    .map_err(|_| SaveError::NoCard)?;
                fs::write(&format!("{}/icon.sys", self.folder), &icon_sys(&self.title))
                    .map_err(|_| SaveError::NoCard)?;
            }
            self.prepared = true;
        }
        fs::write(&path, data).map_err(|_| SaveError::NoCard)
    }

    /// Reads a save back.
    pub fn load(&self, name: &str) -> Result<Vec<u8>, SaveError> {
        let path = self.path(name)?;
        load_card_driver();
        fs::read(&path).map_err(|_| SaveError::NotFound)
    }

    /// Whether a save by that name exists.
    pub fn exists(&self, name: &str) -> bool {
        self.load(name).is_ok()
    }
}

/// Console: makes sure the memory-card driver is in place. Loaders such as ps2link and OPL
/// have usually loaded it already, and loading it again does no harm.
fn load_card_driver() {
    #[cfg(target_arch = "mips64")]
    unsafe {
        use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
        static DONE: AtomicBool = AtomicBool::new(false);
        // (Load, then store: the PS2's CPU has no atomic swap, and one thread runs games.)
        if !DONE.load(Relaxed) {
            DONE.store(true, Relaxed);
            ps2_sys::sif::SifInitRpc(0);
            for module in [c"rom0:SIO2MAN", c"rom0:MCMAN", c"rom0:MCSERV"] {
                ps2_sys::sif::SifLoadModule(module.as_ptr(), 0, core::ptr::null());
            }
        }
    }
}

/// `icon.sys`: 964 bytes that tell the console's browser the save's title, the colours
/// behind the icon, how the icon is lit, and which file holds it.
fn icon_sys(title: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(964);
    out.extend_from_slice(b"PS2D");
    out.extend_from_slice(&0u16.to_le_bytes()); // an ordinary save
    // The title is stored as Japanese double-width characters, two bytes each.
    let wide: Vec<[u8; 2]> = title.chars().take(32).map(double_width).collect();
    // Where the title breaks into a second line, in bytes: after 16 characters at most.
    out.extend_from_slice(&((wide.len().min(16) * 2) as u16).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0x60u32.to_le_bytes()); // how see-through the backdrop is
    // Backdrop colours at the four corners (red, green, blue, unused; 0..255): a dusk sky.
    for corner in [
        [40, 60, 140, 0],
        [40, 60, 140, 0],
        [10, 14, 40, 0],
        [10, 14, 40, 0],
    ] {
        for value in corner {
            out.extend_from_slice(&(value as i32).to_le_bytes());
        }
    }
    let floats = |out: &mut Vec<u8>, values: [f32; 4]| {
        for value in values {
            out.extend_from_slice(&value.to_le_bytes());
        }
    };
    // Three lights: their directions, then their colours, then the light from everywhere.
    for direction in [
        [0.5, 0.5, 0.5, 0.0],
        [0.0, -0.4, -0.1, 0.0],
        [-0.5, -0.5, 0.5, 0.0],
    ] {
        floats(&mut out, direction);
    }
    for color in [
        [0.6, 0.6, 0.6, 0.0],
        [0.4, 0.4, 0.4, 0.0],
        [0.3, 0.3, 0.4, 0.0],
    ] {
        floats(&mut out, color);
    }
    floats(&mut out, [0.5, 0.5, 0.5, 0.0]);
    let mut name = [0u8; 68];
    for (i, pair) in wide.iter().enumerate() {
        name[i * 2..i * 2 + 2].copy_from_slice(pair);
    }
    out.extend_from_slice(&name);
    // The icon shown in the list, while copying and while deleting: the same file.
    for _ in 0..3 {
        let mut file = [0u8; 64];
        file[..8].copy_from_slice(b"icon.icn");
        out.extend_from_slice(&file);
    }
    out.resize(964, 0);
    out
}

/// A character in the double-width form the console's browser shows (Shift-JIS).
/// Letters, digits and a little punctuation; anything else becomes a space.
fn double_width(c: char) -> [u8; 2] {
    let code: u16 = match c {
        '0'..='9' => 0x824F + (c as u16 - '0' as u16),
        'A'..='Z' => 0x8260 + (c as u16 - 'A' as u16),
        'a'..='z' => 0x8281 + (c as u16 - 'a' as u16),
        '-' => 0x815D,
        '.' => 0x8144,
        ':' => 0x8146,
        '!' => 0x8149,
        '?' => 0x8148,
        _ => 0x8140,
    };
    code.to_be_bytes()
}

/// `icon.icn`: the save's icon, a small 3D model. This one is a gem: an eight-sided
/// crystal, amber on top and violet below, in one still pose.
///
/// The file: a header (format mark, number of poses, texture kind, a 1.0, number of
/// corners), then for each corner its position, normal, texture point and colour, then
/// one animation (a single frame), then a 128x128 texture, here plain white and stored
/// as run lengths.
fn icon() -> Vec<u8> {
    let mut out = Vec::new();
    let word = |out: &mut Vec<u8>, value: u32| out.extend_from_slice(&value.to_le_bytes());
    // Positions are in 1/4096 units; in the browser +y points down and the icon stands
    // on y = 0, so the gem floats between y = -400 and y = -5200.
    let (top, bottom) = ([0, -5200, 0], [0, -400, 0]);
    let ring = [
        [2000, -2800, 0],
        [0, -2800, 2000],
        [-2000, -2800, 0],
        [0, -2800, -2000],
    ];
    let amber = [255u8, 190, 60, 128];
    let violet = [150u8, 90, 220, 128];
    let mut triangles: Vec<([[i32; 3]; 3], [u8; 4])> = Vec::new();
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        triangles.push(([top, a, b], amber));
        triangles.push(([bottom, b, a], violet));
    }
    word(&mut out, 0x0001_0000); // format mark
    word(&mut out, 1); // one pose
    word(&mut out, 0x0F); // smooth shading, textured, texture stored as run lengths
    word(&mut out, 1.0f32.to_bits());
    word(&mut out, (triangles.len() * 3) as u32);
    for (corners, color) in &triangles {
        // The triangle's normal, for the browser's lighting, scaled to 4096 = length 1.
        let edge = |p: [i32; 3], q: [i32; 3]| {
            [
                (q[0] - p[0]) as f32,
                (q[1] - p[1]) as f32,
                (q[2] - p[2]) as f32,
            ]
        };
        let (u, v) = (edge(corners[0], corners[1]), edge(corners[0], corners[2]));
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let length = bevy_math::ops::sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).max(1.0);
        for corner in corners {
            for value in corner {
                out.extend_from_slice(&(*value as i16).to_le_bytes());
            }
            out.extend_from_slice(&1024u16.to_le_bytes());
            for value in n {
                out.extend_from_slice(&((value / length * 4096.0) as i16).to_le_bytes());
            }
            out.extend_from_slice(&1024u16.to_le_bytes());
            // Texture point (the texture is one plain colour, so any point will do).
            out.extend_from_slice(&2048i16.to_le_bytes());
            out.extend_from_slice(&2048i16.to_le_bytes());
            out.extend_from_slice(color);
        }
    }
    // The animation: one frame showing pose 0.
    word(&mut out, 1);
    word(&mut out, 1); // frame length
    word(&mut out, 0.0f32.to_bits()); // speed
    word(&mut out, 0); // start offset
    word(&mut out, 1); // one frame
    word(&mut out, 0); // which pose
    word(&mut out, 1); // one key
    word(&mut out, 0);
    word(&mut out, 1.0f32.to_bits());
    // The texture: 128 x 128 pixels of 16 bits, as runs of "repeat this pixel n times".
    // Plain white takes one run: 4 bytes, behind a length field.
    word(&mut out, 4);
    out.extend_from_slice(&(128u16 * 128).to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_sys_has_the_size_the_console_expects() {
        let file = icon_sys("Pebble Rally");
        assert_eq!(file.len(), 964);
        assert_eq!(&file[..4], b"PS2D");
        // The title starts at byte 192: "P" as a double-width letter.
        assert_eq!(&file[192..194], &[0x82, 0x6F]);
        assert_eq!(&file[260..268], b"icon.icn");
    }

    #[test]
    fn folder_is_named_after_the_game_id() {
        let saves = Saves::new("SLUS_990.02", "x");
        assert!(saves.folder.ends_with("/BASLUS-99002"));
        assert_eq!(saves.path("a/b"), Err(SaveError::BadName));
        assert!(saves.path("slot-1").is_ok());
    }

    #[test]
    fn icon_has_24_corners() {
        let file = icon();
        assert_eq!(u32::from_le_bytes(file[16..20].try_into().unwrap()), 24);
        // Header, 24 corners of 24 bytes, animation (36 bytes), texture (8 bytes).
        assert_eq!(file.len(), 20 + 24 * 24 + 36 + 8);
    }
}
