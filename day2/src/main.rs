use util::*;

const fn gen_lut() -> [u8; 256] {
    let mut lut = [255u8; 256];
    lut[b'r' as usize] = 0;
    lut[b'o' as usize] = 1;
    lut[b'y' as usize] = 2;
    lut[b'g' as usize] = 3;
    lut[b'b' as usize] = 4;
    lut[b'v' as usize] = 5;
    lut
}

const LUT: [u8; 256] = gen_lut();

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let mut total1 = 0;
    let mut curr = 0;
    let mut count = [0; 6];
    let mut len = 0;
    for &c in input.bytes() {
        let n = LUT[c as usize];
        if n == 255 {
            break;
        }
        let a = if n > curr { n - curr } else { 6 - curr + n };
        total1 += a as u32;
        curr = n;
        count[n as usize] += 1;
        len += 1;
    }

    let mut total2 = 0;
    curr = 0;
    for _ in 0..len {
        for i in 0..6 {
            let n = (curr + 6 - i) % 6;
            if count[n as usize] == 0 {
                continue;
            }
            count[n as usize] -= 1;
            let a = if n > curr { n - curr } else { 6 - curr + n };
            total2 += a as u32;
            curr = n;
            break;
        }
    }

    (total1, total2)
}
