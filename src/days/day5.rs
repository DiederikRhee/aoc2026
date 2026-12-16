use crate::days::Day;
use crate::days::DayConfig;
use regex::Regex;

pub struct Day5 {
    config: DayConfig,
    input: String,
}

impl Day5 {
    pub fn new() -> Self {
        let config = DayConfig { day_number: 5 };
        let input = config.get_input_string(None);

        Self {
            config: config,
            input: input,
        }
    }
}

fn press_button(mut display: String, button: String) {
    if button == "bksp" {
        if display.len() <= 1 {
            display = "0".to_string();
        } else {
            display.pop();
        }
    } else if button == "oct" {
        let mut display_number = display.parse::<i32>().unwrap();
        if display_number != 0 {
            let mut digits = Vec::new();
            while display_number > 0 {
                digits.push(char::from_digit((display_number % 8) as u32, 8).unwrap());
                display_number /= 8;
            }
            display = digits.into_iter().rev().collect()
        }
    } else if button.contains("->") {
        let numbers: Vec<&str> = button.split("->").collect();
        display = display.replace(numbers[0], numbers[1]);
    } else if button.starts_with("/") {
        let mut display_number = display.parse::<i32>().unwrap();
        let div = button.parse::<i32>().unwrap();
        display_number = display_number / div;
        display = display_number.to_string();
    } else if button.starts_with("*") {
        let mut display_number = display.parse::<i32>().unwrap();
        let mul = button.parse::<i32>().unwrap();
        display_number = display_number * mul;
        display = display_number.to_string();
    } else {
        if display == "0" {
            display = button.to_string();
        } else {
            display += &button;
        }
    }
}

impl Day for Day5 {
    fn get_config(&self) -> &DayConfig {
        return &self.config;
    }

    fn run_part_a(&self) -> i32 {
        let re = Regex::new(r"\[([^\]]+)\]").unwrap();

        let mut display: String = "0".to_string();
        for cap in re.captures_iter(&self.input) {
            let button = cap.get(1).unwrap().as_str();
        }

        return 0;
    }

    fn run_part_b(&self) -> i32 {
        return 0;
    }
}
