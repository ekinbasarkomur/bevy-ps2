//! The game's kinds, one file each: the component every object of the kind carries,
//! its fields, what sets an object up, and the systems that run them all.
pub mod crate_;
pub mod door;
pub mod guard;
pub mod lamp;

pub use crate_::Crate;
pub use door::Door;
pub use guard::Guard;
pub use lamp::Lamp;
