use crate::days::Day;
use crate::days::DayConfig;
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

struct Light {
    id: u32,
    connections: Vec<u32>,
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

        return 0;
    }

    fn run_part_b(&self) -> i32 {
        return 0;
    }
}
