use crate::utils;


fn step(from: char, to: char) -> i32 {
    let waypoints = ['r','o','y','g','b','v'];

    let mut from_index: i32 = -1;
    let mut to_index :i32 = -1;

    for (i, &waypoint) in waypoints.iter().enumerate() {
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
        return (to_index - from_index) + waypoints.len() as i32;
    }
}

pub fn a() {
    let input =utils::get_input_string(2);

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
