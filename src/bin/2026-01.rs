advent_of_code::solution!(2026, 1);

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let mut top_three = [0u64; 3];
    let mut ids = input
        .split('\n')
        .flat_map(str::parse::<u64>)
        .collect::<Vec<_>>();
    // ids.sort_unstable();
    top_three = [ids[0], ids[1], ids[2]];

    Some(top_three.iter().product())
}

#[must_use]
pub const fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", YEAR, DAY).unwrap());
        assert_eq!(result, Some(186_276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", YEAR, DAY).unwrap());
        assert_eq!(result, None);
    }
}
