use std::fs;
use array2d::{Array2D, Error};

pub fn get_input_string(day: u32) -> String  {
    fs::read_to_string(&format!("inputs\\day{}.txt", day)).expect("Failed to read input file")
}

pub fn get_input_lines(day: u32) -> Vec<String>  {
    let input: String = get_input_string(day);

    return input.split("\n").filter(|line| !line.is_empty()).map(|s| s.to_string()).collect();
}


pub fn get_input_array_2d(day: u32) -> Array2D<char>  {
    let lines = get_input_lines(day);

    let chars = lines.iter().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();

    return Array2D::from_rows(&chars).expect("Failed to create 2D array");
}




