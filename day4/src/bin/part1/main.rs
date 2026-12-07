use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day4/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let mut result = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let bytes = line.as_bytes();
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

            result += p;
            break;
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize); 3] = [
        (
            "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
            16,
        ),
        ("rgb", 3),
        ("a", 1),
    ];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
