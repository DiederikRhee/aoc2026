use crate::days::Day;
use crate::days::DayConfig;

pub struct Day6 {
    config: DayConfig,
    input: Vec<String>,
}

impl Day6 {
    pub fn new() -> Self {
        let config = DayConfig { day_number: 6 };
        let input = config.get_input_lines(Some("_test"));

        Self { config, input }
    }
}

impl Day for Day6 {
    fn get_config(&self) -> &DayConfig {
        &self.config
    }

    fn run_part_a(&self) -> i32 {
        return 0;
    }

    fn run_part_b(&self) -> i32 {
        return 0;
    }
}
