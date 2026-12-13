use crate::days::Day;
use crate::days::DayConfig;
use for_else::for_;

struct Point2d {
    pub row: i32,
    pub col: i32,
}

struct Vector2d {
    pub row_dist: i32,
    pub col_dist: i32,
}

impl Vector2d {
    fn rotate_90_deg(&mut self) {
        let row_dist = self.row_dist;
        self.row_dist = self.col_dist;
        self.col_dist = -row_dist;
    }
}

fn is_tree(char: char) -> bool {
    return char == '#';
}

fn is_tree_at(matrix: &array2d::Array2D<char>, point: &Point2d) -> bool {
    let char: &char = matrix
        .get(point.row as usize, point.col as usize)
        .unwrap_or(&' ');
    return is_tree(*char);
}

pub struct Day3 {
    config: DayConfig,
}

impl Day3 {
    pub fn new() -> Self {
        Self {
            config: DayConfig { day_number: 3 },
        }
    }
}

impl Day for Day3 {
    fn get_config(&self) -> &DayConfig {
        return &self.config;
    }

    fn run_part_a(&self) -> i32 {
        let input = self.config.get_input_array_2d(None);

        let mut square_count = 0;

        for col in 0..input.column_len() as i32 {
            for row in 0..input.row_len() as i32 {
                let base_point = Point2d { row: row, col: col };
                if is_tree_at(&input, &base_point) {
                    let max_size = std::cmp::min(
                        input.column_len() as i32 - col,
                        input.row_len() as i32 - row,
                    );
                    for size in 1..max_size {
                        let mut vector = Vector2d {
                            row_dist: 0,
                            col_dist: size,
                        };

                        let mut position = Point2d {
                            row: base_point.row,
                            col: base_point.col,
                        };
                        for_! {_ in 0..3 {
                            position.row += vector.row_dist;
                            position.col += vector.col_dist;

                            if !is_tree_at(&input, &position) {
                                break;
                            }
                            vector.rotate_90_deg()

                        } else {
                            square_count += 1;
                        }}
                    }
                }
            }
        }

        return square_count;
    }

    fn run_part_b(&self) -> i32 {
        let input = self.config.get_input_array_2d(None);

        let mut square_count = 0;

        for col in 0..input.column_len() as i32 {
            for row in 0..input.row_len() as i32 {
                let base_point = Point2d { row: row, col: col };
                if is_tree_at(&input, &base_point) {
                    for col2 in col + 1..input.column_len() as i32 {
                        for row2 in row..input.row_len() as i32 {
                            let mut other_point = Point2d {
                                row: row2,
                                col: col2,
                            };
                            if is_tree_at(&input, &other_point) {
                                let mut vector = Vector2d {
                                    row_dist: other_point.row - base_point.row,
                                    col_dist: other_point.col - base_point.col,
                                };
                                for_! {_ in 0..2 {
                                    vector.rotate_90_deg();
                                    other_point.row += vector.row_dist;
                                    other_point.col += vector.col_dist;

                                    if !is_tree_at(&input, &other_point) {
                                        break;
                                    }

                                } else {
                                    square_count += 1;
                                }}
                            }
                        }
                    }
                }
            }
        }

        return square_count;
    }
}
