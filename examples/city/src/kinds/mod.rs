//! The city's kinds, one file each: the component every object of the kind carries,
//! its fields, what sets an object up, and the systems that run them all.
pub mod bin;
pub mod building;
pub mod car;
pub mod ground;
pub mod lamp;
pub mod pedestrian;
pub mod player;

pub use bin::Bin;
pub use building::Building;
pub use car::Car;
pub use ground::{Ground, PieceSize};
pub use lamp::{Glow, GlowTexture, Lamp};
pub use pedestrian::Pedestrian;
pub use player::Player;
