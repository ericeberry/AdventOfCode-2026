use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day2/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let route = "roygbv";
    let len = route.len();
    let mut current_pos: usize = 0;
    let mut result = 0;

    for i in input.chars() {
        let next_pos = route
            .chars()
            .position(|c| c == i)
            .ok_or_else(|| format!("character {} not found", i))?;
        result += if next_pos <= current_pos {
            len + next_pos - current_pos
        } else {
            next_pos - current_pos
        };

        current_pos = next_pos;
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        let inputs = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];

        for &i in &inputs {
            assert_eq!(execute(i.0)?, i.1, "failed on input: {input}")
        }

        Ok(())
    }
}
