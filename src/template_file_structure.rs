// FILE: main.rs
mod app;
mod models;
mod services;
mod traits;

fn main() {
    println!("🚀 Launching app...");

    // Example usage of app state
    let mut app = app::App::new();
    app.update(app::Message::Login("Jeff".into(), "secret".into()));
    println!("App state: {}", app.state.describe());

    // Example concurrency: increment counter across threads
    services::concurrency::run_concurrency_demo();
}

// FILE: app.rs
use crate::models::auth::{AuthState, Describable};
use crate::services;

pub struct App {
    pub state: AuthState,
}

#[derive(Debug)]
pub enum Message {
    Login(String, String),
    Logout,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AuthState::LoggedOut,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Login(user, pass) => {
                if services::auth::login(&user, &pass).is_ok() {
                    self.state = AuthState::LoggedIn(user);
                } else {
                    self.state = AuthState::Locked;
                }
            }
            Message::Logout => {
                self.state = AuthState::LoggedOut;
            }
        }
    }
}

// FILE: models/mod.rs
pub mod auth;
pub mod officer;

// FILE: models/auth.rs
pub enum AuthState {
    LoggedOut,
    LoggedIn(String),
    Locked,
}

// Trait implemented for the enum
pub trait Describable {
    fn describe(&self) -> String;
}

impl Describable for AuthState {
    fn describe(&self) -> String {
        match self {
            AuthState::LoggedOut => "User is logged out".into(),
            AuthState::LoggedIn(user) => format!("User {user} is logged in"),
            AuthState::Locked => "Account is locked".into(),
        }
    }
}

// FILE: models/officer.rs
pub struct Officer {
    pub id: u32,
    pub name: String,
}

impl Officer {
    pub fn new(id: u32, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
        }
    }

    pub fn display(&self) -> String {
        format!("Officer {}: {}", self.id, self.name)
    }

    fn format_name(&self) -> String {
        self.name.to_uppercase()
    }
}

// FILE: traits/mod.rs
pub trait Greet {
    fn hello(&self) -> String;
}

use crate::models::officer::Officer;
impl Greet for Officer {
    fn hello(&self) -> String {
        format!("Hello, I’m Officer {}", self.name)
    }
}

// FILE: services/mod.rs
pub mod auth;
pub mod concurrency;

// FILE: services/auth.rs
pub fn login(user: &str, pass: &str) -> Result<(), &'static str> {
    if user == "Jeff" && pass == "secret" {
        Ok(())
    } else {
        Err("Invalid credentials")
    }
}

// FILE: services/concurrency.rs
use std::sync::{Arc, Mutex};
use std::thread;

pub fn run_concurrency_demo() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let counter_clone = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Final counter = {:?}", *counter.lock().unwrap());
}
