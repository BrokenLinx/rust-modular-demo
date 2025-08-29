mod app;
mod models;
mod services;
mod traits;

use crate::models::auth::Describable;
use crate::models::officer::Officer;
use crate::traits::Greet;

fn main() {
    println!("🚀 Launching app...");

    let mut app = app::App::new();

    // ----------------------
    // App login/logout flow
    // ----------------------
    app.update(app::Message::Login("Jeff".into(), "secret".into()));
    println!("App state: {}", app.state.describe());

    app.update(app::Message::Logout);
    println!("App state after logout: {}", app.state.describe());

    // ----------------------
    // AuthState enum variants
    // ----------------------
    let states = vec![
        crate::models::auth::AuthState::LoggedOut,
        crate::models::auth::AuthState::LoggedIn("Alice".into()),
        crate::models::auth::AuthState::Locked,
    ];

    for state in states {
        println!("Variant describe(): {}", state.describe());
    }

    // ----------------------
    // Officer struct + methods + Greet trait
    // ----------------------
    let officer = Officer::new(1, "Bob");

    // Use display() method (public)
    println!("Officer display: {}", officer.display());

    // Use display_upper() method (wraps private format_name())
    println!("Officer name uppercase: {}", officer.display_upper());

    // Directly read the id field
    println!("Officer ID: {}", officer.id);

    // Call Greet trait method
    println!("Officer says: {}", officer.hello());

    // ----------------------
    // Concurrency demo
    // ----------------------
    println!("Running concurrency demo...");
    services::concurrency::run_concurrency_demo();
}
