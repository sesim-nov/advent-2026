#[derive(Eq)]
struct Waypoint(char);
impl Waypoint {
    fn parse(&self) -> Result<i32, String> {
        match self.0 {
            'r' => Ok(0),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            _ => Err("Invalid char".to_owned()),
        }
    }
    fn parse_cmp(&self) -> Result<i32, String> {
        match self.0 {
            'r' => Ok(0),
            'o' => Ok(5),
            'y' => Ok(4),
            'g' => Ok(3),
            'b' => Ok(2),
            'v' => Ok(1),
            _ => Err("Invalid char".to_owned()),
        }
    }
}

impl Ord for Waypoint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.parse_cmp().unwrap().cmp(&other.parse_cmp().unwrap())
    }
}

impl PartialOrd for Waypoint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Waypoint {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl From<Waypoint> for char {
    fn from(value: Waypoint) -> Self {
        value.0
    }
}

fn solve_01(input: &str) -> i32 {
    let state: (i32, i32) = (0, 0);
    input
        .chars()
        .filter(|x| x.is_alphabetic())
        .fold(state, |acc: (i32, i32), x| -> (i32, i32) {
            let dest = Waypoint(x).parse().unwrap();
            let distance = if dest <= acc.0 {
                6 + dest - acc.0
            } else {
                dest - acc.0
            };
            (dest, acc.1 + distance)
        })
        .1
}

fn solve_02(input: &str) -> i32 {
    let mut waypoints: Vec<Waypoint> = input
        .chars()
        .filter(|x| x.is_alphabetic())
        .map(|x| Waypoint(x))
        .collect();
    waypoints.sort();
    let next_inp: String = waypoints.into_iter().map(|x| char::from(x)).collect();
    println!("{}", next_inp);
    solve_01(&next_inp)
}

fn main() {
    let input = std::fs::read_to_string("inputs/02.inp").unwrap();
    let ans_01 = solve_01(&input);
    let ans_02 = solve_02(&input);
    println!("{}", ans_01);
    println!("{}", ans_02);
}

#[cfg(test)]
mod tests {
    use aoc_2026::Example;

    use super::*;

    #[test]
    fn example() {
        let fname = "examples/02.toml";
        let example = Example::try_from_file(fname).unwrap();
        let res = solve_01(&example.input);
        let res2 = solve_02(&example.input);
        assert_eq!(res as usize, example.expect_a);
        assert_eq!(res2 as usize, example.expect_b);
    }

    #[test]
    fn example_02() {
        let fname = "examples/02b.toml";
        let example = Example::try_from_file(fname).unwrap();
        let res = solve_01(&example.input);
        assert_eq!(res as usize, example.expect_a);
    }

    #[test]
    fn example_03() {
        let fname = "examples/02c.toml";
        let example = Example::try_from_file(fname).unwrap();
        let res = solve_02(&example.input);
        assert_eq!(res as usize, example.expect_b);
    }
}
