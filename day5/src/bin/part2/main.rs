use aoc_utils::Op;
use std::collections::HashSet;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day5/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let ops = Op::parse_tokens(input)?;

    let mut current: HashSet<i64> = HashSet::from([0]);
    loop {
        let mut next = HashSet::new();
        for &v in &current {
            for op in &ops {
                let tmp = op.exec(v);
                next.insert(if tmp > 9999 { v } else { tmp });
            }
        }

        if current == next {
            break;
        }
        current = next;
    }
    Ok(current.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, i64); 1] = [("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
