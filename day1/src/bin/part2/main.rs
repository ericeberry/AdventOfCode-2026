use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("input.txt")?;

    let input: Vec<i64> = contents
        .lines()
        .filter(|line| !line.trim().is_empty()) // Skip blank lines
        .map(|line| line.trim().parse::<i64>())
        .collect::<Result<_, _>>()?; // Stops and returns Err if any line isn't a valid i64

    let result = execute(&input);
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &[i64]) -> i64 {
    let result = find_three_least_common(input);
    result[0].1 * result[1].1 * result[2].1
}

fn find_three_least_common(input: &[i64]) -> [(usize, i64); 3] {
    let mut map: HashMap<i64, usize> = HashMap::new();
    for &i in input {
        *map.entry(i).or_insert(0) += 1;
    }
    debug_assert!(map.len() >= 3, "Expected at least 3 distinct numbers");

    let mut result = [(usize::MAX, i64::MAX); 3];
    for (&num, &count) in &map {
        let candidate = (count, num);

        if candidate < result[0] {
            result = [candidate, result[0], result[1]]
        } else if candidate < result[1] {
            result = [result[0], candidate, result[1]]
        } else if candidate < result[2] {
            result[2] = candidate;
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
