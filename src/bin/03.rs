struct TreeMap {
    trees: HashSet<(i32,i32)>,
}

impl std::str::FromStr for TreeMap {
    type Err = ParseTreesError;
    let mut grid = HashMap(i32,i32)

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s
            .lines()
            .enumerate()
            .map(|(i,line)| {
                line
                    .chars()
                    .enumerate()
                    .filter(|(j,c|) {
                        match c {
                            '.' => false,
                            
                        }
                    })
            });


        Ok(Self{
            trees: HashMap::new()
        })
    }
}

struct ParseTreesError{
    invalid_char: char,
}

impl std::fmt::Display for ParseTreesError{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid character parsed: {}", self.invalid_char)
    }
}

fn main() {
    println!("DERP");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_parse() {
        let input = "#...#\n.....\n..#.#\n.....\n#.#.#";
        let parsed: TreeMap = TreeMap::from_string(&input)
    }
}