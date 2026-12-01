use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}
fn number<T: std::str::FromStr>(value: &str, line: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("line {line}: invalid number {value}"))
}

use std::collections::BTreeSet;
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut seen = BTreeSet::new();
    let mut last = 0;
    let mut output = String::from("digraph trace {\n");
    for (line, f) in rows(input) {
        let ["v1", tick, id, actor, kind, cause] = f.as_slice() else {
            return Err(format!("line {line}: invalid event"));
        };
        let tick: u64 = number(tick, line)?;
        let id: u64 = number(id, line)?;
        if tick < last
            || id == 0
            || seen.contains(&id)
            || !matches!(*kind, "send" | "receive" | "timer")
            || !actor
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        {
            return Err(format!("line {line}: invalid event identity or order"));
        }
        output.push_str(&format!("  e{id} [label=\"{actor} {kind} @ {tick}\"];\n"));
        if *cause != "-" {
            let cause: u64 = number(cause, line)?;
            if !seen.contains(&cause) {
                return Err(format!("line {line}: unknown cause"));
            }
            output.push_str(&format!("  e{cause} -> e{id};\n"));
        }
        seen.insert(id);
        last = tick;
    }
    output.push_str("}\n");
    Ok(output)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(run(include_str!("../examples/input.txt"), &[]).unwrap(), "digraph trace {\n  e8 [label=\"publisher send @ 1\"];\n  e9 [label=\"worker receive @ 2\"];\n  e8 -> e9;\n}\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("v1 1 8 worker receive 9", &[]).is_err());
    }
}
