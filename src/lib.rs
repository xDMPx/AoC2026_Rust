pub mod aoc2026;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_input() {
        let day01_part1 = aoc2026::day01::part01("./test_puzzle_input/day01.txt");
        assert_eq!(day01_part1, 186276);
        let day01_part2 = aoc2026::day01::part02("./test_puzzle_input/day01.txt");
        assert_eq!(day01_part2, 193050);
    }
}
