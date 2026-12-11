use std::fs;


pub fn get_input(day: u32) -> Vec<String>  {
    let input = fs::read_to_string(&format!("inputs\\day{}.txt", day)).expect("Failed to read input file");

    return input.split("\n").filter(|line| !line.is_empty()).map(|s| s.to_string()).collect();
}


