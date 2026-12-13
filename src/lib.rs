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
            println!("Running day {}", day.get_config().day_number);

            let result_a = day.run_part_a();
            let result_b = day.run_part_b();

            println!("Result part A: {}", result_a);
            println!("Result part B: {}", result_b);
            println!("-----------------------------");   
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