use std::{collections::HashMap, fs};

fn solve(file_contents: &str) -> (usize,usize) {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    let values: Vec<usize> = file_contents
        .lines()
        .map(|x| {x.parse().expect("string parsing error in file")})
        .collect();

    for value in values {
        counts.entry(value).and_modify(|x| *x = *x + 1).or_insert(1);
    }

    let mut counts_vec: Vec<(usize, usize)> = counts.into_iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(&a.1));

    let part_1: usize = counts_vec
        .first_chunk::<3>()
        .unwrap()
        .iter()
        .map(|x| x.0)
        .product();

    let part_2: usize = counts_vec
        .last_chunk::<3>()
        .unwrap()
        .iter()
        .map(|x| x.0)
        .product();

    (part_1, part_2)
}

fn main() {
    let file_contents = fs::read_to_string("inputs/01.inp").unwrap();
    let res = solve(&file_contents);
    println!("{:?}", res);
}

#[cfg(test)]
mod tests {
    use aoc_2026::Example;

use crate::solve;

    #[test]
    fn example(){
        let fname = "examples/01.toml";
        let example = Example::try_from_file(fname).unwrap();
        let res = solve(&example.input);
        assert_eq!(res.0, example.expect_a);
        assert_eq!(res.1, example.expect_b);
        
    }
}