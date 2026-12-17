//! PC entry point: the game itself is the library (`lib.rs`), shared with the PS2 and the web.
fn main() {
    ecs_bench::ps2_main();
}
