use std::fs;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day11/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn eval_cond(acc: i64, op: &str, threshold: i64) -> Result<bool, Box<dyn std::error::Error>> {
    match op {
        "<" => Ok(acc < threshold),
        ">" => Ok(acc > threshold),
        _ => Err(format!("Unsupported comparison operator: {op}").into()),
    }
}

fn execute(input: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let mut acc: i64 = 2026;
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["acc", "=", "acc", "+", val] => {
                acc += i64::from_str(val)?;
            }
            ["acc", "=", "acc", "+", val, "if", "acc", op, val2] => {
                let val = i64::from_str(val)?;
                let val2 = i64::from_str(val2)?;
                if eval_cond(acc, op, val2)? {
                    acc += val;
                }
            }
            ["acc", "=", val, "-", "acc"] => {
                acc = i64::from_str(val)? - acc;
            }
            ["acc", "=", val, "-", "acc", "if", "acc", op, val2] => {
                let val = i64::from_str(val)?;
                let val2 = i64::from_str(val2)?;
                if eval_cond(acc, op, val2)? {
                    acc = val - acc;
                }
            }
            _ => return Err(format!("Unrecognized instruction: {line}").into()),
        }
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, i64); 1] = [(
        "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
        3545,
    )];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
