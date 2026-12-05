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

pub fn part02(file_path: &str) -> usize {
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

            let trees = map
                .iter()
                .enumerate()
                .filter(|(j, _)| *j > y)
                .map(|(j, r)| {
                    (
                        j,
                        r.iter()
                            .enumerate()
                            .take(x)
                            .filter(|(_, c)| **c == '#')
                            .map(|(i, _)| i),
                    )
                });

            for (y2, row) in trees {
                for x2 in row {
                    let dx = x - x2;
                    let dy = y2 - y;
                    if y + dx >= map.len()
                        || x + dy >= map.len()
                        || y2 + dx >= map.len()
                        || x2 + dy >= map.len()
                    {
                        continue;
                    }
                    let y3 = y + dx;
                    let y4 = y2 + dx;
                    let x3 = x + dy;
                    let x4 = x2 + dy;

                    if map[y3][x3] == '#' && map[y4][x4] == '#' {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}
