use crate::days::Day;
use crate::days::DayConfig;
use regex::Regex;
use std::collections::HashSet;

pub struct Day5 {
    config: DayConfig,
    input: String,
}

impl Day5 {
    pub fn new() -> Self {
        let config = DayConfig { day_number: 5 };
        let input = config.get_input_string(None);

        Self {
            config: config,
            input: input,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Button {
    Append(String),
    Multiply(i64),
    Divide(i64),
    Replace { from: String, to: String },
    Oct,
    Bksp,
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

impl Button {
    pub fn from_token(input: &str) -> Option<Self> {
        if input == "oct" {
            Some(Self::Oct)
        } else if input == "bksp" {
            Some(Self::Bksp)
        } else if let Some(rest) = input.strip_prefix('*') {
            is_digits(rest)
                .then(|| rest.parse().ok())
                .flatten()
                .map(Self::Multiply)
        } else if let Some(rest) = input.strip_prefix('/') {
            let divisor = is_digits(rest)
                .then(|| rest.parse::<i64>().ok())
                .flatten()?;
            (divisor != 0).then_some(Self::Divide(divisor))
        } else if let Some((from, to)) = input.split_once("->") {
            (is_digits(from) && is_digits(to)).then(|| Self::Replace {
                from: from.to_owned(),
                to: to.to_owned(),
            })
        } else if is_digits(input) {
            Some(Self::Append(input.to_owned()))
        } else {
            None
        }
    }

    pub fn apply(&self, value: i64) -> i64 {
        match self {
            Self::Append(digits) => {
                if value == 0 {
                    digits.parse().unwrap_or(0)
                } else {
                    format!("{value}{digits}").parse().unwrap_or(value)
                }
            }
            Self::Multiply(a) => value * a,
            Self::Divide(a) => value.div_euclid(*a),
            Self::Replace { from, to } => value
                .to_string()
                .replace(from.as_str(), to.as_str())
                .parse()
                .unwrap_or(0),
            Self::Oct => format!("{value:o}").parse().unwrap_or(0),
            Self::Bksp => value / 10,
        }
    }
}

fn build_buttons_from_str(string: &str) -> Vec<Button> {
    let re = Regex::new(r"\[([^\]]+)\]").unwrap();

    let mut buttons = Vec::<Button>::new();
    for cap in re.captures_iter(string) {
        let button = cap.get(1).unwrap().as_str();

        buttons.push(Button::from_token(button).unwrap());
    }

    return buttons;
}

pub fn sequences_up_to_3(buttons: &[Button]) -> Vec<Vec<&Button>> {
    let mut results = Vec::new();

    for a in buttons {
        results.push(vec![a]);

        for b in buttons {
            results.push(vec![a, b]);

            for c in buttons {
                results.push(vec![a, b, c]);
            }
        }
    }

    results
}

impl Day for Day5 {
    fn get_config(&self) -> &DayConfig {
        return &self.config;
    }

    fn run_part_a(&self) -> i32 {
        let buttons = build_buttons_from_str(self.input.as_str());
        let sequences = sequences_up_to_3(&buttons);

        let mut reachable = HashSet::new();
        reachable.insert(0_i64);

        for sequence in sequences {
            let mut display: i64 = 0;
            for button in sequence {
                display = button.apply(display);
            }
            reachable.insert(display);
        }

        let total_sum: i64 = reachable.into_iter().sum();
        total_sum as i32
    }

    fn run_part_b(&self) -> i32 {
        return 0;
    }
}
