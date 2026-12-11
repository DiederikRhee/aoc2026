use std::fs;

pub fn get_input_string(day: u32) -> String  {
    fs::read_to_string(&format!("inputs\\day{}.txt", day)).expect("Failed to read input file")
}

pub fn get_input_lines(day: u32) -> Vec<String>  {
    let input: String = get_input_string(day);

    return input.split("\n").filter(|line| !line.is_empty()).map(|s| s.to_string()).collect();
}


