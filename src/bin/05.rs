use std::fmt::Binary;

use serde::de::value::I32Deserializer;

trait CalcOperation {
    fn calc(&self, other: i32) -> i32;
}

struct AppendOperation {
    append_value: i32
}

impl CalcOperation for AppendOperation {
    fn calc(&self, other: i32) -> i32 {
        other * 10 + self.append_value
    }
}

struct MultOperation {
    mult_value: i32,
}

impl CalcOperation for MultOperation {
    fn calc(&self, other: i32) -> i32 {
        other * self.mult_value
    }
}

struct DivOperation {
    div_value: i32,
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

impl CalcOperation for ReplaceOperaton {
    fn calc(&self, other: i32) -> i32 {
        let from_byte = u8::try_from(self.repl_from).unwrap();
        let to_byte = u8::try_from(self.repl_to).unwrap();
        let s = other.to_string();
        let s_new: String = s.bytes().map(|x| if x == from_byte { to_byte } else {x}).collect();
        s_new.parse().unwrap()
    }
}

struct OctOperation {}

impl CalcOperation for OctOperation {
    fn calc(&self, other: i32) -> i32 {
        format!("{other:o}").parse().unwrap()
    }
}

fn solve_01(inp: &str) -> usize {
    2
}
fn main() {
    println!{"Hello"}
}

#[cfg(test)]
mod tests {
    use aoc_2026::Example;

use crate::solve_01;

    #[test]
    fn test_01() {
        let fnames = [
            "examples/05.toml"
        ];
        for fname in fnames {
            let example = Example::try_from_file(fname).unwrap();
            assert_eq!(solve_01(example))
        }
    }
}