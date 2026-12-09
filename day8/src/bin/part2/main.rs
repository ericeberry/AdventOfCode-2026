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
    let result = execute(seed, start.parse()?, len.parse()?);
    println!("Result {}", result);
    Ok(())
}

fn execute(seed: &str, start: usize, len: usize) -> String {
    let seed_bytes = seed.as_bytes();
    let start_idx = start + 100_000_000_000_000;
    let mut result = String::with_capacity(len);

    for mut pos in (start_idx - 1..).take(len) {
        while pos >= seed.len() {
            pos = get_prev_pos(pos, seed_bytes.len());
        }
        result.push(seed_bytes[pos] as char);
    }

    result
}

fn get_prev_pos(pos: usize, seed_len: usize) -> usize {
    let x = 8 * (pos - seed_len) + 1;
    let n = x.isqrt().div_ceil(2);
    let k = pos - seed_len - n * (n - 1) / 2;
    2 * n - 2 - k
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize, usize, &str); 1] = [("abcde", 60, 8, "edebcaac")];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(seed, start, length, expected)) in TESTS.iter().enumerate() {
            assert_eq!(
                execute(seed, start, length),
                expected,
                "failed on test: {i}"
            )
        }

        Ok(())
    }
}
