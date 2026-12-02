use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day2/input.txt")?;
    let result = execute(contents.trim());
    println!("Result {}", result?);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let route = ['r', 'o', 'y', 'g', 'b', 'v'];
    let len = route.len();
    let mut counts = [0usize; 6];

    for ch in input.chars() {
        let idx = route
            .iter()
            .position(|&r| r == ch)
            .ok_or_else(|| format!("invalid character '{ch}'"))?;
        counts[idx] += 1;
    }

    let mut current_pos = 0;
    let mut result = 0;

    for step in 0..len {
        let next_pos = (len - step) % len;
        let count = counts[next_pos];

        if count > 0 {
            let first_step = if next_pos <= current_pos {
                len + next_pos - current_pos
            } else {
                next_pos - current_pos
            };

            result += first_step + (count - 1) * len;
            current_pos = next_pos;
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        let inputs = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for &i in &inputs {
            assert_eq!(execute(i.0)?, i.1)
        }

        assert!(execute("xyz").is_err());
        Ok(())
    }
}
