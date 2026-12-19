use std::{collections::HashSet, error::Error, str::FromStr};

struct TreeMap {
    trees: HashSet<(i32, i32)>,
}

impl TreeMap {
    #[cfg(test)]
    fn num_trees(&self) -> usize {
        self.trees.len()
    }
    fn contains(&self, item: &(i32, i32)) -> bool {
        self.trees.contains(item)
    }
    fn find_aligned_squares(&self) -> i32 {
        let mut total_squares = 0;
        for (x, y) in self.trees.iter() {
            let same_row: Vec<(i32, i32)> = self
                .trees
                .iter()
                .filter(|(x_2, y_2)| *x_2 == *x && *y_2 != *y)
                .cloned()
                .collect();
            for (_x_2, y_2) in same_row {
                let delta_y = y_2 - y;
                let other_rows = [x + delta_y, x - delta_y];
                for x_new in other_rows {
                    if [(x_new, *y), (x_new, y_2)].iter().all(|x| self.contains(x)) {
                        total_squares += 1;
                    };
                }
            }
        }
        total_squares / 4 // Instead of hashing the squares to deduplicate, just divide the result by 4 lmao. 
    }
    fn find_all_squares(&self) -> i32 {
        let mut total_squares = 0;
        for (x, y) in self.trees.iter() {
            for (x_2, y_2) in self.trees.iter() {
                let delta_y = y_2 - y;
                let delta_x = x_2 - x;
                if delta_y == 0 && delta_x == 0 {
                    continue;
                }
                let coeffs = [1, -1];
                for coeff in coeffs {
                    let other_corners = [(x, y), (x_2, y_2)].map(|(x_old, y_old)| {
                        (x_old + (coeff * delta_y), y_old - (coeff * delta_x))
                    });
                    if other_corners.iter().all(|x| self.contains(x)) {
                        total_squares += 1;
                    };
                }
            }
        }
        total_squares / 8 // Instead of hashing the squares to deduplicate, just divide the result by **8** lmao. 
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

impl Error for ParseTreesError {}

fn solve_01(input: &str) -> Result<i32, Box<dyn Error>> {
    let trees = TreeMap::from_str(input)?;
    Ok(trees.find_aligned_squares())
}

fn solve_02(input: &str) -> Result<i32, Box<dyn Error>> {
    let trees = TreeMap::from_str(input)?;
    Ok(trees.find_all_squares())
}

fn main() {
    let input = std::fs::read_to_string("inputs/03.inp").unwrap();
    println!("{}", solve_01(&input).unwrap());
    println!("{}", solve_02(&input).unwrap());
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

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
        assert_eq!(solve_01(&example.input).unwrap(), example.expect_a as i32);
    }
    #[test]
    fn test_02() {
        let fnames = [
            "examples/03.toml",
            "examples/03b.toml",
            "examples/03c.toml",
            "examples/03d.toml",
        ];
        for fname in fnames {
            let example = Example::try_from_file(fname).unwrap();
            assert_eq!(solve_02(&example.input).unwrap(), example.expect_b as i32);
        }
    }
}
