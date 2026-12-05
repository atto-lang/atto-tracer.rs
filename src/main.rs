mod input;
use std::io;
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

use std::collections::{BTreeMap, BTreeSet};

/// A path is positive recorded evidence only. Missing edges never prove
/// independence, since the v1 fixture does not describe event loss.
fn causal_path(
    parents: &BTreeMap<u64, Option<u64>>,
    from: u64,
    to: u64,
) -> Result<Option<Vec<u64>>, String> {
    if !parents.contains_key(&from) || !parents.contains_key(&to) {
        return Err("unknown event endpoint".into());
    }
    let mut current = to;
    let mut path = vec![to];
    while current != from {
        let Some(parent) = parents[&current] else {
            return Ok(None);
        };
        current = parent;
        path.push(parent);
    }
    path.reverse();
    Ok(Some(path))
}

/// Classify only the recorded partial order. Unknown is not concurrent:
/// the input format has no loss/completeness metadata or actor generations.
fn causal_relation(
    parents: &BTreeMap<u64, Option<u64>>,
    a: u64,
    b: u64,
) -> Result<&'static str, String> {
    let forward = causal_path(parents, a, b)?.is_some();
    if a == b {
        return Ok("same-event");
    }
    if forward {
        return Ok("recorded-before");
    }
    if causal_path(parents, b, a)?.is_some() {
        return Ok("recorded-after");
    }
    Ok("unknown")
}

fn run(input: &str, args: &[String]) -> Result<String, String> {
    let mut seen = BTreeSet::new();
    let mut parents = BTreeMap::new();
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
        let parent = if *cause != "-" {
            let cause: u64 = number(cause, line)?;
            if !seen.contains(&cause) {
                return Err(format!("line {line}: unknown cause"));
            }
            output.push_str(&format!("  e{cause} -> e{id};\n"));
            Some(cause)
        } else {
            None
        };
        parents.insert(id, parent);
        seen.insert(id);
        last = tick;
    }
    output.push_str("}\n");
    match args {
        [] => Ok(output),
        [flag, from, to] if flag == "--causal-path" => {
            let from = number(from, 0)?;
            let to = number(to, 0)?;
            match causal_path(&parents, from, to)? {
                Some(path) => Ok(format!(
                    "recorded path: {}\n",
                    path.iter().map(u64::to_string).collect::<Vec<_>>().join(" -> ")
                )),
                None => Ok("unknown: no recorded path\n".into()),
            }
        }
        [flag, a, b] if flag == "--causal-relation" => {
            let a = number(a, 0)?;
            let b = number(b, 0)?;
            Ok(format!("{}\n", causal_relation(&parents, a, b)?))
        }
        _ => Err("usage: atto-tracer [--causal-path FROM TO | --causal-relation A B]".into()),
    }
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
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
    fn recorded_path_is_not_timestamp_or_actor_order() {
        let input = "v1 1 9 a send -\nv1 1 2 b receive 9\nv1 2 4 a timer -\nv1 2 3 b send 2";
        let query = |from: &str, to: &str| {
            run(input, &["--causal-path".into(), from.into(), to.into()])
        };
        assert_eq!(query("9", "3").unwrap(), "recorded path: 9 -> 2 -> 3\n");
        assert_eq!(query("9", "4").unwrap(), "unknown: no recorded path\n");
        assert_eq!(query("3", "9").unwrap(), "unknown: no recorded path\n");
        assert_eq!(query("3", "3").unwrap(), "recorded path: 3\n");
        assert!(query("8", "3").is_err());
        let args = ["--causal-path".into(), "9".into(), "3".into()];
        assert!(run(&format!("{input}\nv1 3 7 a timer 8"), &args).is_err());
    }

    #[test]
    fn causal_relation_respects_direction_and_unknown() {
        let input = "v1 1 9 a send -\nv1 1 2 b receive 9\nv1 1 4 a timer -";
        let query = |a: &str, b: &str| {
            run(input, &["--causal-relation".into(), a.into(), b.into()])
        };
        assert_eq!(query("9", "2").unwrap(), "recorded-before\n");
        assert_eq!(query("2", "9").unwrap(), "recorded-after\n");
        assert_eq!(query("9", "9").unwrap(), "same-event\n");
        assert_eq!(query("9", "4").unwrap(), "unknown\n");
        assert!(query("99", "99").is_err());
        assert!(query("9", "bad").is_err());
        let args = ["--causal-relation".into(), "9".into(), "2".into()];
        assert!(run(&format!("{input}\nv1 1 5 a timer 99"), &args).is_err());
    }

    #[test]
    fn all_four_event_forests_agree_with_transitive_closure() {
        // Independent Floyd-Warshall closure across every parent assignment.
        for p2 in 0..2 {
            for p3 in 0..3 {
                for p4 in 0..4 {
                    let mut parents = BTreeMap::new();
                    let mut reach = [[false; 4]; 4];
                    for (i, p) in [0, p2, p3, p4].into_iter().enumerate() {
                        parents.insert(i as u64 + 1, (p != 0).then_some(p as u64));
                        reach[i][i] = true;
                        if p != 0 {
                            reach[p - 1][i] = true;
                        }
                    }
                    for k in 0..4 {
                        let via = reach[k];
                        for row in &mut reach {
                            if row[k] {
                                for (cell, edge) in row.iter_mut().zip(via) {
                                    *cell |= edge;
                                }
                            }
                        }
                    }
                    for (i, row) in reach.iter().enumerate() {
                        for (j, expected) in row.iter().enumerate() {
                            let path = causal_path(&parents, i as u64 + 1, j as u64 + 1).unwrap();
                            assert_eq!(path.is_some(), *expected);
                            let relation = if i == j {
                                "same-event"
                            } else if *expected {
                                "recorded-before"
                            } else if reach[j][i] {
                                "recorded-after"
                            } else {
                                "unknown"
                            };
                            assert_eq!(
                                causal_relation(&parents, i as u64 + 1, j as u64 + 1).unwrap(),
                                relation
                            );
                            if let Some(path) = path {
                                assert_eq!(path.first(), Some(&(i as u64 + 1)));
                                assert_eq!(path.last(), Some(&(j as u64 + 1)));
                                for pair in path.windows(2) {
                                    assert_eq!(parents[&pair[1]], Some(pair[0]));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_bad_input() {
        assert!(run("v1 1 8 worker receive 9", &[]).is_err());
    }
}
