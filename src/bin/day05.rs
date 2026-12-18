use std::{collections::HashSet, str::FromStr, time::Instant};

#[derive(Debug, Clone)]
enum Button {
    Append { value: u64, shift: u64 },
    Mul(u64),
    Div(u64),
    Replace { from: String, to: String },
    Oct,
    Bksp,
}

impl Button {
    // `None` = the press has no effect (result exceeds `limi`, or overflows).
    fn apply(&self, v: u64, limit: u64) -> Option<u64> {
        let n = match self {
            Button::Append { value, shift } => v * shift + value,
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace { from, to } => v
                .to_string()
                .replace(from, to)
                .parse()
                .expect("replacement yields digits"),
            Button::Oct => format!("{v:o}")
                .parse()
                .expect("octal digits are decimal digits"),
            Button::Bksp => v / 10,
        };
        (n <= limit).then_some(n)
    }
}

impl FromStr for Button {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("missing brackets: {s}"))?;

        let num = |t: &str| t.parse::<u64>().map_err(|e| format!("{t}: {e}"));

        Ok(match inner {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ if inner.starts_with('*') => Button::Mul(num(&inner[1..])?),
            _ if inner.starts_with('/') => Button::Div(num(&inner[1..])?),
            _ if inner.contains("->") => {
                let (from, to) = inner.split_once("->").unwrap();
                Button::Replace {
                    from: from.into(),
                    to: to.into(),
                }
            }
            _ => Button::Append {
                value: num(inner)?,
                shift: 10u64.pow(inner.len() as u32),
            },
        })
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .expect("invalid button")
}

/// Sum of every distinct value reachable from 0, using at most `max_presses`
/// presses (`None` = unlimited), never displaying a value above `limit`.
fn search(buttons: &[Button], max_presses: Option<usize>, limit: u64) -> u64 {
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier = vec![0u64];
    let mut depth = 0;

    while !frontier.is_empty() && max_presses.map_or(true, |m| depth < m) {
        let mut next = Vec::new();
        for &v in &frontier {
            for n in buttons.iter().filter_map(|b| b.apply(v, limit)) {
                if seen.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
        depth += 1;
    }

    seen.iter().sum()
}

fn part1(buttons: &[Button]) -> u64 {
    search(buttons, Some(3), u64::MAX)
}

fn part2(buttons: &[Button]) -> u64 {
    search(buttons, None, 9999)
}

fn main() {
    let input = advent_of_code_2026::input(5).expect("Reading the input failed");
    let buttons = parse(&input);

    let start = Instant::now();
    println!("part 1: {} ({:?})", part1(&buttons), start.elapsed());

    let start = Instant::now();
    println!("part 2: {} ({:?})", part2(&buttons), start.elapsed());
}
