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

    // Public method
    pub fn display(&self) -> String {
        format!("Officer {}: {}", self.id, self.name)
    }

    // Private helper method
    fn format_name(&self) -> String {
        self.name.to_uppercase()
    }

    // Public wrapper to use the private method
    pub fn display_upper(&self) -> String {
        self.format_name()
    }
}
