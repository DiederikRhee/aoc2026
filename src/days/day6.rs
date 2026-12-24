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
        let input = config.get_input_lines(Some("_test"));

        Self { config, input }
    }
}

#[derive(Debug)]
struct Light {
    id: u32,
    connections: Vec<u32>,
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
        })
        .connections
        .push(id_2);

    lights
        .entry(id_2)
        .or_insert_with(|| Light {
            id: id_2,
            connections: Vec::new(),
        })
        .connections
        .push(id_1);
}

fn process_point(
    point: &Point2d,
    matrix: &mut Array2D<Option<&Light>>,
    lights: &HashMap<u32, Light>,
) {
    println!("{:#?}", point);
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
        let corner_light = lights
            .values()
            .min_by_key(|light| light.connections.len())
            .unwrap();

        if corner_light.connections.len() != 2 {
            panic!(
                "Corner light should have two connections but has {}",
                corner_light.connections.len()
            );
        }

        let mut matrix: Array2D<Option<&Light>> =
            Array2D::filled_with(None, map_dimension as usize, map_dimension as usize);

        let _ = matrix.set(0, 0, Some(corner_light));
        let _ = matrix.set(
            0,
            1,
            Some(lights.get(&corner_light.connections[0]).unwrap()),
        );
        let _ = matrix.set(
            1,
            0,
            Some(lights.get(&corner_light.connections[1]).unwrap()),
        );

        let base_point_count = (2 * map_dimension) - 1;
        for i in 2..base_point_count {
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
                    &lights,
                );
            }
            process_point(&base_point, &mut matrix, &lights);
        }

        //println!("Total lights {}", total_lights);
        //println!("Map dimension {}x{}", map_dimension, map_dimension);
        //println!("Corner light {:#?}", corner_light);
        //println!("{:#?}", lights);

        for row in matrix.rows_iter() {
            for cell in row {
                match cell {
                    Some(value) => print!("{:>4}", value.id),
                    None => print!("{:>4}", "."),
                }
            }
            println!();
        }

        return 0;
    }

    fn run_part_b(&self) -> i32 {
        return 0;
    }
}
