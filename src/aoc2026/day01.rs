use std::collections::HashMap;

pub fn part01(file_path: &str) -> usize {
    let puzzle_input: String = std::fs::read_to_string(file_path).unwrap();
    let mut occurrence: HashMap<usize, usize> = HashMap::new();
    puzzle_input.lines().for_each(|line| {
        let id = line.parse::<usize>().unwrap();
        occurrence.entry(id).and_modify(|e| *e += 1).or_insert(0);
    });

    let mut occurrence: Vec<(&usize, &usize)> = occurrence.iter().collect();
    occurrence.sort_unstable_by_key(|(_, v)| **v);

    let len = occurrence.len();

    occurrence[len - 1].0 * occurrence[len - 2].0 * occurrence[len - 3].0
}

pub fn part02(file_path: &str) -> usize {
    let puzzle_input: String = std::fs::read_to_string(file_path).unwrap();
    let mut occurrence: HashMap<usize, usize> = HashMap::new();
    puzzle_input.lines().for_each(|line| {
        let id = line.parse::<usize>().unwrap();
        occurrence.entry(id).and_modify(|e| *e += 1).or_insert(0);
    });

    let mut occurrence: Vec<(&usize, &usize)> = occurrence.iter().collect();
    occurrence.sort_unstable_by_key(|(_, v)| **v);

    occurrence[0].0 * occurrence[1].0 * occurrence[2].0
}
