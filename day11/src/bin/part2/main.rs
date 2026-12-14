use aoc_utils::instructions;
use aoc_utils::instructions::{Instruction, Range};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day11/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let instructions: Vec<Instruction> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(instructions::parse_line)
        .collect::<Result<_, _>>()?;

    let mut ranges: Vec<Range> = vec![(2026, 2027)];

    for instr in instructions.into_iter().rev() {
        let mut next_ranges = Vec::with_capacity(ranges.len() * 2);
        for range in ranges {
            instr.invert_range(range, &mut next_ranges);
        }
        ranges = instructions::merge_ranges(next_ranges);
        if ranges.is_empty() {
            break;
        }
    }

    // Sum the lengths of all disjoint intervals
    let total_count: i64 = ranges.iter().map(|(lo, hi)| hi - lo).sum();
    Ok(total_count.try_into().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize); 1] = [(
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
        40,
    )];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}");
        }

        Ok(())
    }
}
