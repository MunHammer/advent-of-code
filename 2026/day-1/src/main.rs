use std::{fs, io::Read};
fn main() -> std::io::Result<()> {
    let part_two: bool =
        std::env::args().nth(1).unwrap_or(String::from("one")) == String::from("two");
    let mut file = fs::File::open("input.txt")?;
    let mut buffer = String::new();
    let mut ids: Vec<(u32, u32)> = Vec::new();

    file.read_to_string(&mut buffer)?;

    for id in buffer
        .split_terminator("\n")
        .map(|id| id.parse::<u32>().unwrap())
    {
        if let Some((_, freq)) = ids.iter_mut().find(|x| x.0 == id) {
            *freq += 1;
        } else {
            ids.push((id, 0));
        }
    }

    ids.sort_by(|(_, a), (_, b)| if part_two { a.cmp(b) } else { b.cmp(a) });

    println!(
        "Result of part {}: {}",
        if part_two { "two" } else { "one" },
        ids[0].0 * ids[1].0 * ids[2].0
    );
    Ok(())
}
