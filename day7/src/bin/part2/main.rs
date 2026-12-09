use aoc_utils::Loc;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day7/input.txt")?;
    let result = execute(contents.trim(), "X")?;
    println!("Result {},{}", result.0, result.1);
    Ok(())
}

fn execute(input: &str, name: &str) -> Result<(i64, i64), Box<dyn std::error::Error>> {
    let locs = Loc::parse_locs2(input)?;
    Ok(Loc::solve_target(name, &locs)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, (i64, i64)); 1] = [(
        "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
        (10185, 13797),
    )];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid, "SHOVEL")?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
