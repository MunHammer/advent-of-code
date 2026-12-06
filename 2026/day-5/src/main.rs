use itertools::{Itertools, repeat_n};
use std::{fs, io::Read};
#[derive(Debug, Clone, Copy)]
enum Button {
    Append(char),
    Multiply(u8),
    Divide(u8),
    Replace(char, char),
    Octal,
    Backspace,
}
#[derive(Debug, Clone)]
struct ButtonSequence(Vec<Button>);
#[derive(Debug, Clone)]
struct PossibleButtons(Vec<Button>);

impl From<String> for PossibleButtons {
    fn from(value: String) -> Self {
        let mut possibles: Vec<Button> = Vec::new();
        for button in value.split(' ') {
            if button.trim().is_empty() {
                continue;
            }
            possibles.push(Button::from(button.to_string()));
        }
        PossibleButtons(possibles)
    }
}
impl From<String> for Button {
    fn from(value: String) -> Self {
        match value.chars().nth(1).unwrap() {
            'b' => Button::Backspace,
            'o' => Button::Octal,
            '*' => Button::Multiply(value.chars().nth(2).unwrap().to_digit(10).unwrap() as u8),
            '/' => Button::Divide(value.chars().nth(2).unwrap().to_digit(10).unwrap() as u8),
            c => {
                if value.chars().nth(2).unwrap() == '-' {
                    Button::Replace(c, value.chars().nth(4).unwrap())
                } else {
                    Button::Append(c)
                }
            }
        }
    }
}
impl Button {
    fn apply(&self, mut number: String) -> (String, bool) {
        let mut stopped = false;
        match self {
            Button::Append(num) => {
                if number.len() < 5 {
                    number.push(*num)
                } else {
                    stopped = true;
                }
            }
            Button::Multiply(num) => {
                let temp = (number.parse::<u32>().unwrap() * *num as u32).to_string();
                if temp.len() < 5 {
                    number = temp;
                } else {
                    stopped = true;
                };
            }
            Button::Divide(num) => {
                let temp = (number.parse::<u32>().unwrap() / *num as u32).to_string();
                if temp.len() < 5 {
                    number = temp;
                } else {
                    stopped = true;
                };
            }
            Button::Replace(from, to) => {
                number = number.replace(&from.to_string(), &to.to_string())
            }
            Button::Octal => {
                let temp = format!("{:o}", number.parse::<u32>().unwrap());
                if temp.len() < 5 {
                    number = temp;
                } else {
                    stopped = true;
                }
            }
            Button::Backspace => {
                number.pop();
                if number.is_empty() {
                    number = "0".to_string();
                }
            }
        }
        (number, stopped)
    }
}
impl ButtonSequence {
    fn calculate(self) -> u64 {
        let mut number = "0".to_string();
        for button in self.0 {
            number = button.apply(number).0;
        }
        number.parse().unwrap()
    }
}

fn main() -> std::io::Result<()> {
    let do_part_two: bool =
        std::env::args().nth(1).unwrap_or(String::from("one")) == String::from("two");
    let mut file = fs::File::open("input.txt")?;
    let mut buffer = String::new();

    file.read_to_string(&mut buffer)?;
    if do_part_two {
        println!("{}", part_two(buffer));
    } else {
        println!("{}", part_one(buffer));
    }

    Ok(())
}
fn part_two(string: String) -> u64 {
    let possible_buttons = PossibleButtons::from(string);
    let mut done = vec!["0".to_string()];
    check_tree(&possible_buttons, &"0".to_string(), &mut done);
    done.iter()
        .unique()
        .fold(0, |acc, add| acc + add.parse::<u64>().unwrap())
}
fn check_tree(possible_buttons: &PossibleButtons, state: &String, done: &mut Vec<String>) {
    for button in &possible_buttons.0 {
        let updated = button.apply(state.clone());
        if !updated.1
            && let None = done.iter().find(|s| s == &&updated.0.clone())
        {
            done.push(updated.0.clone());
            check_tree(possible_buttons, &updated.0, done);
        } else {
            done.push(updated.0.clone());
        }
    }
}
fn part_one(string: String) -> u64 {
    let possibles = PossibleButtons::from(string);
    let mut possible_sequences: Vec<ButtonSequence> = Vec::new();
    for i in 1..=3 {
        repeat_n(possibles.0.iter(), i)
            .multi_cartesian_product()
            .map(|seq| possible_sequences.push(ButtonSequence(seq.iter().map(|b| **b).collect())))
            .for_each(drop);
    }
    let mut possible_numbers: Vec<u64> = Vec::new();
    for sequence in possible_sequences {
        dbg!(&sequence);
        possible_numbers.push(sequence.calculate());
    }

    let sum = possible_numbers
        .iter()
        .unique()
        .fold(0, |acc, add| acc + add);
    sum
}
