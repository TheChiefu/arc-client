//! Starts the desktop client
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod alert;
mod connection;
mod identity;
mod labels;
mod server;
mod session;
mod subscriptions;
mod windows;

// Private, so only the window's side can reach the generated Slint types
mod window {
    slint::include_modules!();
}

use std::sync::OnceLock;

use slint::ComponentHandle;

use client::context::Context;
use crate::window::App;

static CONTEXT: OnceLock<&'static Context> = OnceLock::new();

fn main() -> Result<(), slint::PlatformError> {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime should start");

    // Lets tokio::spawn be called from the UI thread while this is in scope
    let _runtime_context = runtime.enter();

    let ctx = client::context::start();
    run(ctx)
}

pub fn context() -> &'static Context {
    CONTEXT.get().expect("the window should be running")
}

/// Open the window and run it until it closes
fn run(ctx: &'static Context) -> Result<(), slint::PlatformError> {
    let _ = CONTEXT.set(ctx);
    let app = App::new()?;
    if let Ok(language) = std::env::var("XENON_LANG") {
        let _ = slint::select_bundled_translation(&language);
    }

    activity::subscribe(&app);
    connection::subscribe(&app);
    alert::subscribe(&app);
    identity::subscribe(&app);
    server::subscribe(&app);
    session::connect(&app);

    // Pop-up windows
    windows::debugger::connect(&app);

    // Main window, closing it ends the program
    app.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });

    app.run()
}
