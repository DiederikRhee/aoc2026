use crate::days::common;

pub struct Day1 {
    config: common::DayConfig,    
}

impl Day1 {
    pub fn new() -> Self {
        Self {
            config: common::DayConfig{day_number: 1},
        }
    }
    
    fn get_numbers_in_order(&self) -> (Vec<i32>, Vec<usize>) {
        let lines = self.config.get_input_lines(None);

        let mut input_numbers: Vec<i32> = Vec::new();

        for line in lines {
            let number = line.parse::<i32>().unwrap_or(0);
            input_numbers.push(number);
        }

        let mut unique_numbers: Vec<i32> = Vec::new();
        let mut unique_numbers_counts: Vec<i32> = Vec::new();

        for number in input_numbers {
            let occurance = unique_numbers.iter().position(|&x| x == number);
            if occurance.is_none() {
                unique_numbers.push(number);
                unique_numbers_counts.push(1);
            }
            else {
                unique_numbers_counts[occurance.unwrap()] += 1;
            }
        }

        let mut sorted_indexes = (0..unique_numbers_counts.len()).collect::<Vec<_>>();
        sorted_indexes.sort_by_key(|&i| &unique_numbers_counts[i]);

        return (unique_numbers, sorted_indexes);
    }
}

impl common::Day for Day1 {
    fn get_config(&self) -> &common::DayConfig {
        return &self.config;
    }

    fn run_part_a(&self) -> i32 {
        let (unique_numbers, sorted_indexes) = self.get_numbers_in_order();

        let a_number1 = unique_numbers[sorted_indexes[sorted_indexes.len() - 1]];
        let a_number2 = unique_numbers[sorted_indexes[sorted_indexes.len() - 2]];
        let a_number3 = unique_numbers[sorted_indexes[sorted_indexes.len() - 3]];

       return a_number1 * a_number2 * a_number3;
    }

    fn run_part_b(&self) -> i32 {
        let (unique_numbers, sorted_indexes) = self.get_numbers_in_order();

        let b_number1 = unique_numbers[sorted_indexes[0]];
        let b_number2 = unique_numbers[sorted_indexes[1]];
        let b_number3 = unique_numbers[sorted_indexes[2]];

        return b_number1 * b_number2 * b_number3;
    }
}