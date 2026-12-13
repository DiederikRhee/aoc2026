mod common;
mod day1;
mod day2;
mod day3;

pub struct Days {
    pub days: Vec<Box<dyn common::Day>>,
}

impl Days {
    pub fn run(&self) {
        for day in self.days.iter() {
            day.run_part_a();
            day.run_part_b();
        }
    }
}

pub fn run() {  

    let days = Days {
        days: vec![
            Box::new(day1::Day1::new()),
            Box::new(day2::Day2::new()),
            Box::new(day3::Day3::new()),
        ]
    };

    days.run();
}