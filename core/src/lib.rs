pub struct Core {}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}

impl Core {
    pub fn new() -> Self {
        Core {}
    }

    pub fn get_value() -> Result<u32, String> {
        Ok(32)
    }
}
