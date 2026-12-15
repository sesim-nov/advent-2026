use std::error::Error;

#[derive(serde::Deserialize, )]
pub struct Example {
    pub input: String,
    pub expect_a: usize,
    pub expect_b: usize,
}

impl Example {
    pub fn try_from_file(fname: &str) -> Result<Self, Box<dyn Error>> {
        let file = std::fs::read_to_string(fname)?;
        let out: Self = toml::from_str(&file)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use crate::Example;

    #[test]
    fn test_example() {
        let fname = "examples/01.toml";
        let ex = Example::try_from_file(fname);
        if let Err(e) = ex {
            println!("{:?}", e);
            panic!();
        }
        let ex = ex.unwrap();
        assert_eq!(ex.expect_a, 186276);

    }
}