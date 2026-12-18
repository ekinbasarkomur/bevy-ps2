//! The physics trial on the project's own prototype engine.
//!
//! The game is `crates/physics-trial`, the same for every engine; this example only says
//! which engine. See `docs/physics-trial.md` for the controls, the figures it prints and
//! the other two examples to compare it with.
#![no_std]

ps2_rt::entry!(main);

fn main() {
    physics_trial::run::<physics_trial::own::Own>();
}
