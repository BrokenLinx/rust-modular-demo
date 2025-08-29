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
