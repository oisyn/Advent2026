use util::*;

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let field = FieldView::from_ascii(input.bytes()).unwrap();
    let mut total1 = 0;
    let mut total2 = 0;

    for y in 0..field.height() - 1 {
        for x in 0..field.width() - 1 {
            if *field.get(x, y) != b'#' {
                continue;
            }

            let max = usize::min(field.width() - 1 - x, field.height() - 1 - y);
            for d in 1..=max {
                if *field.get(x + d, y) == b'#'
                    && *field.get(x, y + d) == b'#'
                    && *field.get(x + d, y + d) == b'#'
                {
                    total1 += 1;
                    total2 += 1;
                }
            }

            let maxdown = usize::min(x, field.height() - 1 - y);
            for dy in 1..=maxdown {
                let max = usize::min(field.width() - 1 - x, field.height() - 1 - y - dy);
                for dx in 1..=max {
                    if *field.get(x + dx, y + dy) == b'#'
                        && *field.get(x - dy, y + dx) == b'#'
                        && *field.get(x + dx - dy, y + dy + dx) == b'#'
                    {
                        total2 += 1;
                    }
                }
            }
        }
    }

    (total1, total2)
}
