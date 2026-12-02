# Render actor trace causality

Build a deterministic Graphviz DOT graph from validated actor events. Each node identifies the actor, event kind and tick, and edges link recorded causes to consequences.

## Input

Each row is `v1 TICK ID ACTOR KIND CAUSE`, compatible with the standalone tooling-protocol fixtures.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
digraph trace {
  e8 [label="publisher send @ 1"];
  e9 [label="worker receive @ 2"];
  e8 -> e9;
}
```

Run the tests with `cargo test --locked`.

## Current scope

The command reads a saved trace. Runtime event capture and OpenTelemetry export are future work.

## Input limits

Standard input is limited to 1 MiB.
