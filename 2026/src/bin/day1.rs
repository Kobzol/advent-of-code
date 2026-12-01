use aoc2026::{Map, StrExt};

fn main() -> anyhow::Result<()> {
    let file = std::fs::read_to_string("input.txt")?;
    let counts =
        file.lines()
            .map(|l| l.to_u32())
            .fold(Map::default(), |mut m: Map<u32, u32>, item| {
                *m.entry(item).or_default() += 1;
                m
            });
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by(|a, b| a.1.cmp(&b.1));
    let ret = counts.iter().take(3).map(|v| v.0).product::<u32>();
    println!("{ret}");

    Ok(())
}
