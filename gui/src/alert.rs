//! Shows errors in the window's alert

use slint::ComponentHandle;

use client::errors::Error;
use crate::subscriptions::{Subscribe, SubscribeWith};
use crate::window::{App, ErrorInfo, Status};

// PUBLIC METHODS //

pub fn subscribe(app: &App) {
    let ctx = crate::context();
    ctx.error.subscribe_window(app, show);
    ctx.working.subscribe_window(app, clear);
}

// HELPER METHODS //

fn show(app: &App, error: Error) {
    app.global::<Status>().set_error(ErrorInfo::from(error));
}

fn clear(app: &App) {
    app.global::<Status>().set_error(ErrorInfo::none());
}
