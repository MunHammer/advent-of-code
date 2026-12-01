use std::{fs, io::Read};
const PART_TWO: bool = true;
fn main() -> std::io::Result<()> {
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
    ids.sort_by(|(_, a), (_, b)| if PART_TWO { a.cmp(b) } else { b.cmp(a) });
    println!("{:#?}, {:#?}, {:#?}", ids[0], ids[1], ids[2]);
    println!("Result: {}", ids[0].0 * ids[1].0 * ids[2].0);
    Ok(())
}
