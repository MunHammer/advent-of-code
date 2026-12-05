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
    fn apply(&self, mut number: String) -> String {
        match self {
            Button::Append(num) => number.push(*num),
            Button::Multiply(num) => {
                number = (number.parse::<u16>().unwrap() * *num as u16).to_string()
            }
            Button::Divide(num) => number = (number.parse::<u8>().unwrap() / num).to_string(),
            Button::Replace(from, to) => {
                number = number.replace(&from.to_string(), &to.to_string())
            }
            Button::Octal => number = format!("{:o}", number.parse::<u8>().unwrap()),
            Button::Backspace => {
                number.pop();
                if number.is_empty() {
                    number = "0".to_string();
                }
            }
        }
        number
    }
}
impl ButtonSequence {
    fn calculate(self) -> u64 {
        let mut number = "0".to_string();
        for button in self.0 {
            number = button.apply(number);
        }
        number.parse().unwrap()
    }
}

fn main() -> std::io::Result<()> {
    let part_two: bool =
        std::env::args().nth(1).unwrap_or(String::from("one")) == String::from("two");
    let mut file = fs::File::open("input.txt")?;
    let mut buffer = String::new();

    file.read_to_string(&mut buffer)?;

    let mut possibles = PossibleButtons::from(buffer);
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
    println!("{}", sum);

    Ok(())
}
