#![allow(unused)]

use std::collections::{HashSet, VecDeque};

use util::*;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Cmp {
    None,
    Gt(i64),
    Lt(i64),
}

impl Cmp {
    fn matches(self, acc: i64) -> bool {
        match self {
            Cmp::None => true,
            Cmp::Gt(n) => acc > n,
            Cmp::Lt(n) => acc < n,
        }
    }
}

#[derive(Clone, Copy)]
struct Rule {
    op: Op,
    cmp: Cmp,
}

#[derive(Clone, Copy)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn len(&self) -> i64 {
        self.end - self.start + 1
    }
}

struct RangeSet {
    ranges: Vec<Range>,
}

impl RangeSet {
    fn new() -> Self {
        Self { ranges: Vec::new() }
    }

    fn with_capacity(cap: usize) -> Self {
        Self {
            ranges: Vec::with_capacity(cap),
        }
    }

    fn len(&self) -> i64 {
        self.ranges.iter().map(|r| r.len()).sum()
    }

    fn add(&mut self, n: i64) {
        self.add_range(Range { start: n, end: n });
    }

    fn add_range(&mut self, r: Range) {
        let i = self
            .ranges
            .partition_point(|curr| curr.end.saturating_add(1) < r.start);
        if i < self.ranges.len() && r.end.saturating_add(1) >= self.ranges[i].start {
            self.ranges[i].start = self.ranges[i].start.min(r.start);
            self.ranges[i].end = self.ranges[i].end.max(r.end);
            while i + 1 < self.ranges.len()
                && self.ranges[i].end.saturating_add(1) >= self.ranges[i + 1].start
            {
                self.ranges[i].end = self.ranges[i].end.max(self.ranges[i + 1].end);
                self.ranges.remove(i + 1);
            }
        } else {
            self.ranges.insert(i, r);
        }
    }

    fn reverse(&mut self, rule: &Rule) {
        let mut result = Self::with_capacity(self.ranges.capacity());
        let mut add_clipped = |start: i128, end: i128| {
            let start = start.max(i64::MIN as i128);
            let end = end.min(i64::MAX as i128);
            if start <= end {
                result.add_range(Range {
                    start: start as i64,
                    end: end as i64,
                });
            }
        };

        for &r in &self.ranges {
            let start = r.start as i128;
            let end = r.end as i128;
            match rule.cmp {
                Cmp::None => {}
                Cmp::Gt(n) => add_clipped(start, end.min(n as i128)),
                Cmp::Lt(n) => add_clipped(start.max(n as i128), end),
            }

            let (mut start, mut end) = match rule.op {
                Op::Add(n) => (start - n as i128, end - n as i128),
                Op::Sub(n) => (n as i128 - end, n as i128 - start),
            };
            match rule.cmp {
                Cmp::None => {}
                Cmp::Gt(n) => start = start.max(n as i128 + 1),
                Cmp::Lt(n) => end = end.min(n as i128 - 1),
            }
            add_clipped(start, end);
        }
        *self = result;
    }
}

impl<'p> FromParser<'p> for Rule {
    fn parse_from(p: &mut Parser<'p>) -> Option<Self> {
        p.expect("acc = ");
        let op = if p.peek_char() == Some(b'a') {
            p.expect("acc + ");
            Op::Add(p.parse()?)
        } else {
            let n = p.parse()?;
            p.expect(" - acc");
            Op::Sub(n)
        };

        let cmp = if !p.at_end() {
            p.expect(" if acc ");
            if p.take_char() == Some(b'>') {
                p.skip(1);
                Cmp::Gt(p.parse()?)
            } else {
                p.skip(1);
                Cmp::Lt(p.parse()?)
            }
        } else {
            Cmp::None
        };

        Some(Rule { op, cmp })
    }
}

impl Rule {
    fn apply(&self, acc: i64) -> i64 {
        if !self.cmp.matches(acc) {
            return acc;
        }
        match self.op {
            Op::Add(n) => n + acc,
            Op::Sub(n) => n - acc,
        }
    }

