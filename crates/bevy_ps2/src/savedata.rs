//! What is inside a save: fields written and read in order, behind a tag, a version
//! and a checksum.
//!
//! ```ignore
//! let mut save = SaveWriter::new(*b"PRGS", 2);
//! save.u32(progress.level).f32(progress.health).str(&progress.name);
//! let bytes = save.finish();
//!
//! let mut save = SaveReader::new(&bytes, *b"PRGS")?;   // damaged or not ours: an error
//! let level = save.u32()?;
//! let health = save.f32()?;
//! let name = if save.version() >= 2 { save.str()? } else { "PLAYER" };
//! ```
//!
//! There is no `serde` behind this, and no new crate. Measured in a web build, `serde`
//! with `postcard` is not large (about 7 KB for two small types), but it brings no tag,
//! no version to branch on and no checksum, so the part written here would be needed
//! all the same. A game that wants `serde` for its fields can put its bytes into one
//! [`SaveWriter::bytes`] field.
//!
//! The bytes: the tag (4), the version (2), the length of the fields (4), a CRC-32 of all
//! the other bytes (4), then the fields. Numbers are stored low byte first, an `f32` as
//! its bits, a `bool` as one byte, a `str` as a 16-bit length and its bytes, `bytes` as a
//! 32-bit length and the bytes.
use crate::SaveError;
use alloc::vec::Vec;

/// Bytes before the fields: tag, version, length, checksum.
const HEADER: usize = 14;

/// CRC-32 (the common zlib/PNG one), half a byte at a time: a table of 16 numbers is
/// all it needs.
fn crc32(parts: &[&[u8]]) -> u32 {
    const TABLE: [u32; 16] = [
        0x0000_0000,
        0x1DB7_1064,
        0x3B6E_20C8,
        0x26D9_30AC,
        0x76DC_4190,
        0x6B6B_51F4,
        0x4DB2_6158,
        0x5005_713C,
        0xEDB8_8320,
        0xF00F_9344,
        0xD6D6_A3E8,
        0xCB61_B38C,
        0x9B64_C2B0,
        0x86D3_D2D4,
        0xA00A_E278,
        0xBDBD_F21C,
    ];
    let mut crc = !0u32;
    for part in parts {
        for &byte in *part {
            crc ^= byte as u32;
            crc = crc >> 4 ^ TABLE[(crc & 15) as usize];
            crc = crc >> 4 ^ TABLE[(crc & 15) as usize];
        }
    }
    !crc
}

/// Builds a save's bytes field by field. See the module documentation.
pub struct SaveWriter {
    bytes: Vec<u8>,
}

impl SaveWriter {
    /// `tag` is four letters of your choice that say what kind of save this is;
    /// `version` is a number you raise whenever the fields change.
    pub fn new(tag: [u8; 4], version: u16) -> SaveWriter {
        let mut bytes = Vec::with_capacity(64);
        bytes.extend_from_slice(&tag);
        bytes.extend_from_slice(&version.to_le_bytes());
        // Room for the length and the checksum, which `finish` fills in.
        bytes.extend_from_slice(&[0; 8]);
        SaveWriter { bytes }
    }

    /// Adds a whole number from 0 to 255: 1 byte.
    pub fn u8(&mut self, value: u8) -> &mut Self {
        self.bytes.push(value);
        self
    }

    /// Adds a whole number from 0 to 65535: 2 bytes.
    pub fn u16(&mut self, value: u16) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Adds a whole number without a sign: 4 bytes.
    pub fn u32(&mut self, value: u32) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Adds a whole number with a sign: 4 bytes.
    pub fn i32(&mut self, value: i32) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Adds a number with a fraction, bit for bit: 4 bytes.
    pub fn f32(&mut self, value: f32) -> &mut Self {
        self.u32(value.to_bits())
    }

    /// Adds true or false: 1 byte.
    pub fn bool(&mut self, value: bool) -> &mut Self {
        self.u8(value as u8)
    }

