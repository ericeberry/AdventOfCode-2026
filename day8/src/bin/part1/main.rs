use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day8/input.txt")?;
    let parts: Vec<&str> = contents.split_whitespace().collect();
    let [
        "Seed:",
        seed,
        "Password",
        "start:",
        start,
        "Password",
        "length:",
        len,
    ] = parts.as_slice()
    else {
        return Err("Invalid input".into());
    };
    let result = execute(seed, start.parse()?, len.parse()?)?;
    println!("Result {}", result);
    Ok(())
}

fn execute(seed: &str, start: usize, len: usize) -> Result<String, Box<dyn std::error::Error>> {
    let start_idx = start.checked_sub(1).ok_or("start must be at least 1")?;
    let mut extended = seed.to_string();
    let mut n = 0;

    while extended.len() < start_idx + len {
        let substring = extended.get(n..=2 * n).ok_or("Invalid substring")?;
        let reversed: String = substring.chars().rev().collect();
        extended.push_str(&reversed);
        n += 1;
    }

    let result = extended
        .get(start - 1..start - 1 + len)
        .ok_or("Invalid extended string")?;
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize, usize, &str); 1] = [("abcde", 60, 8, "dceacbed")];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(seed, start, length, expected)) in TESTS.iter().enumerate() {
            assert_eq!(
                execute(seed, start, length)?,
                expected,
                "failed on test: {i}"
            )
        }

        Ok(())
    }
}
