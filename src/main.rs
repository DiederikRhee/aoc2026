use core::num;
use std::fs;


fn main() {
    let input = fs::read_to_string("inputs\\day1.txt").expect("Failed to read input file");

    let lines= input.split("\n");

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


    let number1 = unique_numbers[sorted_indexes[sorted_indexes.len() - 1]];
    let number2 = unique_numbers[sorted_indexes[sorted_indexes.len() - 2]];
    let number3 = unique_numbers[sorted_indexes[sorted_indexes.len() - 3]];

    println!("Results: {}", number1* number2* number3);


}
