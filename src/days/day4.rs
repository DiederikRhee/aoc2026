use crate::days::Day;
use crate::days::DayConfig;

pub struct Day4 {
    config: DayConfig,
    lines: Vec<String>,
}

impl Day4 {
    pub fn new() -> Self {
        let config = DayConfig { day_number: 4 };
        let lines = config.get_input_lines(None);

        Self {
            config: config,
            lines: lines,
        }
    }

    const QUESTION_MARK: char = '?';
}

fn min_instructions_for_barcode(barcode: &str) -> usize {
    let barcode_chars: Vec<char> = barcode.chars().collect();
    for instruct_count in 1..barcode.len() + 1 {
        let mut succeed = true;
        for i in 0..instruct_count {
            let mut color = Day4::QUESTION_MARK;
            let mut j = i;
            while j < barcode.len() {
                let barcode_char = barcode_chars[j];
                if barcode_char != Day4::QUESTION_MARK {
                    if color == Day4::QUESTION_MARK {
                        color = barcode_char;
                    } else if color != barcode_char {
                        succeed = false;
                        break;
                    }
                }
                j += instruct_count;
            }
        }

        if succeed {
            return instruct_count;
        }
    }
    return 0;
}

impl Day for Day4 {
    fn get_config(&self) -> &DayConfig {
        return &self.config;
    }

    fn run_part_a(&self) -> i32 {
        let mut instructions_sum = 0;
        for line in &self.lines {
            let count = min_instructions_for_barcode(line);
            instructions_sum += count;
        }
        return instructions_sum as i32;
    }

    fn run_part_b(&self) -> i32 {
        let lines = &self.lines.join("");
        return min_instructions_for_barcode(lines) as i32;
    }
}
