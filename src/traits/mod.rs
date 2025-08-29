// FILE: src/traits/mod.rs
use crate::models::officer::Officer; // bring the type into scope

pub trait Greet {
    fn hello(&self) -> String;
}

// Implement the trait for Officer
impl Greet for Officer {
    fn hello(&self) -> String {
        format!("Hello, I’m Officer {}", self.name)
    }
}
