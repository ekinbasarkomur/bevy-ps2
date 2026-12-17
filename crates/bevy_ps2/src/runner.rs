//! The main loop. Bevy calls this from `App::run`.
//!
//! One iteration is one TV frame: all schedules run, and the last system ([`crate::render`]'s
//! `present`) sleeps until the vertical blank. The loop ends when a system sends `AppExit`.
use bevy_app::{App, AppExit};

pub fn run(mut app: App) -> AppExit {
    app.finish();
    app.cleanup();
    loop {
        app.update();
        if let Some(exit) = app.should_exit() {
            return exit;
        }
    }
}
