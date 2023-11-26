use core::panic;

pub struct Die {
    pub sides: u32,
    pub success_threshold: u32
}

impl Die {
    pub fn new(sides: u32, success_threshold: u32) -> Self {
        if sides == 0 {
            panic!(
                "Sides cannot be 0"
            );
        }

        if success_threshold > sides || success_threshold < 1 {
            panic!(
                "{}", format!(
                    "Success threshold {} cannot exceed success number of sides {} or be less than 1",
                    success_threshold, sides
                ).as_str()
            );
        };

        Die { sides, success_threshold }
    }
}
