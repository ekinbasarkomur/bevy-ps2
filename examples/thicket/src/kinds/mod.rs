//! The game's kinds, one file each: the component every object of the kind carries,
//! its fields, which rules it is given, and the systems that run them all.
pub mod beetle;
pub mod dewdrop;
pub mod gardener;
pub mod gate;
pub mod mossling;
pub mod scarecrow;
pub mod sporepod;

pub use beetle::Beetle;
pub use dewdrop::Dewdrop;
pub use gardener::{Gardener, Wish};
pub use gate::Gate;
pub use mossling::Mossling;
pub use scarecrow::Scarecrow;
pub use sporepod::Sporepod;
