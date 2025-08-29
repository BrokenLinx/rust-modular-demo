// FILE: src/app.rs

// Make struct public
pub struct App {
    pub state: crate::models::auth::AuthState, // make state public if you access it elsewhere
}

// Make enum public
#[derive(Debug)]
pub enum Message {
    Login(String, String),
    Logout,
}

// Impl block can stay as-is
impl App {
    pub fn new() -> Self {
        Self {
            state: crate::models::auth::AuthState::LoggedOut,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Login(user, pass) => {
                if crate::services::auth::login(&user, &pass).is_ok() {
                    self.state = crate::models::auth::AuthState::LoggedIn(user);
                } else {
                    self.state = crate::models::auth::AuthState::Locked;
                }
            }
            Message::Logout => {
                self.state = crate::models::auth::AuthState::LoggedOut;
            }
        }
    }
}
