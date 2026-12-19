use std::{collections::HashSet, str::FromStr};

trait CalcOperation: FromStr {
    fn calc(&self, other: i32) -> i32;
}

struct AppendOperation {
    append_value: i32,
}

impl FromStr for AppendOperation {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            append_value: s.parse().expect("Couldn't parse Append"),
        })
    }
}

impl CalcOperation for AppendOperation {
    fn calc(&self, other: i32) -> i32 {
        other * 10 + self.append_value
    }
}

struct MultOperation {
    mult_value: i32,
}

impl FromStr for MultOperation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let stripped: i32 = s[1..].parse().or(Err("Int parse error"))?;
        Ok(MultOperation {
            mult_value: stripped,
        })
    }
}

impl CalcOperation for MultOperation {
    fn calc(&self, other: i32) -> i32 {
        other * self.mult_value
    }
}

struct DivOperation {
    div_value: i32,
}

impl FromStr for DivOperation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let stripped: i32 = s[1..].parse().or(Err("Int parse error"))?;
        Ok(DivOperation {
            div_value: stripped,
        })
    }
}

impl CalcOperation for DivOperation {
    fn calc(&self, other: i32) -> i32 {
        other / self.div_value
    }
}

struct ReplaceOperaton {
    repl_from: i32,
    repl_to: i32,
}

impl FromStr for ReplaceOperaton {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ch: Vec<char> = s.chars().collect();
        let first: i32 = ch
            .first()
            .ok_or("Vector access error")?
            .to_digit(10)
            .ok_or("Parse char as i32 error")?
            .try_into()
            .unwrap();
        let last: i32 = ch
            .last()
            .ok_or("Vector access error")?
            .to_digit(10)
            .ok_or("Parse char as i32 error")?
            .try_into()
            .unwrap();
        Ok(Self {
            repl_from: first,
            repl_to: last,
        })
    }
}

impl CalcOperation for ReplaceOperaton {
    fn calc(&self, other: i32) -> i32 {
        let from_byte = b'0' + u8::try_from(self.repl_from).unwrap();
        let to_byte = b'0' + u8::try_from(self.repl_to).unwrap();
        let s = other.to_string();
        let s_new: String = String::from_utf8(
            s.bytes()
                .map(|x| if x == from_byte { to_byte } else { x })
                .collect(),
        )
        .unwrap();
        s_new.parse().unwrap()
    }
}

struct OctOperation;

impl FromStr for OctOperation {
    type Err = String;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(Self)
    }
}

impl CalcOperation for OctOperation {
    fn calc(&self, other: i32) -> i32 {
        format!("{other:o}").parse().unwrap()
    }
}

struct BkspOperation;

impl FromStr for BkspOperation {
    type Err = String;

    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(Self)
    }
}

impl CalcOperation for BkspOperation {
    fn calc(&self, other: i32) -> i32 {
        other / 10
    }
}

enum Operations {
    Append(AppendOperation),
    Mult(MultOperation),
    Div(DivOperation),
    Repl(ReplaceOperaton),
    Oct(OctOperation),
    Bksp(BkspOperation),
}

impl Operations {
    fn calc(&self, other: i32) -> i32 {
        match self {
            Operations::Append(x) => x.calc(other),
            Operations::Bksp(x) => x.calc(other),
            Operations::Div(x) => x.calc(other),
            Operations::Mult(x) => x.calc(other),
            Operations::Oct(x) => x.calc(other),
            Operations::Repl(x) => x.calc(other),
        }
    }
}

fn parse_operator(op: &str) -> Result<Operations, String> {
    use Operations::*;
    let stripped = &op[1..op.len() - 1];
    match stripped {
        x if x.contains("*") => Ok(Mult(MultOperation::from_str(x)?)),
        x if x.contains("/") => Ok(Div(DivOperation::from_str(x)?)),
        x if x.contains("->") => Ok(Repl(ReplaceOperaton::from_str(x)?)),

        "bksp" => Ok(Bksp(BkspOperation)),
        "oct" => Ok(Oct(OctOperation)),
        x => Ok(Append(AppendOperation::from_str(x)?)),
    }
}
fn solve_01(inp: &str) -> usize {
    let split = inp.split_whitespace();
    let operators: Vec<_> = split.map(|x| parse_operator(x).unwrap()).collect();
    let mut answers: HashSet<i32> = HashSet::new();
    for i in 0..operators.len() {
        let mut ans = 0;
        ans = operators[i].calc(ans);
        answers.insert(ans);
        for j in 0..operators.len() {
            let mut ans = 0;
            ans = operators[i].calc(ans);
            ans = operators[j].calc(ans);
            answers.insert(ans);
            for k in 0..operators.len() {
                let mut ans = 0;
                ans = operators[i].calc(ans);
                ans = operators[j].calc(ans);
                ans = operators[k].calc(ans);
                answers.insert(ans);
            }
        }
    }
    answers.iter().sum::<i32>() as usize
}
fn main() {
    let input = std::fs::read_to_string("inputs/05.inp").unwrap();
    println!("{}", solve_01(&input));
    //println!("{}", solve_01(&input.replace('\n', "")));
}

#[cfg(test)]
mod tests {
    use aoc_2026::Example;

    use crate::*;

    #[test]
    fn test_01() {
        let fnames = ["examples/05.toml"];
        for fname in fnames {
            let example = Example::try_from_file(fname).unwrap();
            assert_eq!(solve_01(&example.input), example.expect_a);
        }
    }

    #[test]
    fn test_parse() {
        let a = "[3]";
        let b = parse_operator(a).unwrap();
        assert!(matches!(
            b,
            Operations::Append(AppendOperation { append_value: 3 })
        ));
    }

    #[test]
    fn test_specific_value() {
        let a = AppendOperation { append_value: 9 };
        let b = MultOperation { mult_value: 9 };
        let c = ReplaceOperaton {
            repl_from: 1,
            repl_to: 9,
        };
        let mut ans = 0;
        ans = a.calc(ans);
        ans = b.calc(ans);
        ans = c.calc(ans);
        assert_eq!(ans, 89);
    }
}
