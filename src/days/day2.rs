use crate::days::common;

pub struct Day2 {
    config: common::DayConfig,
}

impl Day2 {
    pub fn new() -> Self {
        Self {
            config: common::DayConfig{day_number: 2},
        }
    }

    const WAYPOINTS : [char; 6] = ['r','o','y','g','b','v'];

    fn step(&self, from: char, to: char) -> i32 {

        let mut from_index: i32 = -1;
        let mut to_index :i32 = -1;

        for (i, &waypoint) in Day2::WAYPOINTS.iter().enumerate() {
            if waypoint == from {
                from_index = i as i32;
            }
            if waypoint == to {
                to_index = i as i32;
            }
        }

        if from_index < 0 || to_index < 0 {
            return 0;
        }

        if from_index < to_index {
            return to_index - from_index;
        }
        else {
            return (to_index - from_index) + Day2::WAYPOINTS.len() as i32;
        }
    }
}


impl common::Day for Day2 {
    fn get_config(&self) -> &common::DayConfig {
        return &self.config;
    }
    
    fn run_part_a(&self) -> i32 {
        let input = self.config.get_input_string(None);

        let mut current = 'r';
        let mut total_dist = 0;
        for char in input.chars() {
            if char == '\n' {
                continue;
            }

            let distance = self.step(current, char);
            total_dist += distance;

            current = char;
        
        }
        return total_dist;
    }

    fn run_part_b(&self) -> i32 {
        let input = self.config.get_input_string(None);

        let mut instructions = input.chars().filter(|&c| c != '\n').collect::<Vec<char>>();

        let mut current = 'r';
        let mut total_dist = 0;

        for _step_index in 0..instructions.len() {   
            let mut max_distance = 0;
            let mut instruction_index = 0;
            for waypoint in Day2::WAYPOINTS {
                let position_in_instruction = instructions.iter().position(|&r| r == waypoint);
                if position_in_instruction.is_some() {
                    let distance = self.step(current, waypoint);
                    if distance > max_distance {
                        max_distance = distance;
                        instruction_index = position_in_instruction.unwrap();
                    }
                }
            }

            current =  instructions[instruction_index];
            instructions.remove(instruction_index);
            total_dist += max_distance;

        }
        
        return total_dist;
    }
}

