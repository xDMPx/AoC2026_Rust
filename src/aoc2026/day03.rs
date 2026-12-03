pub fn part01(file_path: &str) -> usize {
    let puzzle_input: String = std::fs::read_to_string(file_path).unwrap();
    let map: Vec<Vec<char>> = puzzle_input
        .trim()
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect();

    let mut squares = 0;

    for y in 0..map.len() {
        for x in 0..map[y].len() {
            if map[y][x] == '.' {
                continue;
            }

            let trees = map[y]
                .iter()
                .enumerate()
                .skip(x + 1)
                .filter(|(_, c)| **c == '#')
                .map(|(i, _)| i);

            for t in trees {
                let length = t - x;
                if y + length >= map.len() {
                    continue;
                }
                if map[y + length][x] == '#' && map[y + length][t] == '#' {
                    squares += 1;
                }
            }
        }
    }

    squares
}
