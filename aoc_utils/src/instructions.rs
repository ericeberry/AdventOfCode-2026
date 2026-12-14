pub type Range = (i64, i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IOp {
    Add(i64),
    SubFrom(i64),
}

impl IOp {
    pub fn apply(&self, acc: i64) -> i64 {
        match self {
            IOp::Add(val) => acc + val,
            IOp::SubFrom(val) => val - acc,
        }
    }

    pub fn invert(&self, acc: i64) -> i64 {
        match self {
            IOp::Add(val) => acc - val,
            IOp::SubFrom(val) => val - acc,
        }
    }

    pub fn invert_range(self, (lo, hi): Range) -> Range {
        match self {
            IOp::Add(val) => (lo - val, hi - val),
            // Since lo <= acc <= hi - 1, val - (hi - 1) <= val - acc <= val - lo
            IOp::SubFrom(val) => (val - hi + 1, val - lo + 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Lt(i64),
    Gt(i64),
}

impl Cmp {
    pub fn eval(&self, acc: i64) -> bool {
        match *self {
            Cmp::Lt(t) => acc < t,
            Cmp::Gt(t) => acc > t,
        }
    }

    /// Intersects [lo, hi) with the condition (acc < t or acc > t).
    pub fn filter_true(self, (lo, hi): Range) -> Option<Range> {
        let (nlo, nhi) = match self {
            Cmp::Lt(t) => (lo, hi.min(t)),
            Cmp::Gt(t) => (lo.max(t + 1), hi),
        };
        (nlo < nhi).then_some((nlo, nhi))
    }

    /// Intersects [lo, hi) with the negated condition (acc >= t or acc <= t).
    pub fn filter_false(self, (lo, hi): Range) -> Option<Range> {
        let (nlo, nhi) = match self {
            Cmp::Lt(t) => (lo.max(t), hi),
            Cmp::Gt(t) => (lo, hi.min(t + 1)),
        };
        (nlo < nhi).then_some((nlo, nhi))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub op: IOp,
    pub cond: Option<Cmp>,
}

impl Instruction {
    pub fn step(self, acc: i64) -> i64 {
        let should_run = self.cond.is_none_or(|c| c.eval(acc));
        if should_run { self.op.apply(acc) } else { acc }
    }

    pub fn invert_step(self, acc: i64, out: &mut std::collections::HashSet<i64>) {
        let prev_acc = self.op.invert(acc);
        match self.cond {
            None => {
                out.insert(prev_acc);
            }
            Some(cond) => {
                if cond.eval(prev_acc) {
                    out.insert(prev_acc);
                }
                if !cond.eval(acc) {
                    out.insert(acc);
                }
            }
        }
    }

    pub fn invert_range(self, range: Range, out: &mut Vec<Range>) {
        let inv = self.op.invert_range(range);
        match self.cond {
            None => out.push(inv),
            Some(cond) => {
                if let Some(r) = cond.filter_true(inv) {
                    out.push(r);
                }
                if let Some(r) = cond.filter_false(range) {
                    out.push(r);
                }
            }
        }
    }
}

pub fn parse_line(line: &str) -> Result<Instruction, Box<dyn std::error::Error>> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let (op, cond_parts) = match parts.as_slice() {
        ["acc", "=", "acc", "+", val, rest @ ..] => (IOp::Add(val.parse()?), rest),
        ["acc", "=", val, "-", "acc", rest @ ..] => (IOp::SubFrom(val.parse()?), rest),
        _ => return Err(format!("Unrecognized instruction: {line}").into()),
    };

    let cond = match cond_parts {
        [] => None,
        ["if", "acc", "<", t] => Some(Cmp::Lt(t.parse()?)),
        ["if", "acc", ">", t] => Some(Cmp::Gt(t.parse()?)),
        _ => return Err(format!("Unrecognized condition in: {line}").into()),
    };

    Ok(Instruction { op, cond })
}

pub fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    if ranges.is_empty() {
        return ranges;
    }
    ranges.sort_unstable_by_key(|r| r.0);

    let mut merged = Vec::with_capacity(ranges.len());
    let mut current = ranges[0];

    for &(lo, hi) in &ranges[1..] {
        if lo <= current.1 {
            current.1 = current.1.max(hi);
        } else {
            merged.push(current);
            current = (lo, hi);
        }
    }
    merged.push(current);
    merged
}
