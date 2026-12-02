pub fn part01(file_path: &str) -> usize {
    let puzzle_input: String = std::fs::read_to_string(file_path)
        .unwrap()
        .trim()
        .to_owned();
    let instructions = puzzle_input.chars();

    let pattern = "roygbv".to_owned();
    let pattern = pattern.repeat(2);
    let mut position = 0;

    let mut total_distance = 0;
    for i in instructions {
        let x = pattern
            .chars()
            .skip(position + 1)
            .position(|x| x == i)
            .unwrap()
            + 1;
        position = (position + x) % (pattern.len() / 2);

        total_distance += x;
    }

    total_distance
}