    /// Text of up to 65535 bytes; anything longer is cut off at a whole character.
    pub fn str(&mut self, value: &str) -> &mut Self {
        let value = cut(value, u16::MAX as usize);
        self.u16(value.len() as u16);
        self.bytes.extend_from_slice(value.as_bytes());
        self
    }

    /// Bytes of any length up to the save's.
    pub fn bytes(&mut self, value: &[u8]) -> &mut Self {
        self.u32(value.len() as u32);
        self.bytes.extend_from_slice(value);
        self
    }

    /// The finished save, ready for `Saves::store`.
    pub fn finish(mut self) -> Vec<u8> {
        let length = (self.bytes.len() - HEADER) as u32;
        self.bytes[6..10].copy_from_slice(&length.to_le_bytes());
        let crc = crc32(&[&self.bytes[..10], &self.bytes[HEADER..]]);
        self.bytes[10..14].copy_from_slice(&crc.to_le_bytes());
        self.bytes
    }
}

/// `text`, or as much of its start as fits in `most` bytes without splitting a character.
pub(crate) fn cut(text: &str, most: usize) -> &str {
    let mut end = text.len().min(most);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Reads a save's fields back in the order they were written. See the module
/// documentation.
///
/// Every way a save can be wrong is the error `SaveError::Damaged`, never a panic:
/// bytes that are too short, another tag, a checksum that does not match, reading past
/// the last field.
#[derive(Clone, Debug)]
pub struct SaveReader<'a> {
    fields: &'a [u8],
    version: u16,
}

impl<'a> SaveReader<'a> {
    /// Checks the tag, the length and the checksum. After this the bytes are known to
    /// be what a [`SaveWriter`] with the same tag produced, whole and unchanged.
    pub fn new(bytes: &'a [u8], tag: [u8; 4]) -> Result<SaveReader<'a>, SaveError> {
        if bytes.len() < HEADER || bytes[..4] != tag {
            return Err(SaveError::Damaged);
        }
        let word = |at: usize| {
            u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        let fields = &bytes[HEADER..];
        if word(6) as usize != fields.len() || word(10) != crc32(&[&bytes[..10], fields]) {
            return Err(SaveError::Damaged);
        }
        Ok(SaveReader {
            fields,
            version: u16::from_le_bytes([bytes[4], bytes[5]]),
        })
    }

    /// The version the save was written with. A game that added fields in version 2
    /// reads them only `if save.version() >= 2`.
    pub fn version(&self) -> u16 {
        self.version
    }

    /// How many bytes of fields have not been read yet.
    pub fn remaining(&self) -> usize {
        self.fields.len()
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], SaveError> {
        if count > self.fields.len() {
            return Err(SaveError::Damaged);
        }
        let (taken, rest) = self.fields.split_at(count);
        self.fields = rest;
        Ok(taken)
    }

    /// Reads what [`SaveWriter::u8`] wrote. `SaveError::Damaged` if the save ends first.
    pub fn u8(&mut self) -> Result<u8, SaveError> {
        Ok(self.take(1)?[0])
    }

    /// Reads what [`SaveWriter::u16`] wrote. `SaveError::Damaged` if the save ends first.
    pub fn u16(&mut self) -> Result<u16, SaveError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    /// Reads what [`SaveWriter::u32`] wrote. `SaveError::Damaged` if the save ends first.
    pub fn u32(&mut self) -> Result<u32, SaveError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// Reads what [`SaveWriter::i32`] wrote. `SaveError::Damaged` if the save ends first.
    pub fn i32(&mut self) -> Result<i32, SaveError> {
        Ok(self.u32()? as i32)
    }

    /// Reads what [`SaveWriter::f32`] wrote. `SaveError::Damaged` if the save ends first.
    pub fn f32(&mut self) -> Result<f32, SaveError> {
        Ok(f32::from_bits(self.u32()?))
    }

    /// Reads what [`SaveWriter::bool`] wrote. `SaveError::Damaged` if the save ends first
    /// or the byte is neither 0 nor 1.
    pub fn bool(&mut self) -> Result<bool, SaveError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(SaveError::Damaged),
        }
    }

