use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Loc {
    AT(String, i64, i64),
    FROM(String, String, i64, i64),
    BETWEEN(String, String, String),
}

impl FromStr for Loc {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts.as_slice() {
            // "E is at 10379,13888"
            [target, "is", "at", coords] => {
                let (x, y) = parse_coords(coords)?;
                Ok(Loc::AT(target.to_string(), x, y))
            }
            // "G is +0,-0 from H"
            [target, "is", coords, "from", origin] => {
                let (dx, dy) = parse_coords(coords)?;
                Ok(Loc::FROM(target.to_string(), origin.to_string(), dx, dy))
            }
            // "SHOVEL is between F and C"
            [target, "is", "between", a, "and", b] => Ok(Loc::BETWEEN(
                target.to_string(),
                a.to_string(),
                b.to_string(),
            )),
            _ => Err(format!("Unrecognized instruction: {line}")),
        }
    }
}

fn parse_coords(s: &str) -> Result<(i64, i64), String> {
    let (x_str, y_str) = s
        .split_once(',')
        .ok_or_else(|| format!("Invalid coordinates: {s}"))?;

    let x = x_str.parse::<i64>().map_err(|e| e.to_string())?;
    let y = y_str.parse::<i64>().map_err(|e| e.to_string())?;
    Ok((x, y))
}

impl Loc {
    pub fn target(&self) -> &str {
        match self {
            Loc::AT(name, _, _) | Loc::FROM(name, _, _, _) | Loc::BETWEEN(name, _, _) => name,
        }
    }

    pub fn parse_locs2(input: &str) -> Result<Vec<Loc>, String> {
        input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(Loc::from_str)
            .collect()
    }

