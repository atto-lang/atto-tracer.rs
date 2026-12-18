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

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Input is the saved v1 event stream on stdin (1 MiB cap), output is deterministic Graphviz DOT. Live capture and telemetry export are not supported by this documented scope. A launcher `atto trace` route is not established by the v1 inventory.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.

## Runtime observability integration (candidate)

New typed offline library summarizes explicitly recorded causal edges, root count, maximum recorded depth and edge tick differences with bounded input and rejection of invalid histories. Existing CLI and v1 format unchanged. Tick differences are not elapsed nanoseconds or CPU time; missing edges cannot prove independence.

Coordinate collection and the shared candidate event ABI with [atto-runtime-observability.rs](https://github.com/atto-lang/atto-runtime-observability.rs/pull/1). These independent host reference tests do not certify runtime capture, eBPF, compiled guest execution or backend parity. Use exact-head source-local CI; no private-source export.

<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang execution and actor causality tracing CLI.

### Responsibilities

Represent execution events, messages and causal relationships.

### Command-line interface

Target launcher interface:

```bash
atto trace --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-tracer.rs |
| Language | Rust |
| Category | tracing |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, tracing |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
