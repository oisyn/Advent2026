#![allow(unused)]

use std::collections::{BTreeMap, HashMap, hash_map::Entry};

use util::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Position {
    Absolute(Coord<i32>),
    Relative(usize, Coord<i32>),
    Between(usize, usize),
}

impl Default for Position {
    fn default() -> Self {
        Position::Absolute(Coord { x: 0, y: 0 })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct NodeId(u16);

impl NodeId {
    pub fn new(id: usize) -> Self {
        NodeId(id as u16)
    }

    pub fn index(self) -> usize {
        self.0 as usize
    }
}

const fn node_id(id: usize) -> NodeId {
    NodeId(id as u16)
}

impl PartialOrd for NodeId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for NodeId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.wrapping_sub(1).cmp(&other.0.wrapping_sub(1))
    }
}

fn eval(idx: usize, p: &mut Vec<Position>) -> Coord<i32> {
    match p[idx] {
        Position::Absolute(c) => c,
        Position::Relative(from_idx, offset) => {
            let from = eval(from_idx, p);
            let c = from + offset;
            p[idx] = Position::Absolute(c);
            c
        }
        Position::Between(a, b) => {
            let ca = eval(a, p);
            let cb = eval(b, p);
            let c = (ca + cb) / 2;
            p[idx] = Position::Absolute(c);
            c
        }
    }
}

fn pivot(
    eq: &mut BTreeMap<NodeId, f64>,
    coord: &mut Coord<f64>,
    peq: &BTreeMap<NodeId, f64>,
    pcoord: Coord<f64>,
    coeff: f64,
) {
    *coord -= pcoord * coeff;
    for (node, c) in peq {
        match eq.entry(*node) {
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(-*c * coeff);
                continue;
            }
            std::collections::btree_map::Entry::Occupied(mut e) => {
                let v = e.get_mut();
                *v -= *c * coeff;
                if *v == 0.0 {
                    e.remove();
                }
            }
        }
    }
}

fn scale(eq: &mut BTreeMap<NodeId, f64>, coord: &mut Coord<f64>, factor: f64) {
    *coord *= factor;
    for c in eq.values_mut() {
        *c *= factor;
    }
}

fn infer_value(
    rules: &[(usize, Position)],
    rule_refs: &HashMap<usize, Vec<usize>>,
    start: usize,
) -> Coord<f64> {
    let mut stack = vec![start];
    let mut done = vec![false; rule_refs.len()];
    let mut matrix: Vec<(BTreeMap<NodeId, f64>, Coord<f64>)> = Vec::new();

    while let Some(idx) = stack.pop() {
        if let Some(rule_idxs) = rule_refs.get(&idx) {
            for &rule_idx in rule_idxs {
                if done[rule_idx].exchange(true) {
                    continue;
                }
                let (i, pos) = rules[rule_idx];
                stack.push(i);
                let eq = match pos {
                    Position::Absolute(coord) => {
                        //known.insert(node_id(i), coord.to());
                        //continue;
                        ([(node_id(i), 1.0)].into_iter().collect(), coord.to())
                    }
                    Position::Relative(from_idx, coord) => {
                        stack.push(from_idx);
                        (
                            [(node_id(i), 1.0), (node_id(from_idx), -1.0)]
                                .into_iter()
                                .collect(),
                            coord.to(),
                        )
                    }
                    Position::Between(a, b) => {
                        stack.push(a);
                        stack.push(b);
                        (
                            [(node_id(i), 1.0), (node_id(a), -0.5), (node_id(b), -0.5)]
                                .into_iter()
                                .collect(),
                            coord(0.0, 0.0),
                        )
                    }
                };
                matrix.push(eq);
            }
        }
    }

    matrix.sort_by(|(eq1, _), (eq2, _)| eq1.keys().cmp(eq2.keys()));

    let mut pivots = HashMap::new();
    for (mut eq, mut coord) in matrix.into_iter() {
        while let Some((&node, &coeff)) = eq.first_key_value() {
            assert!(coeff != 0.0);
            match pivots.entry(node) {
                Entry::Vacant(e) => {
                    scale(&mut eq, &mut coord, 1.0 / coeff);
                    e.insert((eq, coord));
                    break;
                }
                Entry::Occupied(e) => {
                    let (peq, pcoord) = e.get();
                    pivot(&mut eq, &mut coord, peq, *pcoord, coeff);
                }
            }
        }
    }

    pivots[&node_id(0)].1
}

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut positions = Vec::with_capacity(1000);
    let mut names = HashMap::new();
    let mut name_idx = |name| -> usize {
        let new_idx = names.len();
        *names.entry(name).or_insert(new_idx)
    };
    let mut rules = Vec::with_capacity(1000);
    let mut rule_refs: HashMap<usize, Vec<usize>> = HashMap::with_capacity(1000);

    name_idx("X");

    for l in input.lines() {
        let mut p = Parser::new(l);
        let name = p.take_while(|c| c != b' ');
        let idx = name_idx(name);
        p.expect(" is ");
        let c = p.peek_char();
        let pos = if c == Some(b'a') {
            p.expect("at ");
            let x = p.parse().unwrap();
            p.expect(",");
            let y = p.parse().unwrap();
            Position::Absolute(coord(x, y))
        } else if c == Some(b'b') {
            p.expect("between ");
            let a = name_idx(&p.take_while(|c| c != b' '));
            p.expect(" and ");
            let b = name_idx(p.remainder());
            Position::Between(a, b)
        } else {
            let x = p.parse().unwrap();
            p.expect(",");
            let y = p.parse().unwrap();
            p.expect(" from ");
            let from_idx = name_idx(p.remainder());
            Position::Relative(from_idx, coord(x, y))
        };
        if idx >= positions.len() {
            positions.resize_with(idx + 1, Position::default);
        }
        positions[idx] = pos;

        let rule_idx = rules.len();
        rules.push((idx, pos));
        rule_refs.entry(idx).or_default().push(rule_idx);
        match pos {
            Position::Relative(from_idx, _) => {
                rule_refs.entry(from_idx).or_default().push(rule_idx)
            }
            Position::Between(a, b) => {
                rule_refs.entry(a).or_default().push(rule_idx);
                rule_refs.entry(b).or_default().push(rule_idx);
            }
            _ => {}
        }
    }

    let shovel = names["SHOVEL"];
    let ans1 = eval(shovel, &mut positions);

    let ans2 = infer_value(&rules, &rule_refs, names["X"]);

    (ans1, ans2)
}
