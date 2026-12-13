use std::fs;
use array2d::Array2D;

pub fn get_input_string(day: u32, postfix: Option<&str>) -> String  {
    let postfix_str = postfix.unwrap_or_else(|| "");
    fs::read_to_string(&format!("inputs\\day{}{}.txt", day, postfix_str)).expect("Failed to read input file")
}

pub fn get_input_lines(day: u32, postfix: Option<&str>) -> Vec<String>  {
    let input: String = get_input_string(day, postfix);

    return input.split("\n").filter(|line| !line.is_empty()).map(|s| s.to_string()).collect();
}


pub fn get_input_array_2d(day: u32, postfix: Option<&str>) -> Array2D<char>  {
    let lines = get_input_lines(day, postfix);

    let chars = lines.iter().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();

    return Array2D::from_rows(&chars).expect("Failed to create 2D array");
}




