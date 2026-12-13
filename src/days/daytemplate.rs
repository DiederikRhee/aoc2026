use crate::days::Day;
use crate::days::DayConfig;

pub struct Day4 {
    config: DayConfig,
}

impl Day4 {
    pub fn new() -> Self {
        Self {
            config: DayConfig { day_number: 4 },
        }
    }
}

impl Day for Day4 {
    fn get_config(&self) -> &DayConfig {
        return &self.config;
    }

    fn run_part_a(&self) -> i32 {
        return 0;
    }

    fn run_part_b(&self) -> i32 {
        return 0;
    }
}