    pub fn parse_locs(input: &str) -> Result<HashMap<String, Loc>, String> {
        input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| {
                let loc = Loc::from_str(line)?;
                Ok((loc.target().to_string(), loc))
            })
            .collect()
    }

    pub fn find_loc(name: &str, locs: &HashMap<String, Loc>) -> Result<(i64, i64), String> {
        fn resolve<'a>(
            name: &'a str,
            locs: &'a HashMap<String, Loc>,
            cache: &mut HashMap<&'a str, (i64, i64)>,
        ) -> Result<(i64, i64), String> {
            if let Some(&coords) = cache.get(name) {
                return Ok(coords);
            }

            let loc = locs
                .get(name)
                .ok_or_else(|| format!("Unknown location: {name}"))?;

            let coords = match loc {
                Loc::AT(_, x, y) => (*x, *y),
                Loc::FROM(_, origin, dx, dy) => {
                    let (ox, oy) = resolve(origin, locs, cache)?;
                    (ox + dx, oy + dy)
                }
                Loc::BETWEEN(_, a, b) => {
                    let (ax, ay) = resolve(a, locs, cache)?;
                    let (bx, by) = resolve(b, locs, cache)?;
                    ((ax + bx) / 2, (ay + by) / 2)
                }
            };

            cache.insert(name, coords);
            Ok(coords)
        }

        resolve(name, locs, &mut HashMap::new())
    }

    pub fn names(&self) -> Vec<&str> {
        match self {
            Loc::AT(target, _, _) => vec![target],
            Loc::FROM(target, origin, _, _) => vec![target, origin],
            Loc::BETWEEN(target, a, b) => vec![target, a, b],
        }
    }

    pub fn filter_component<'a>(target: &'a str, all_locs: &'a [Loc]) -> Vec<&'a Loc> {
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for loc in all_locs {
            let names = loc.names();
            for &u in &names {
                for &v in &names {
                    if u != v {
                        adj.entry(u).or_default().push(v);
                    }
                }
            }
        }

        let mut visited: HashSet<&str> = HashSet::new();
        let mut queue: VecDeque<&str> = VecDeque::new();

        visited.insert(target);
        queue.push_back(target);

        while let Some(curr) = queue.pop_front() {
            if let Some(neighbors) = adj.get(curr) {
                for &next in neighbors {
                    if visited.insert(next) {
                        queue.push_back(next);
                    }
                }
            }
        }

        all_locs
            .iter()
            .filter(|loc| loc.names().iter().any(|name| visited.contains(name)))
            .collect()
    }

    pub fn solve_target(target: &str, all_locs: &[Loc]) -> Result<(i64, i64), String> {
        let component = Self::filter_component(target, all_locs);

        let mut var_idx: HashMap<&str, usize> = HashMap::new();
        for loc in &component {
            for name in loc.names() {
                let next_id = var_idx.len();
                var_idx.entry(name).or_insert(next_id);
            }
        }

        let &target_col = var_idx
            .get(target)
            .ok_or_else(|| format!("Target '{target}' not found in rules"))?;
        let num_vars = var_idx.len();

        let mut mat_x = Vec::with_capacity(component.len());
        let mut mat_y = Vec::with_capacity(component.len());

        for loc in &component {
            let mut row_x = vec![0.0; num_vars + 1];
            let mut row_y = vec![0.0; num_vars + 1];

            match loc {
                Loc::AT(t, x, y) => {
                    let c = var_idx[t.as_str()];
                    row_x[c] = 1.0;
                    row_x[num_vars] = *x as f64;

                    row_y[c] = 1.0;
                    row_y[num_vars] = *y as f64;
                }
                Loc::FROM(t, orig, dx, dy) => {
                    let ct = var_idx[t.as_str()];
                    let co = var_idx[orig.as_str()];
                    row_x[ct] = 1.0;
                    row_x[co] = -1.0;
                    row_x[num_vars] = *dx as f64;

                    row_y[ct] = 1.0;
                    row_y[co] = -1.0;
                    row_y[num_vars] = *dy as f64;
                }
                Loc::BETWEEN(t, a, b) => {
                    let ct = var_idx[t.as_str()];
                    let ca = var_idx[a.as_str()];
                    let cb = var_idx[b.as_str()];
                    for row in [&mut row_x, &mut row_y] {
                        row[ct] = 2.0;
                        row[ca] = -1.0;
                        row[cb] = -1.0;
                    }
                }
            }

            mat_x.push(row_x);
            mat_y.push(row_y);
        }

        let x = gauss_jordan(mat_x, num_vars, target_col)?;
        let y = gauss_jordan(mat_y, num_vars, target_col)?;

        Ok((x.round() as i64, y.round() as i64))
    }
}

fn gauss_jordan(mut mat: Vec<Vec<f64>>, num_vars: usize, target_col: usize) -> Result<f64, String> {
    let rows = mat.len();
    let eps = 1e-9;
    let mut pivot_row = 0;
    let mut target_pivot_row = None;

    for col in 0..num_vars {
        let mut best_row = None;
        let mut best_val = eps;
        for (r, row) in mat.iter().enumerate().skip(pivot_row) {
            let val = row[col].abs();
            if val > best_val {
                best_val = val;
                best_row = Some(r);
            }
        }

        let Some(r) = best_row else {
            continue;
        };

        mat.swap(pivot_row, r);
        if col == target_col {
            target_pivot_row = Some(pivot_row);
        }

        let pivot = mat[pivot_row][col];
        for cell in &mut mat[pivot_row][col..=num_vars] {
            *cell /= pivot;
        }

        let (above, rest) = mat.split_at_mut(pivot_row);
        let Some((pivot_slice, below)) = rest.split_first_mut() else {
            break;
        };

        for other_row in above.iter_mut().chain(below.iter_mut()) {
            let factor = other_row[col];
            if factor.abs() > eps {
                for (other_cell, &pivot_cell) in other_row[col..=num_vars]
                    .iter_mut()
                    .zip(&pivot_slice[col..=num_vars])
                {
                    *other_cell -= factor * pivot_cell;
                }
            }
        }

        pivot_row += 1;
        if pivot_row == rows {
            break;
        }
    }

    let r = target_pivot_row.ok_or("Target variable is underdetermined (no unique solution)")?;
    Ok(mat[r][num_vars])
}
