use std::collections::HashMap;

use inplace_containers::InplaceVector;
use util::*;

#[derive(Default, Debug, Clone)]
struct Node {
    edges: InplaceVector<i32, 4>,
    coord: Coord<i32>,
}

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut nodes: HashMap<i32, Node> = HashMap::new();

    for l in input.lines() {
        let mut p = Parser::new(l);
        let id = p.parse::<i32>().unwrap();
        p.expect("-");
        let edges: InplaceVector<i32, 4> = p.parse_iter(",").collect();
        nodes.entry(id).or_default().edges.extend(&edges);
        for &e in &edges {
            nodes.entry(e).or_default().edges.push(id);
        }
    }

    let size = nodes.len().isqrt();
    let mut row = Vec::with_capacity(size);

    let corner = nodes
        .iter()
        .find_map(|(&id, n)| (n.edges.len() == 2).then_some(id))
        .unwrap();
    row.push(corner);
    let mut prev = -1;
    while row.len() < size {
        let last = *row.last().unwrap();
        let next = nodes[&last]
            .edges
            .iter()
            .copied()
            .find(|&e| e != prev && nodes[&e].edges.len() <= 3)
            .unwrap();
        prev = last;
        row.push(next);
        nodes.get_mut(&next).unwrap().coord = coord(row.len() - 1, 0).to();
    }

    let mut lasttopleft = -1;
    let mut node1 = 0;

    for y in 1..size {
        let mut topleft = row[0];
        let mut left = nodes[&topleft]
            .edges
            .iter()
            .copied()
            .find(|&e| e != lasttopleft && e != row[1])
            .unwrap();
        nodes.get_mut(&left).unwrap().coord = coord(0, y).to();
        lasttopleft = topleft;
        row[0] = left;
        for x in 1..size {
            let top = row[x];
            let topn = &nodes[&top];
            let e = nodes[&left]
                .edges
                .iter()
                .copied()
                .find(|&e| e != topleft && topn.edges.contains(&e))
                .unwrap();
            nodes.get_mut(&e).unwrap().coord = coord(x, y).to();
            row[x] = e;
            topleft = top;
            left = e;

            if x == size / 2 && y == size / 2 {
                node1 = e;
            }
        }
    }

    if input.is_example() {
        return (node1, Default::default());
    }

    let p1 = nodes[&1].coord;
    let p2 = nodes[&2].coord;
    let p3 = nodes[&3].coord;

    const P1: Coord<i32> = Coord::new(47, 30);
    const P2: Coord<i32> = Coord::new(29, 59);
    const P3: Coord<i32> = Coord::new(56, 35);

    let pu = p2 - p1;
    let pv = p3 - p1;
    let qu = P2 - P1;
    let qv = P3 - P1;
    let det = pu.wedge(pv);
    let mut mat = Transform {
        x: (qu * pv.y - qv * pu.y) / det,
        y: (qv * pu.x - qu * pv.x) / det,
        t: coord(0, 0),
    };
    mat.t = P1 - mat * p1;

    let coord2 = mat * nodes[&2026].coord;

    (node1, coord2)
}
