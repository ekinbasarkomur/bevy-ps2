//! PC entry point: the game itself is the library (`lib.rs`), shared with the PS2 and the web.
fn main() {
    // There is no Ps2Plugin here to do it: the PC's stand-in for the TV, which paces the
    // frames and, in a window (`./x pc gamepad --run`), shows them and reads the keyboard
    // and the mouse.
    bevy_ps2::desktop::install();
    gamepad::ps2_main();
}