    /// The text is a slice of the save's bytes: copy it if it must outlive them.
    pub fn str(&mut self) -> Result<&'a str, SaveError> {
        let length = self.u16()? as usize;
        core::str::from_utf8(self.take(length)?).map_err(|_| SaveError::Damaged)
    }

    /// A slice of the save's bytes.
    pub fn bytes(&mut self) -> Result<&'a [u8], SaveError> {
        let length = self.u32()? as usize;
        self.take(length)
    }
}

/// A type that knows how to become a save and how to come back from one. With it,
/// `Saves::store_data` and `Saves::load_data` take and return the type itself.
///
/// ```ignore
/// impl SaveData for Progress {
///     const TAG: [u8; 4] = *b"PRGS";
///     const VERSION: u16 = 2;
///
///     fn write(&self, save: &mut SaveWriter) {
///         save.u32(self.level).f32(self.health).str(&self.name);
///     }
///
///     fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
///         Ok(Progress {
///             level: save.u32()?,
///             health: save.f32()?,
///             // Version 1 had no name.
///             name: if save.version() >= 2 { save.str()?.into() } else { "PLAYER".into() },
///         })
///     }
/// }
/// ```
pub trait SaveData: Sized {
    /// Four letters that say what kind of save this is.
    const TAG: [u8; 4];
    /// Raise it whenever the fields change; `read` then branches on
    /// [`SaveReader::version`] for what older versions wrote.
    const VERSION: u16;

    /// Writes the fields, in a fixed order.
    fn write(&self, save: &mut SaveWriter);

    /// Reads them back in the same order.
    fn read(save: &mut SaveReader) -> Result<Self, SaveError>;

    /// The save's bytes.
    fn to_bytes(&self) -> Vec<u8> {
        let mut save = SaveWriter::new(Self::TAG, Self::VERSION);
        self.write(&mut save);
        save.finish()
    }

