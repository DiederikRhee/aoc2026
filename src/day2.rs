
use crate::utils;


const WAYPOINTS : [char; 6] = ['r','o','y','g','b','v'];

fn step(from: char, to: char) -> i32 {

    let mut from_index: i32 = -1;
    let mut to_index :i32 = -1;

    for (i, &waypoint) in WAYPOINTS.iter().enumerate() {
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
        return (to_index - from_index) + WAYPOINTS.len() as i32;
    }
}

pub fn a() {
    let input = utils::get_input_string(2, None);

    let mut current = 'r';
    let mut total_dist = 0;
    for char in input.chars() {
        if char == '\n' {
            continue;
        }

        let distance = step(current, char);
        total_dist += distance;

        current = char;
        
    }
    println!("{}", total_dist);
}


pub fn b() {
    let input = utils::get_input_string(2, None);

    let mut instructions = input.chars().filter(|&c| c != '\n').collect::<Vec<char>>();

    let mut current = 'r';
    let mut total_dist = 0;

    for _step_index in 0..instructions.len() {   
        let mut max_distance = 0;
        let mut instruction_index = 0;
        for waypoint in WAYPOINTS {
            let position_in_instruction = instructions.iter().position(|&r| r == waypoint);
            if position_in_instruction.is_some() {
                let distance = step(current, waypoint);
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
        
    println!("{}", total_dist);
}
