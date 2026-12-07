pub enum Op {
    Digit(i64),
    Mul(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

impl Op {
    pub fn parse_tokens(line: &str) -> Result<Vec<Op>, Box<dyn std::error::Error>> {
        line.split_whitespace().map(Self::parse_token).collect()
    }

    pub fn exec(&self, val: i64) -> i64 {
        match *self {
            Op::Digit(v) => val * 10 + v,
            Op::Mul(v) => val * v,
            Op::Div(v) => val / v,
            Op::Replace(a, b) => Op::replace_single_digit(val, a, b),
            Op::Oct => Op::to_octal_digits(val),
            Op::Bksp => val / 10,
        }
    }

    fn parse_token(raw: &str) -> Result<Op, Box<dyn std::error::Error>> {
        let s = raw.trim_matches(&['[', ']'][..]);

        if s == "oct" {
            Ok(Op::Oct)
        } else if s == "bksp" {
            Ok(Op::Bksp)
        } else if let Some(rest) = s.strip_prefix('*') {
            Ok(Op::Mul(rest.parse()?))
        } else if let Some(rest) = s.strip_prefix('/') {
            Ok(Op::Div(rest.parse()?))
        } else if let Some((from, to)) = s.split_once("->") {
            Ok(Op::Replace(from.parse()?, to.parse()?))
        } else {
            Ok(Op::Digit(s.parse()?))
        }
    }

    fn to_octal_digits(mut n: i64) -> i64 {
        let sign = n.signum();
        n = n.abs();

        let mut result = 0;
        let mut place = 1;

        while n > 0 {
            let remainder = n % 8;
            result += remainder * place;
            place *= 10;
            n /= 8;
        }

        result * sign
    }
    fn replace_single_digit(mut n: i64, from: i64, to: i64) -> i64 {
        if n == 0 {
            return if from == 0 { to } else { 0 };
        }

        let sign = n.signum();
        n = n.abs();

        let mut result = 0;
        let mut place = 1;

        while n > 0 {
            let mut digit = n % 10;
            if digit == from {
                digit = to;
            }
            result += digit * place;
            place *= 10;
            n /= 10;
        }

        result * sign
    }
}
