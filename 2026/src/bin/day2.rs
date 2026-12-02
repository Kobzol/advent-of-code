use aoc2026::Map;

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let pattern_map: Map<u8, usize> = "roygbv".bytes().enumerate().map(|(i, c)| (c, i)).collect();

    let mut input_counts: Map<u8, usize> = input.bytes().fold(Map::default(), |mut map, c| {
        *map.entry(c).or_default() += 1;
        map
    });

    let mut current = b'r';
    let mut distance = 0;

    while let Some((next, count)) = input_counts
        .iter()
        .filter(|(_, count)| **count > 0)
        .max_by_key(|(c, _)| travel(&pattern_map, current, **c))
    {
        distance += travel(&pattern_map, current, *next);
        current = *next;
        input_counts.insert(*next, count.saturating_sub(1));
    }
    println!("{distance}");

    Ok(())
}

fn travel(pattern_map: &Map<u8, usize>, a: u8, b: u8) -> usize {
    let a = pattern_map[&a];
    let b = pattern_map[&b];
    let travel = ((b + pattern_map.len()) - a) % pattern_map.len();
    if travel == 0 { 6 } else { travel }
}

fn part1() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let pattern: Map<u8, usize> = "roygbv".bytes().enumerate().map(|(i, c)| (c, i)).collect();
    let mut current = b'r';
    let mut distance = 0;
    for instruction in input.bytes() {
        distance += travel(&pattern, current, instruction);
        current = instruction;
    }
    println!("{distance}");
    Ok(())
}
