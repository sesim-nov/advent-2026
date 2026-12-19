use std::collections::HashSet;

fn find_shortest_command(inp: &str) -> usize {
    let constraints: Vec<(usize, char)> = inp
        .chars()
        .enumerate()
        .filter(|(_i, c)| *c != '?')
        .collect();
    let max_k = inp.len();
    let mut k = 1;
    while k < max_k {
        let mod_constr: HashSet<(usize, char)> = constraints.iter().map(|(i,c)| (i % k, *c)).collect();
        let keys: HashSet<usize> = mod_constr.iter().map(|(i,_c)| *i).collect();
        if keys.len() == mod_constr.len() {
            break;
        }
        k += 1;
    }

    k
}

fn solve_01(input: &str) -> usize {
    input
        .lines()
        .map(|line| find_shortest_command(line))
        .sum()
}
fn main() {
    let input = std::fs::read_to_string("inputs/04.inp").unwrap();
    println!("{}", solve_01(&input));
    println!("{}", solve_01(&input.replace('\n', "")));
}

#[cfg(test)]
mod tests{
    use aoc_2026::Example;

    use crate::*;

    #[test]
    fn test_solve_01() {
        let fnames = [
            "examples/04.toml",
        ];
        for fname in fnames{
            let example = Example::try_from_file(fname).unwrap();
            assert_eq!(solve_01(&example.input), example.expect_a);
        }
    }

    #[test]
    fn test_shortest_command() {
        let tests = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (inp, ans) in tests {
            assert_eq!(find_shortest_command(inp), ans);
        }
    }
}