    /// The value in a save's bytes. `SaveError::Damaged` for anything that is not a
    /// whole save of this kind, and for one from a newer version of the game than
    /// this one.
    fn from_bytes(bytes: &[u8]) -> Result<Self, SaveError> {
        let mut save = SaveReader::new(bytes, Self::TAG)?;
        if save.version() > Self::VERSION {
            return Err(SaveError::Damaged);
        }
        Self::read(&mut save)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn the_checksum_is_the_common_crc32() {
        assert_eq!(crc32(&[b"123456789"]), 0xCBF4_3926);
        assert_eq!(crc32(&[b"1234", b"56789"]), 0xCBF4_3926);
    }

    fn sample() -> Vec<u8> {
        let mut save = SaveWriter::new(*b"TEST", 3);
        save.u8(200)
            .u16(60000)
            .u32(4_000_000_000)
            .i32(-123_456)
            .f32(-1.5)
            .bool(true)
            .str("PEBBLE é")
            .bytes(&[9, 8, 7]);
        save.finish()
    }

    #[test]
    fn every_kind_of_field_comes_back() {
        let bytes = sample();
        let mut save = SaveReader::new(&bytes, *b"TEST").unwrap();
        assert_eq!(save.version(), 3);
        assert_eq!(save.u8(), Ok(200));
        assert_eq!(save.u16(), Ok(60000));
        assert_eq!(save.u32(), Ok(4_000_000_000));
        assert_eq!(save.i32(), Ok(-123_456));
        assert_eq!(save.f32(), Ok(-1.5));
        assert_eq!(save.bool(), Ok(true));
        assert_eq!(save.str(), Ok("PEBBLE é"));
        assert_eq!(save.bytes(), Ok(&[9u8, 8, 7][..]));
        assert_eq!(save.remaining(), 0);
        // Reading past the last field is an error, not a panic.
        assert_eq!(save.u8(), Err(SaveError::Damaged));
    }

    #[test]
    fn the_layout_is_the_documented_one() {
        let mut save = SaveWriter::new(*b"ABCD", 0x0102);
        save.u16(0x1234);
        let bytes = save.finish();
        assert_eq!(&bytes[..10], b"ABCD\x02\x01\x02\x00\x00\x00");
        assert_eq!(&bytes[14..], &[0x34, 0x12]);
        assert_eq!(bytes.len(), 16);
    }

    #[test]
    fn a_changed_byte_is_noticed_wherever_it_is() {
        let good = sample();
        for at in 0..good.len() {
            let mut bad = good.clone();
            bad[at] ^= 0x10;
            assert_eq!(
                SaveReader::new(&bad, *b"TEST").err(),
                Some(SaveError::Damaged),
                "byte {at}"
            );
        }
    }

    #[test]
    fn a_save_cut_short_or_grown_is_noticed() {
        let good = sample();
        for length in 0..good.len() {
            assert!(SaveReader::new(&good[..length], *b"TEST").is_err());
        }
        let mut longer = good.clone();
        longer.push(0);
        assert!(SaveReader::new(&longer, *b"TEST").is_err());
        assert!(SaveReader::new(&good, *b"ELSE").is_err());
    }

    #[test]
    fn lengths_inside_the_fields_cannot_reach_outside() {
        // A text that claims 60000 bytes in a save that has 2 more.
        let mut save = SaveWriter::new(*b"TEST", 1);
        save.u16(60000).u16(7);
        let bytes = save.finish();
        assert_eq!(
            SaveReader::new(&bytes, *b"TEST").unwrap().str(),
            Err(SaveError::Damaged)
        );
        let mut save = SaveWriter::new(*b"TEST", 1);
        save.u32(u32::MAX);
        let bytes = save.finish();
        assert_eq!(
            SaveReader::new(&bytes, *b"TEST").unwrap().bytes(),
            Err(SaveError::Damaged)
        );
        // Text that is not text, and a bool that is neither.
        let mut save = SaveWriter::new(*b"TEST", 1);
        save.u16(2).u8(0xFF).u8(0xFE).u8(2);
        let bytes = save.finish();
        let mut save = SaveReader::new(&bytes, *b"TEST").unwrap();
        assert_eq!(save.str(), Err(SaveError::Damaged));
        assert_eq!(save.bool(), Err(SaveError::Damaged));
    }

    #[test]
    fn long_text_is_cut_at_a_whole_character() {
        assert_eq!(cut("héllo", 2), "h");
        assert_eq!(cut("héllo", 3), "hé");
        assert_eq!(cut("abc", 10), "abc");
    }

    #[derive(Debug, PartialEq)]
    struct Progress {
        level: u32,
        name: String,
    }

    impl SaveData for Progress {
        const TAG: [u8; 4] = *b"PRGS";
        const VERSION: u16 = 2;

        fn write(&self, save: &mut SaveWriter) {
            save.u32(self.level).str(&self.name);
        }

        fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
            Ok(Progress {
                level: save.u32()?,
                name: if save.version() >= 2 {
                    save.str()?.into()
                } else {
                    "PLAYER".into()
                },
            })
        }
    }

    #[test]
    fn a_type_goes_round_and_an_older_version_still_reads() {
        let progress = Progress {
            level: 7,
            name: "ADA".into(),
        };
        assert_eq!(Progress::from_bytes(&progress.to_bytes()), Ok(progress));

        // What version 1 of the game wrote: the level only.
        let mut old = SaveWriter::new(*b"PRGS", 1);
        old.u32(4);
        assert_eq!(
            Progress::from_bytes(&old.finish()),
            Ok(Progress {
                level: 4,
                name: "PLAYER".into()
            })
        );

        // What a later version wrote is not guessed at.
        let mut newer = SaveWriter::new(*b"PRGS", 3);
        newer.u32(4).str("ADA").u32(99);
        assert_eq!(
            Progress::from_bytes(&newer.finish()),
            Err(SaveError::Damaged)
        );
    }
}