    fn reverse<'b>(&self, x: i64, r: &'b mut [i64; 2]) -> &'b [i64] {
        let prev = match self.op {
            Op::Add(n) => x - n,
            Op::Sub(n) => n - x,
        };
        let mut idx = 0;
        if !self.cmp.matches(x) {
            r[idx] = x;
            idx += 1;
        }
        if self.cmp.matches(prev) {
            r[idx] = prev;
            idx += 1;
        }

        &r[..idx]
    }
}

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut total1: i64 = 2026;
    let mut rules = Vec::with_capacity(300);

    for l in input.lines() {
        if let Some(rule) = Rule::parse_from(&mut Parser::new(l)) {
            total1 = rule.apply(total1);
            rules.push(rule);
        }
    }

    let mut r = RangeSet::with_capacity(1_000_000);
    r.add(2026);
    for rule in rules.iter().rev() {
        r.reverse(rule);
    }

    (total1, r.len())
}

// test for RangeSet
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_set() {
        let mut rs = RangeSet::new();
        rs.add(5);
        rs.add(7);
        rs.add(6);
        assert_eq!(rs.ranges.len(), 1);
        assert_eq!(rs.ranges[0].start, 5);
        assert_eq!(rs.ranges[0].end, 7);

        rs.add_range(Range { start: 10, end: 12 });
        assert_eq!(rs.ranges.len(), 2);
        assert_eq!(rs.ranges[1].start, 10);
        assert_eq!(rs.ranges[1].end, 12);

        rs.add_range(Range { start: 8, end: 9 });
        assert_eq!(rs.ranges.len(), 1);
        assert_eq!(rs.ranges[0].start, 5);
        assert_eq!(rs.ranges[0].end, 12);
    }

    #[test]
    fn range_set_handles_integer_boundaries() {
        let mut rs = RangeSet::new();
        rs.add(i64::MAX);
        rs.add(i64::MIN);
        rs.add(i64::MIN + 1);
        rs.add(i64::MAX - 1);

        assert_eq!(rs.ranges.len(), 2);
        assert_eq!(rs.ranges[0].start, i64::MIN);
        assert_eq!(rs.ranges[0].end, i64::MIN + 1);
        assert_eq!(rs.ranges[1].start, i64::MAX - 1);
        assert_eq!(rs.ranges[1].end, i64::MAX);
    }

    #[test]
    fn range_set_reverses_rules_pointwise() {
        let outputs = [-4, -3, -2, 0, 1, 2, 5, 6, 7];
        let comparisons = [
            Cmp::None,
            Cmp::Gt(-10),
            Cmp::Gt(0),
            Cmp::Gt(10),
            Cmp::Lt(-10),
            Cmp::Lt(0),
            Cmp::Lt(10),
        ];
        for op in [
            Op::Add(-3),
            Op::Add(0),
            Op::Add(3),
            Op::Sub(-3),
            Op::Sub(0),
            Op::Sub(3),
        ] {
            for cmp in comparisons {
                let rule = Rule { op, cmp };
                let mut rs = RangeSet::new();
                let mut expected = HashSet::new();
                for &n in &outputs {
                    rs.add(n);
                    let mut previous = [0; 2];
                    expected.extend(rule.reverse(n, &mut previous).iter().copied());
                }
                rs.reverse(&rule);
                let actual: HashSet<_> = rs.ranges.iter().flat_map(|r| r.start..=r.end).collect();
                assert_eq!(actual, expected);
                assert!(rs.ranges.windows(2).all(|w| w[0].end + 1 < w[1].start));
            }
        }
    }

    #[test]
    fn range_set_reverse_clips_to_integer_domain() {
        let mut rs = RangeSet::new();
        rs.add_range(Range {
            start: i64::MIN,
            end: i64::MAX,
        });
        rs.reverse(&Rule {
            op: Op::Add(-1),
            cmp: Cmp::None,
        });
        assert_eq!(rs.ranges.len(), 1);
        assert_eq!(rs.ranges[0].start, i64::MIN + 1);
        assert_eq!(rs.ranges[0].end, i64::MAX);

        rs = RangeSet::new();
        rs.add(i64::MIN);
        rs.reverse(&Rule {
            op: Op::Add(1),
            cmp: Cmp::None,
        });
        assert!(rs.ranges.is_empty());

        rs.add(i64::MAX);
        rs.reverse(&Rule {
            op: Op::Sub(i64::MIN),
            cmp: Cmp::Gt(i64::MAX),
        });
        assert_eq!(rs.ranges.len(), 1);
        assert_eq!(rs.ranges[0].start, i64::MAX);
        assert_eq!(rs.ranges[0].end, i64::MAX);
    }
}
