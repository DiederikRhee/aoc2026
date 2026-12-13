mod days;


pub fn run() {  
    let days : Vec<Box<dyn days::Day>> = days::create_all();

    for day in days.iter() {
        println!("Running day {}", day.get_config().day_number);

        let result_a = day.run_part_a();
        let result_b = day.run_part_b();

        println!("Result part A: {}", result_a);
        println!("Result part B: {}", result_b);
        println!("-----------------------------");   
    }
}