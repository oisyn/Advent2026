use std::collections::{HashMap, VecDeque};

use itertools::*;
use util::*;

const LEFT: usize = 0;
const UP: usize = 1;
const RIGHT: usize = 2;
const DOWN: usize = 3;

const OTHER_DIRS: [[usize; 3]; 4] = [
    [UP, RIGHT, DOWN],
    [LEFT, RIGHT, DOWN],
    [LEFT, UP, DOWN],
    [LEFT, UP, RIGHT],
];
const DIFFS: [Coord<i32>; 4] = [
    Coord::new(-1, 0),
    Coord::new(0, -1),
    Coord::new(1, 0),
    Coord::new(0, 1),
];

#[derive(Clone)]
struct Room<'a> {
    recursive: FieldView<'a, u8>,
    mundane: FieldView<'a, u8>,
}

type Matrix = [[i64; 4]; 4];

fn connections(coord: Coord<i32>, side: usize) -> [(Coord<i32>, usize); 4] {
    [
        (coord, OTHER_DIRS[side][0]),
        (coord, OTHER_DIRS[side][1]),
        (coord, OTHER_DIRS[side][2]),
        (coord + DIFFS[side], (side + 2) % 4),
    ]
}

impl<'a> Room<'a> {
    fn new(recursive: &'a str, mundane: &'a str) -> Self {
        Self {
            recursive: FieldView::from_ascii(recursive.as_bytes()).unwrap(),
            mundane: FieldView::from_ascii(mundane.as_bytes()).unwrap(),
        }
    }

    fn get_mundane_matrix(&self) -> Matrix {
        let width = self.mundane.width();
        let height = self.mundane.height();

        let hcenter = (width / 2) as i32;
        let vcenter = (height / 2) as i32;
        let left = Coord::new(0, vcenter);
        let up = Coord::new(hcenter, 0);
        let right = Coord::new(width as i32 - 1, vcenter);
        let down = Coord::new(hcenter, height as i32 - 1);

        let mut queue = VecDeque::new();
        queue.push_back((0, left, 0));
        queue.push_back((1, up, 0));
        queue.push_back((2, right, 0));
        queue.push_back((3, down, 0));
        let mut active = [0b1110, 0b1101, 0b1011, 0b0111];
        let mut field = FieldMutView::create_with_value([-1; 4], width, width, height);
        field[left][LEFT] = 0;
        field[up][UP] = 0;
        field[right][RIGHT] = 0;
        field[down][DOWN] = 0;

        let mut matrix = [[0; 4]; 4];

        while let Some((dir, coord, steps)) = queue.pop_front() {
            if active[dir] == 0 {
                if active.iter().all(|&n| n == 0) {
                    break;
                }
                continue;
            }

            for n in coord.neighbors4() {
                if field.in_bounds_coord(n) && field[n][dir] == -1 && self.mundane[n] == b'.' {
                    field[n][dir] = steps + 1;
                    for i in 0..4 {
                        if active[dir] & (1 << i) != 0 && field[n][i] != -1 {
                            let t = (field[n][i] + steps + 1) as i64;
                            matrix[dir][i] = t;
                            matrix[i][dir] = t;
                            active[dir] &= !(1 << i);
                            active[i] &= !(1 << dir);
                        }
                    }
                    if active[dir] != 0 {
                        queue.push_back((dir, n, steps + 1));
                    }
                }
            }
        }

        matrix
    }

    fn get_recursive_matrix(&self, submatrices: &HashMap<u8, Matrix>, dirmask: u8) -> Matrix {
        let width = self.recursive.width();
        let height = self.recursive.height();

        let hcenter = (width / 2) as i32;
        let vcenter = (height / 2) as i32;
        let left = Coord::new(0, vcenter);
        let up = Coord::new(hcenter, 0);
        let right = Coord::new(width as i32 - 1, vcenter);
        let down = Coord::new(hcenter, height as i32 - 1);

        let mut queue = VecDeque::new();
        queue.push_back((LEFT, left, LEFT, 0));
        queue.push_back((UP, up, UP, 0));
        queue.push_back((RIGHT, right, RIGHT, 0));
        queue.push_back((DOWN, down, DOWN, 0));
        let mut active = [
            dirmask & 0b1110,
            dirmask & 0b1101,
            dirmask & 0b1011,
            dirmask & 0b0111,
        ];
        let mut done = HashMap::new();
        done.insert((LEFT, left, LEFT), 0);
        done.insert((UP, up, UP), 0);
        done.insert((RIGHT, right, RIGHT), 0);
        done.insert((DOWN, down, DOWN), 0);

        let mut conn = [[0; 4]; 4];

        while let Some((dir, coord, side, steps)) = queue.pop_front() {
            if active[dir] == 0 {
                if active.iter().all(|&n| n == 0) {
                    break;
                }
                continue;
            }

            for (ncoord, nside) in connections(coord, side) {
                if self.recursive.in_bounds_coord(ncoord)
                    && !done.contains_key(&(dir, ncoord, nside))
                {
                    let s = if coord == ncoord {
                        let s = submatrices.get(&self.recursive[ncoord]).unwrap()[side][nside];
                        if s == 0 {
                            continue;
                        }
                        s
                    } else {
                        1
                    };
                    done.insert((dir, ncoord, nside), steps + s);
                    for o in OTHER_DIRS[dir] {
                        if active[dir] & (1 << o) != 0 && done.contains_key(&(o, ncoord, nside)) {
                            let t = done.get(&(o, ncoord, nside)).unwrap() + steps + s;
                            conn[dir][o] = t;
                            conn[o][dir] = t;
                            active[dir] &= !(1 << o);
                            active[o] &= !(1 << dir);
                        }
                    }
                    if active[dir] != 0 {
                        queue.push_back((dir, ncoord, nside, steps + s));
                    }
                }
            }
        }

        conn
    }
}

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut rooms: HashMap<u8, Room> = HashMap::new();

    for (name, recursive, mundane) in input.paragraphs().tuples() {
        rooms.insert(name.as_bytes()[6], Room::new(recursive, mundane));
    }

    const NUM_RECURSIONS: i32 = 9;
    let mut below = HashMap::new();
    let mut current = HashMap::new();

    for (&name, room) in &rooms {
        current.insert(name, room.get_mundane_matrix());
    }

    const ALL_DIRS: u8 = 0b1111;
    const ONLY_LEFT_RIGHT: u8 = 0b0101;

    for i in 0..NUM_RECURSIONS {
        std::mem::swap(&mut below, &mut current);
        for (&name, room) in &rooms {
            current.insert(
                name,
                room.get_recursive_matrix(
                    &below,
                    if i == NUM_RECURSIONS - 1 {
                        ONLY_LEFT_RIGHT
                    } else {
                        ALL_DIRS
                    },
                ),
            );
        }
    }

    let total1 = current[&b'T'][LEFT][RIGHT];

    (total1, 0)
}
