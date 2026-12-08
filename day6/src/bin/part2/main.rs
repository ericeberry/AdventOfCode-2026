use aoc_utils::{Graph, NodeId, Point};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day6/input.txt")?;
    let result = execute(
        contents.trim(),
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    )?;
    println!("Result {},{}", result.0, result.1);
    Ok(())
}

fn execute(
    input: &str,
    anchors: [(NodeId, Point); 3],
    target_id: NodeId,
) -> Result<Point, Box<dyn std::error::Error>> {
    let graph = Graph::parse(input)?;
    Ok(graph.find_target_coordinate(anchors, target_id)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, [(NodeId, Point); 3], NodeId, Point); 1] = [(
        "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
        7,
        (12, 22),
    )];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, anchors, target_id, expected)) in TESTS.iter().enumerate() {
            assert_eq!(
                execute(grid, anchors, target_id)?,
                expected,
                "failed on test: {i}"
            )
        }

        Ok(())
    }
}
