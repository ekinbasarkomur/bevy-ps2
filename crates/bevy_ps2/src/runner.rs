//! The main loop. Bevy calls this from `App::run`.
//!
//! One iteration is one TV frame: all schedules run, and the last system ([`crate::render`]'s
//! `present`) waits for the vertical blank. The loop ends when a system sends `AppExit`.
use bevy_app::{App, AppExit};

/// PS2 and PC: loop until the game asks to exit.
#[cfg(not(target_arch = "wasm32"))]
pub fn run(mut app: App) -> AppExit {
    // For the tools: the list of what the game has registered, in place of the game.
    #[cfg(all(feature = "describe", not(target_arch = "mips64")))]
    crate::describe::write_if_asked(&app);
    app.finish();
    app.cleanup();
    loop {
        app.update();
        ps2_rt::platform::check_stack();
        if let Some(exit) = app.should_exit() {
            return exit;
        }
    }
}

/// Web: a page must never block, so `App::run` returns at once and the page's JavaScript
/// calls [`ps2_frame`] once per TV frame instead.
#[cfg(target_arch = "wasm32")]
pub fn run(mut app: App) -> AppExit {
    app.finish();
    app.cleanup();
    unsafe { web::APP = Some(app) };
    AppExit::Success
}

#[cfg(target_arch = "wasm32")]
mod web {
    use bevy_app::App;

    pub static mut APP: Option<App> = None;

    /// Runs one frame. Returns 0 once the game has asked to exit, 1 otherwise.
    #[unsafe(no_mangle)]
    #[allow(static_mut_refs)]
    pub extern "C" fn ps2_frame() -> u32 {
        let Some(app) = (unsafe { APP.as_mut() }) else {
            return 0;
        };
        app.update();
        if app.should_exit().is_some() {
            unsafe { APP = None };
            return 0;
        }
        1
    }
}
