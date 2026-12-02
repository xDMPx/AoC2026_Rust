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

pub fn part02(file_path: &str) -> usize {
    let puzzle_input: String = std::fs::read_to_string(file_path)
        .unwrap()
        .trim()
        .to_owned();
    let mut instructions: Vec<char> = puzzle_input.chars().collect();
    instructions.sort_unstable();

    let pattern = "roygbv";
    let mut color = 'r';
    let mut total_distance = 0;
    while instructions.len() > 0 {
        if let Some(pos) = instructions.iter().position(|x| *x == color) {
            let l = instructions.len() - 1;
            instructions.swap(pos, l);
            let _ = instructions.pop();
            total_distance += pattern.len();
        } else {
            let p = pattern.chars().position(|x| x == color).unwrap();
            let p = if p > 0 { p - 1 } else { pattern.len() - 1 };
            let mut c = pattern.chars().skip(p).next().unwrap();
            let mut distance = 5;
            while instructions.iter().find(|x| **x == c).is_none() {
                let p = if p > 0 { p - 1 } else { pattern.len() - 1 };
                c = pattern.chars().skip(p).next().unwrap();
                distance -= 1;
            }
            color = c;
            let pos = instructions.iter().position(|x| *x == color).unwrap();
            let l = instructions.len() - 1;
            instructions.swap(pos, l);
            let _ = instructions.pop();
            total_distance += distance;
        }
    }

    total_distance
}
