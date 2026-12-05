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

        let day02_part1 = aoc2026::day02::part01("./test_puzzle_input/day02.txt");
        assert_eq!(day02_part1, 16);
        let day02_part1 = aoc2026::day02::part01("./test_puzzle_input/day02_1.txt");
        assert_eq!(day02_part1, 11);
        let day02_part1 = aoc2026::day02::part01("./test_puzzle_input/day02_2.txt");
        assert_eq!(day02_part1, 30);
        let day02_part1 = aoc2026::day02::part01("./test_puzzle_input/day02_3.txt");
        assert_eq!(day02_part1, 35);
        let day02_part2 = aoc2026::day02::part02("./test_puzzle_input/day02_4.txt");
        assert_eq!(day02_part2, 32);
        let day02_part2 = aoc2026::day02::part02("./test_puzzle_input/day02_5.txt");
        assert_eq!(day02_part2, 33);
        let day02_part2 = aoc2026::day02::part02("./test_puzzle_input/day02_6.txt");
        assert_eq!(day02_part2, 55);
        let day02_part2 = aoc2026::day02::part02("./test_puzzle_input/day02_7.txt");
        assert_eq!(day02_part2, 103);

        let day03_part1 = aoc2026::day03::part01("./test_puzzle_input/day03.txt");
        assert_eq!(day03_part1, 1);
        let day03_part1 = aoc2026::day03::part01("./test_puzzle_input/day03_1.txt");
        assert_eq!(day03_part1, 2);
        let day03_part1 = aoc2026::day03::part01("./test_puzzle_input/day03_2.txt");
        assert_eq!(day03_part1, 5);
        let day03_part1 = aoc2026::day03::part01("./test_puzzle_input/day03_3.txt");
        assert_eq!(day03_part1, 30);

        let day03_part2 = aoc2026::day03::part02("./test_puzzle_input/day03_4.txt");
        assert_eq!(day03_part2, 1);
        let day03_part2 = aoc2026::day03::part02("./test_puzzle_input/day03_5.txt");
        assert_eq!(day03_part2, 6);
        let day03_part2 = aoc2026::day03::part02("./test_puzzle_input/day03_6.txt");
        assert_eq!(day03_part2, 5);
        let day03_part2 = aoc2026::day03::part02("./test_puzzle_input/day03_7.txt");
        assert_eq!(day03_part2, 196);
    }
}
