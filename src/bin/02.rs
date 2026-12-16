fn parse_wpt(c: char) -> Result<i32, String> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err("Invalid char".to_owned()),
    }
}

fn solve_01(input: &str) -> i32 {
    let state: (i32, i32) = (0, 0);
    input
        .chars()
        .filter(|x| x.is_alphabetic())
        .fold(state, |acc: (i32, i32), x| -> (i32, i32) {
            let dest = parse_wpt(x).unwrap();
            let distance = if dest <= acc.0 {
                6 + dest - acc.0
            } else {
                dest - acc.0
            };
            (dest, acc.1 + distance)
        })
        .1
}

fn main() {
    let input = std::fs::read_to_string("inputs/02.inp").unwrap();
    let ans_01 = solve_01(&input);
    println!("{}", ans_01);
}

#[cfg(test)]
mod tests {
    use aoc_2026::Example;

    use crate::solve_01;

    #[test]
    fn example() {
        let fname = "examples/02.toml";
        let example = Example::try_from_file(fname).unwrap();
        let res = solve_01(&example.input);
        assert_eq!(res as usize, example.expect_a);
    }

    #[test]
    fn example_02() {
        let fname = "examples/02b.toml";
        let example = Example::try_from_file(fname).unwrap();
        let res = solve_01(&example.input);
        assert_eq!(res as usize, example.expect_a);
    }
}
