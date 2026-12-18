use std::{collections::HashSet, error::Error, str::FromStr};

struct TreeMap {
    trees: HashSet<(i32, i32)>,
}

impl TreeMap {
    fn num_trees(&self) -> usize {
        self.trees.len()
    }
    fn contains(&self, item: &(i32, i32)) -> bool {
        self.trees.contains(item)
    }
    fn find_squares(&self) -> i32 {
        let mut total_squares = 0;
        for (x, y) in self.trees.iter() {
            let same_row: Vec<(i32, i32)> = self
                .trees
                .iter()
                .filter(|(x_2, y_2)| *x_2 == *x && *y_2 != *y)
                .cloned()
                .collect();
            for (_x_2,y_2) in same_row {
                let delta_y = y_2 - y;
                let other_rows = [x + delta_y, x - delta_y];
                for x_new in other_rows {
                    if [(x_new, *y), (x_new, y_2)].iter().all(|x| self.contains(x)){
                        total_squares += 1;
                    };
                }
            }
        }
        total_squares / 4 // Instead of hashing the squares to deduplicate, just divide the result by 4 lmao. 
    }
}

impl std::str::FromStr for TreeMap {
    type Err = ParseTreesError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        for i in s.chars() {
            match i {
                '.' | '#' | '\n' => (),
                e => return Err(ParseTreesError { invalid_char: e }),
            }
        }
        let trees: HashSet<(i32, i32)> = s
            .lines()
            .enumerate()
            .map(|(i, line)| -> HashSet<(i32, i32)> {
                line.chars()
                    .enumerate()
                    .filter(|(_j, c)| match c {
                        '#' => true,
                        _ => false,
                    })
                    .map(|(j, _c)| (i as i32, j as i32))
                    .collect()
            })
            .reduce(|x, y| {
                let mut out = HashSet::new();
                out.extend(x);
                out.extend(y);
                out
            })
            .unwrap();

        Ok(Self { trees })
    }
}

#[derive(Debug)]
struct ParseTreesError {
    invalid_char: char,
}

impl std::fmt::Display for ParseTreesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid character parsed: {}", self.invalid_char)
    }
}

impl Error for ParseTreesError{}

fn solve_01(input: &str) -> Result<i32, Box<dyn Error>> {
    let trees = TreeMap::from_str(input)?;
    Ok(trees.find_squares())
}

fn main() {
    let input = std::fs::read_to_string("inputs/03.inp").unwrap();
    println!("{}", solve_01(&input).unwrap());
}

#[cfg(test)]
mod tests {
    use std::{str::FromStr};

    use aoc_2026::Example;

    use super::*;
    #[test]
    fn test_parse() {
        let input = "#...#\n.....\n..#.#\n.....\n#.#.#";
        let parsed: TreeMap = TreeMap::from_str(&input).unwrap();
        assert_eq!(parsed.num_trees(), 7);
        assert!(parsed.contains(&(0, 0)));
        assert!(parsed.contains(&(4, 4)));
        assert!(!parsed.contains(&(4, 3)));
    }

    #[test]
    fn test_01() {
        let example = Example::try_from_file("examples/03.toml").unwrap();
        let trees = TreeMap::from_str(&example.input).unwrap();
        assert_eq!(trees.find_squares(),example.expect_a as i32);
    }
}
