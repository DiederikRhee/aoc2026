use crate::days::Day;
use crate::days::DayConfig;
use array2d::Array2D;
use std::collections::HashMap;

pub struct Day6 {
    config: DayConfig,
    input: Vec<String>,
}

impl Day6 {
    pub fn new() -> Self {
        let config = DayConfig { day_number: 6 };
        let input = config.get_input_lines(None);

        Self { config, input }
    }
}

#[derive(Debug)]
struct Light {
    id: u32,
    connections: Vec<u32>,
    is_placed: bool,
}

#[derive(Debug)]
struct Point2d {
    pub row: i32,
    pub col: i32,
}

fn add_connection(id_1: u32, id_2: u32, lights: &mut HashMap<u32, Light>) {
    lights
        .entry(id_1)
        .or_insert_with(|| Light {
            id: id_1,
            connections: Vec::new(),
            is_placed: false,
        })
        .connections
        .push(id_2);

    lights
        .entry(id_2)
        .or_insert_with(|| Light {
            id: id_2,
            connections: Vec::new(),
            is_placed: false,
        })
        .connections
        .push(id_1);
}

fn place_light(row: usize, column: usize, light: &mut Light, matrix: &mut Array2D<Option<u32>>) {
    light.is_placed = true;
    matrix
        .set(row, column, Some(light.id))
        .expect("point outside matrix");
}

fn neighbors<'a>(
    point: &Point2d,
    matrix: &Array2D<Option<u32>>,
    lights: &'a HashMap<u32, Light>,
) -> Vec<&'a Light> {
    const DIRECTIONS: [(isize, isize); 4] = [
        (0, -1), // left
        (-1, 0), // up
        (0, 1),  // right
        (1, 0),  // down
    ];

    DIRECTIONS
        .iter()
        .filter_map(|&(dr, dc)| {
            let row = (point.row as usize).checked_add_signed(dr)?;
            let col = (point.col as usize).checked_add_signed(dc)?;
            let id = (*matrix.get(row, col)?)?;
            Some(&lights[&id])
        })
        .collect()
}

fn common_connections(lights: &[&Light]) -> Vec<u32> {
    let Some((first, rest)) = lights.split_first() else {
        return Vec::new();
    };

    let mut common = first.connections.clone();
    for light in rest {
        common.retain(|id| light.connections.contains(id));
    }
    return common;
}

fn process_point(
    point: &Point2d,
    matrix: &mut Array2D<Option<u32>>,
    lights: &mut HashMap<u32, Light>,
) {
    let neighbors = neighbors(point, matrix, lights);
    assert!(
        !neighbors.is_empty(),
        "Point {point:#?} seems to have no neighbor"
    );

    let next_id = common_connections(&neighbors)
        .into_iter()
        .find(|id| !lights[id].is_placed)
        .unwrap_or_else(|| panic!("No unplaced light fits at {point:#?}"));

    place_light(
        point.row as usize,
        point.col as usize,
        lights.get_mut(&next_id).unwrap(),
        matrix,
    );
}

impl Day for Day6 {
    fn get_config(&self) -> &DayConfig {
        &self.config
    }

    fn run_part_a(&self) -> i32 {
        let mut lights: HashMap<u32, Light> = HashMap::new();

        for line in &self.input {
            let splitted: Vec<&str> = line.split("-").collect();
            let base_light_id = splitted[0].parse::<u32>().unwrap();
            let connections = splitted[1]
                .split(",")
                .map(|item| item.parse::<u32>().unwrap());

            for connection_to in connections {
                add_connection(base_light_id, connection_to, &mut lights);
            }
        }

        let total_lights = lights.len();
        let map_dimension = (total_lights as f64).sqrt() as i32;
        let last_col_row = map_dimension - 1;
        let corner_id = lights
            .values()
            .min_by_key(|light| (light.connections.len(), light.id))
            .unwrap()
            .id;

        let corner_light = lights.get_mut(&corner_id).unwrap();

        if corner_light.connections.len() != 2 {
            panic!(
                "Corner light should have two connections but has {}",
                corner_light.connections.len()
            );
        }

        let mut matrix: Array2D<Option<u32>> =
            Array2D::filled_with(None, map_dimension as usize, map_dimension as usize);

        place_light(0, 0, corner_light, &mut matrix);

        let base_point_count = (2 * map_dimension) - 1;
        for i in 1..base_point_count {
            let first_half = i <= last_col_row;
            let base_point = if first_half {
                Point2d { row: 0, col: i }
            } else {
                Point2d {
                    row: i - last_col_row,
                    col: last_col_row,
                }
            };

            let other_count = if first_half {
                i
            } else {
                base_point_count - i - 1
            };

            for j in 0..other_count {
                process_point(
                    &Point2d {
                        row: base_point.row + j + 1,
                        col: base_point.col - j - 1,
                    },
                    &mut matrix,
                    &mut lights,
                );
            }
            process_point(&base_point, &mut matrix, &mut lights);
        }

        return matrix
            .get((map_dimension / 2) as usize, (map_dimension / 2) as usize)
            .unwrap()
            .unwrap() as i32;
    }

    fn run_part_b(&self) -> i32 {
        return 0;
    }
}
