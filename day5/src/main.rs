use std::collections::VecDeque;

use util::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Backspace,
    Octal,
    Number(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
}

impl Command {
    fn apply(self, n: u64) -> u64 {
        match self {
            Command::Backspace => n / 10,
            Command::Octal => {
                let mut result = 0;
                let mut temp = n;
                let mut multiplier = 1;
                while temp > 0 {
                    result += (temp % 8) * multiplier;
                    temp /= 8;
                    multiplier *= 10;
                }
                result
            }
            Command::Number(d) => n * 10 + d as u64,
            Command::Mul(d) => n * d as u64,
            Command::Div(d) => n / d as u64,
            Command::Replace(a, b) => {
                if n == 0 {
                    return if a == 0 { b as u64 } else { 0 };
                }
                let mut result = 0;
                let mut temp = n;
                let mut multiplier = 1;
                while temp > 0 {
                    let digit = temp % 10;
                    if digit == a as u64 {
                        result += (b as u64) * multiplier;
                    } else {
                        result += digit * multiplier;
                    }
                    temp /= 10;
                    multiplier *= 10;
                }
                result
            }
        }
    }
}

impl<'a> FromParser<'a> for Command {
    fn parse_from(p: &mut Parser<'a>) -> Option<Self> {
        match p.expect("[").take_char()? {
            c @ b'0'..=b'9' => {
                if p.peek_char()? == b'-' {
                    let d = p.expect("->").take_char()?;
                    p.expect("]");
                    Some(Command::Replace(c - b'0', d - b'0'))
                } else {
                    p.expect("]");
                    Some(Command::Number(c - b'0'))
                }
            }
            b'*' => {
                let c = p.take_char()?;
                p.expect("]");
                Some(Command::Mul(c - b'0'))
            }
            b'/' => {
                let c = p.take_char()?;
                p.expect("]");
                Some(Command::Div(c - b'0'))
            }
            b'b' => {
                p.expect("ksp]");
                Some(Command::Backspace)
            }
            b'o' => {
                p.expect("ct]");
                Some(Command::Octal)
            }
            _ => None,
        }
    }
}

#[aoc_day]
fn solve(input: Input) -> impl AocResult {
    let commands = Parser::new(input.str())
        .parse_iter::<Command>(" ")
        .collect::<Vec<_>>();

    let mut queue = VecDeque::new();
    let mut total1 = 0;
    let mut total2 = 0;
    let mut numbers = vec![false; 10000];
    queue.push_back((0, 0));

    while let Some((n, presses)) = queue.pop_front() {
        for &c in &commands {
            let next = c.apply(n);
            if next >= 10000 || numbers[next as usize] {
                continue;
            }
            numbers[next as usize] = true;
            if presses < 3 {
                total1 += next;
            }
            total2 += next;
            queue.push_back((next, presses + 1));
        }
    }

    (total1, total2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backspace_removes_last_decimal_digit() {
        assert_eq!(Command::Backspace.apply(1234), 123);
        assert_eq!(Command::Backspace.apply(7), 0);
        assert_eq!(Command::Backspace.apply(0), 0);
    }

    #[test]
    fn octal_replaces_decimal_number_with_octal_representation() {
        assert_eq!(Command::Octal.apply(10), 12);
        assert_eq!(Command::Octal.apply(77), 115);
        assert_eq!(Command::Octal.apply(100), 144);
        assert_eq!(Command::Octal.apply(123), 173);
        assert_eq!(Command::Octal.apply(0), 0);
    }

    #[test]
    fn number_appends_digit() {
        assert_eq!(Command::Number(5).apply(123), 1235);
        assert_eq!(Command::Number(0).apply(0), 0);
        assert_eq!(Command::Number(9).apply(42), 429);
    }

    #[test]
    fn multiply_scales_number() {
        assert_eq!(Command::Mul(3).apply(12), 36);
        assert_eq!(Command::Mul(0).apply(12), 0);
        assert_eq!(Command::Mul(7).apply(0), 0);
    }

    #[test]
    fn divide_performs_integer_division() {
        assert_eq!(Command::Div(3).apply(12), 4);
        assert_eq!(Command::Div(5).apply(12), 2);
        assert_eq!(Command::Div(7).apply(0), 0);
    }

    #[test]
    fn replace_changes_matching_decimal_digits() {
        assert_eq!(Command::Replace(2, 7).apply(12022), 17077);
        assert_eq!(Command::Replace(2, 2).apply(12022), 12022);
        assert_eq!(Command::Replace(2, 7).apply(303), 303);
        assert_eq!(Command::Replace(0, 9).apply(0), 9);
        assert_eq!(Command::Replace(2, 9).apply(0), 0);
    }
}
