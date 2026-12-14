use util::*;

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut total1 = 0;
    let mut positions = Vec::new();
    let mut invalid = Vec::new();
    let mut full_input = Vec::new();

    let mut process = |b: &[u8]| {
        positions.clear();
        positions.extend(b.iter().copied().enumerate().filter(|&(_, c)| c != b'?'));
        if positions.is_empty() {
            return 1;
        }

        invalid.clear();
        invalid.resize(b.len(), false);
        invalid[0] = true;
        let mut max = 0;
        for i in 0..positions.len() - 1 {
            for j in i + 1..positions.len() {
                let (i, c) = positions[i];
                let (j, d) = positions[j];
                if c != d {
                    invalid[j - i] = true;
                    max = max.max(j - i);
                }
            }
        }
        if max == 0 {
            return 1;
        }

        for i in 2..=max + 1 {
            let mut d = i;
            while d <= max && !invalid[d] {
                d += i;
            }
            if d > max {
                return i;
            }
        }
        unreachable!();
    };

    for l in input.lines() {
        let b = l.as_bytes();
        full_input.extend(b);

        total1 += process(b);
    }

    let total2 = process(&full_input);
    (total1, total2)
}
