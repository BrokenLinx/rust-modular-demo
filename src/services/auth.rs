// FILE: services/auth.rs
pub fn login(user: &str, pass: &str) -> Result<(), &'static str> {
    if user == "Jeff" && pass == "secret" {
        Ok(())
    } else {
        Err("Invalid credentials")
    }
}
