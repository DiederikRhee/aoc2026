use array2d::Array2D;
use std::fs;

pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;

pub struct DayConfig {
    pub day_number: u32,
}

impl DayConfig {
    pub fn get_input_string(&self, postfix: Option<&str>) -> String {
        let postfix_str = postfix.unwrap_or_else(|| "");
        fs::read_to_string(&format!(
            "inputs\\day{}{}.txt",
            self.day_number, postfix_str
        ))
        .expect("Failed to read input file")
    }

    pub fn get_input_lines(&self, postfix: Option<&str>) -> Vec<String> {
        let input: String = self.get_input_string(postfix);

        return input
            .split("\n")
            .filter(|line| !line.is_empty())
            .map(|s| s.trim().to_string())
            .collect();
    }

    pub fn get_input_array_2d(&self, postfix: Option<&str>) -> Array2D<char> {
        let lines = self.get_input_lines(postfix);

        let chars = lines
            .iter()
            .map(|line| line.chars().collect::<Vec<char>>())
            .collect::<Vec<Vec<char>>>();

        return Array2D::from_rows(&chars).expect("Failed to create 2D array");
    }
}

pub trait Day {
    fn get_config(&self) -> &DayConfig;
    fn run_part_a(&self) -> i32;
    fn run_part_b(&self) -> i32;
}

pub fn create_all() -> Vec<Box<dyn Day>> {
    return vec![
        Box::new(day1::Day1::new()),
        Box::new(day2::Day2::new()),
        Box::new(day3::Day3::new()),
        Box::new(day4::Day4::new()),
        Box::new(day5::Day5::new()),
        Box::new(day6::Day6::new()),
    ];
}
