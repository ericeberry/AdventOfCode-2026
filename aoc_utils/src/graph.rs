use std::collections::{HashMap, HashSet};

pub type NodeId = u32;
pub type Point = (i64, i64);

#[derive(Debug, Default, Clone)]
pub struct Graph {
    adj: HashMap<NodeId, HashSet<NodeId>>,
}

impl Graph {
    pub fn new() -> Self {
        Self {
            adj: HashMap::new(),
        }
    }

    pub fn parse(input: &str) -> Result<Graph, std::num::ParseIntError> {
        let mut graph = Graph::new();
        for line in input.lines() {
            if let Some((light, connections)) = line.trim().split_once('-') {
                let id: NodeId = light.trim().parse()?;
                for s in connections.split(',') {
                    let n: NodeId = s.trim().parse()?;
                    graph.add_edge(id, n);
                }
            }
        }

        Ok(graph)
    }

    pub fn add_edge(&mut self, a: NodeId, b: NodeId) {
        self.adj.entry(a).or_default().insert(b);
        self.adj.entry(b).or_default().insert(a);
    }

    pub fn neighbors(&self, node: NodeId) -> Option<&HashSet<NodeId>> {
        self.adj.get(&node)
    }
    pub fn len(&self) -> usize {
        self.adj.len()
    }

    pub fn is_empty(&self) -> bool {
        self.adj.is_empty()
    }

    pub fn degree(&self, node: NodeId) -> usize {
        self.adj.get(&node).map_or(0, |nbrs| nbrs.len())
    }

    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.adj.keys().copied()
    }

    pub fn remove_outer_nodes(&self) -> Self {
        let remove_set: HashSet<NodeId> = self
            .adj
            .keys()
            .copied()
            .filter(|&node| self.degree(node) < 4)
            .collect();
        let adj = self
            .adj
            .iter()
            .filter(|(node, _)| !remove_set.contains(node))
            .map(|(&node, neighbors)| {
                let filtered_neighbors = neighbors
                    .iter()
                    .copied()
                    .filter(|n| !remove_set.contains(n))
                    .collect();
                (node, filtered_neighbors)
            })
            .collect();

        Self { adj }
    }

    fn unfold_graph(&self) -> Result<HashMap<NodeId, Point>, String> {
        let total_nodes = self.adj.len();
        if total_nodes == 0 {
            return Ok(HashMap::new());
        }

        let mut result = HashMap::with_capacity(total_nodes);

        let mut next = self
            .adj
            .keys()
            .copied()
            .find(|&node| self.degree(node) == 2)
            .ok_or("Graph must have at least one corner")?;

        let mut prev_row = vec![next];
        result.insert(next, (0, 0));
        loop {
            let neighbors = self
                .neighbors(next)
                .ok_or_else(|| format!("Node {next} missing from adjacency list"))?;

            next = neighbors
                .iter()
                .copied()
                .find(|id| !result.contains_key(id) && self.degree(*id) <= 3)
                .ok_or_else(|| format!("Expected boundary neighbor from node {next}"))?;
            let c = prev_row.len() as i64;
            prev_row.push(next);
            result.insert(next, (0, c));

            if self.degree(next) == 2 {
                break;
            }
        }

        let cols = prev_row.len();
        let rows = total_nodes / cols;

        for r in 1..rows {
            let mut curr_row = Vec::with_capacity(cols);
            for (c, &above) in prev_row.iter().enumerate() {
                let neighbors = self
                    .neighbors(above)
                    .ok_or_else(|| format!("Node {above} missing from adjacency list"))?;

                let below = neighbors
                    .iter()
                    .copied()
                    .find(|id| !result.contains_key(id))
                    .ok_or_else(|| format!("Missing unvisited neighbor below node {above}"))?;

                result.insert(below, (r as i64, c as i64));
                curr_row.push(below);
            }
            prev_row = curr_row;
        }

        Ok(result)
    }

    pub fn find_target_coordinate(
        &self,
        anchors: [(NodeId, Point); 3],
        target_id: NodeId,
    ) -> Result<Point, String> {
        let graph = self.unfold_graph()?;
        let (p0, (x0, y0)) = anchors[0];
        let (p1, (x1, y1)) = anchors[1];
        let (p2, (x2, y2)) = anchors[2];
        let local0 = graph.get(&p0).ok_or_else(|| format!("Invalid id {p0}"))?;
        let local1 = graph.get(&p1).ok_or_else(|| format!("Invalid id {p1}"))?;
        let local2 = graph.get(&p2).ok_or_else(|| format!("Invalid id {p2}"))?;
        let local_target = graph
            .get(&target_id)
            .ok_or_else(|| format!("Invalid id {target_id}"))?;

        for t in 0..8 {
            let (tx0, ty0) = Self::transform(local0, t);
            let (tx1, ty1) = Self::transform(local1, t);
            let (tx2, ty2) = Self::transform(local2, t);
            let dx = x0 - tx0;
            let dy = y0 - ty0;
            if (tx1 + dx, ty1 + dy) == (x1, y1) && (tx2 + dx, ty2 + dy) == (x2, y2) {
                let (tx3, ty3) = Self::transform(local_target, t);
                return Ok((tx3 + dx, ty3 + dy));
            }
        }

        Err("No result found".to_string())
    }

    fn transform(point: &Point, mode: usize) -> Point {
        match mode {
            0 => (point.0, point.1),
            1 => (point.0, -point.1),
            2 => (-point.0, point.1),
            3 => (-point.0, -point.1),
            4 => (point.1, point.0),
            5 => (point.1, -point.0),
            6 => (-point.1, point.0),
            7 => (-point.1, -point.0),
            _ => unreachable!(),
        }
    }
}
