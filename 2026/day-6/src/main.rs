use std::{fs, io::Read};
fn main() -> std::io::Result<()> {
    let do_part_two: bool =
        std::env::args().nth(1).unwrap_or(String::from("one")) == String::from("two");
    let mut file = fs::File::open("input.txt")?;
    let mut buffer = String::new();

    file.read_to_string(&mut buffer)?;

    Ok(())
}
