use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("input.txt")?;

    let input: Vec<i32> = contents
        .lines()
        .filter(|line| !line.trim().is_empty()) // Skip blank lines
        .map(|line| line.trim().parse::<i32>())
        .collect::<Result<_, _>>()?; // Stops and returns Err if any line isn't a valid i32

    let result = execute(&input);
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &[i32]) -> i32 {
    let result = find_three_least_common(&input);
    result[0].0 * result[1].0 * result[2].0
}

fn find_three_least_common(input: &[i32]) -> [(i32, i32); 3] {
    let mut result = [
        (i32::MAX, i32::MAX),
        (i32::MAX, i32::MAX),
        (i32::MAX, i32::MAX),
    ];

    let mut map = HashMap::new();
    for &i in input {
        *map.entry(i).or_insert(0) += 1;
    }

    for (&key, &value) in &map {
        let candidate = (value, key);

        if candidate < (result[0].1, result[0].0) {
            result[2] = result[1];
            result[1] = result[0];
            result[0] = (key, value);
        } else if candidate < (result[1].1, result[1].0) {
            result[2] = result[1];
            result[1] = (key, value);
        } else if candidate < (result[2].1, result[2].0) {
            result[2] = (key, value);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute() {
        let input = [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(execute(&input), 193050)
    }
}
