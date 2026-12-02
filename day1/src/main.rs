use util::*;

fn push(top: &mut [(i32, i32); 3], val: (i32, i32), comp: impl Fn(i32, i32) -> bool) {
    if comp(val.1, top[0].1) {
        top[0] = val;
        for j in 1..3 {
            if comp(top[j - 1].1, top[j].1) {
                (top[j - 1], top[j]) = (top[j], top[j - 1]);
            } else {
                return;
            }
        }
    }
}

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut counts = vec![0; 1000];

    for l in input.lines() {
        let mut p = Parser::new(l);
        while !p.at_end() {
            let idx = p.parse::<usize>().unwrap();
            counts[idx] += 1;
        }
    }

    let mut top = [(-1, 0); 3];
    let mut bottom = [(-1, i32::MAX); 3];
    for (i, &c) in counts.iter().enumerate() {
        if c > 0 {
            push(&mut top, (i as i32, c), |a, b| a > b);
            push(&mut bottom, (i as i32, c), |a, b| a < b);
        }
    }

    let total1 = top[0].0 * top[1].0 * top[2].0;
    let total2 = bottom[0].0 * bottom[1].0 * bottom[2].0;

    (total1, total2)
}
