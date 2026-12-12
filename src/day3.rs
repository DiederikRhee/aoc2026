
use crate::utils;

pub fn is_tree(char: char) -> bool {
    return char == '#';
}

pub fn is_tree_at(matrix: &array2d::Array2D<char>, row: usize, col: usize) -> bool {
    let char: &char = matrix.get(row, col).unwrap_or(&' ');
    return is_tree(*char);
}

pub fn a() {
    let input = utils::get_input_array_2d(3);

    let mut square_count = 0;

    for col in 0..input.column_len() {
        for row in 0..input.row_len() {
            if (is_tree_at(&input, row, col)) {
                let max_size = std::cmp::min(input.column_len() - col, input.row_len() - row);
                for size in 1..max_size {
                    if  is_tree_at(&input, row + size, col) &&
                        is_tree_at(&input, row, col + size) && 
                        is_tree_at(&input, row + size, col + size) {
                        square_count += 1;
                    }
                }


            }
        }
    }

    println!("square_count = {}", square_count);
}


pub fn b() {
    
}
