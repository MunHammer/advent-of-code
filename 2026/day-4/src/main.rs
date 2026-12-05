use itertools::Itertools;
use std::{fs, io::Read};

#[derive(Copy, Clone, PartialEq, Debug, Eq, PartialOrd, Ord)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}
#[derive(Debug)]
struct Barcode(pub Vec<Colour>);

fn main() -> std::io::Result<()> {
    let part_two: bool =
        std::env::args().nth(1).unwrap_or(String::from("one")) == String::from("two");
    let mut file = fs::File::open("input.txt")?;
    let mut buffer = String::new();
    let mut barcodes: Vec<Barcode> = Vec::new();
    let mut instructions: u128 = 0;

    file.read_to_string(&mut buffer)?;

    buffer.split_terminator("\n").for_each(|line| {
        barcodes.push(Barcode(
            line.chars()
                .filter(|c| *c != '\n')
                .map(|c| match c {
                    'r' => Colour::Red,
                    'o' => Colour::Orange,
                    'y' => Colour::Yellow,
                    'g' => Colour::Green,
                    'b' => Colour::Blue,
                    'v' => Colour::Violet,
                    '?' => Colour::Unknown,
                    _ => unreachable!(),
                })
                .collect(),
        ))
    });

    for barcode in &barcodes {
        let pattern: Vec<Colour> = barcode
            .0
            .iter()
            .filter_map(|c| {
                if *c != Colour::Unknown {
                    Some(*c)
                } else {
                    None
                }
            })
            .collect();
        'outer: for i in 1..pattern.len() {
            for pattern in pattern.iter().permutations(i) {
                let mut same = true;
                let repeated_pattern: Vec<Colour> = pattern
                    .iter()
                    .cycle()
                    .take(barcode.0.len())
                    .map(|c| **c)
                    .collect();
                for i in 0..(barcode.0.len()) {
                    if repeated_pattern[i] != barcode.0[i] && barcode.0[i] != Colour::Unknown {
                        same = false;
                        break;
                    }
                }
                if same {
                    instructions += pattern.len() as u128;
                    println!("{:?} == {:?}", pattern, barcode);
                    break 'outer;
                }
            }
        }
        // for colour in &barcode.0 {
        //     pattern.push(*colour);
        //     if barcode_len.is_multiple_of(pattern.len()) {
        //         continue;
        //     }
        //     let repeated = pattern.repeat(barcode_len);
        //     let mut same = true;
        //     for i in 0..barcode_len {
        //         if repeated[i] != barcode.0[i] || barcode.0[i] != Colour::Unknown {
        //             same = false;
        //             break;
        //         }
        //     }
        //     if same {
        //         instructions += pattern.len() as u128;
        //         changed = true;
        //         break;
        //     }
        // }
        // if !changed {
        //     instructions += pattern.len() as u128;
        // }
        // println!("{:#?}", pattern);
    }
    println!("{}", instructions);

    Ok(())
}
