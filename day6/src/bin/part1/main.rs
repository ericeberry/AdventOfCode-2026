use aoc_utils::Graph;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day6/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<u32, Box<dyn std::error::Error>> {
    let mut graph = Graph::parse(input)?;
    while graph.len() > 1 {
        graph = graph.remove_outer_nodes();
    }

    graph
        .nodes()
        .next()
        .ok_or_else(|| "no center node found".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, u32); 1] = [(
        "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        6,
    )];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
