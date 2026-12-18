use util::*;

fn invert_pos(len: usize, mut pos: usize) -> usize {
    while pos >= len {
        let step = ((8 * (pos - len) + 1).isqrt() + 1) / 2;
        assert!(step > 0, "pos = {pos}");
        let end = (step * (step + 1)) / 2 + len;
        let step_pos = end - pos - 1;
        pos = step + step_pos - 1;
    }
    pos
}

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut p = Parser::new(input.str());
    let seed = p.expect("Seed: ").take_while(|c| !is_nl(c)).as_bytes();
    let start = p.next_line().expect("Password start: ").parse::<usize>()? - 1;
    let length = p.next_line().expect("Password length: ").parse::<usize>()?;

    let mut ans1 = String::with_capacity(length);
    for i in start..start + length {
        let pos = invert_pos(seed.len(), i);
        ans1.push(seed[pos] as char);
    }

    const ANS2_START: usize = 100000000000000;
    let mut ans2 = String::with_capacity(length);
    for i in start + ANS2_START..start + length {
        let pos = invert_pos(seed.len(), i);
        ans2.push(seed[pos] as char);
    }

    Some((ans1, ans2))
}
