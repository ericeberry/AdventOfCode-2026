use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day4/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    'pattern: for p in 1..=bytes.len() {
        for r in 0..p {
            let mut c = None;
            for i in (r..bytes.len()).step_by(p) {
                let v = bytes[i];
                if v != b'?' && *c.get_or_insert(v) != v {
                    continue 'pattern;
                }
            }
        }

        return Ok(p);
    }

    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize); 1] = [(
        "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        16,
    )];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
