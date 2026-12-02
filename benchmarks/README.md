# Benchmark inputs

## Git sources

1. Clone [dart-lang/samples](https://github.com/dart-lang/samples) (or run `node scripts/sync-benchmark-samples.mjs`).
2. Optional: sibling [Dart SDK](https://github.com/dart-lang/sdk) at `../../sdk` for pattern tests.

## Layout

- `git-files/` — single-file benchmarks (small / medium / large, mixed syntax).
- `projects/command_line_demo/` — demo app copied from samples `command_line`.
- `manifest.json` — tiers, repos, and which files `dart-syntax` can parse.

Some upstream files use `for`, patterns, or `await for`, which the minimal Rust parser does not support yet. Those rows are still timed with SDK `parseString` only.

## Run

```bash
node scripts/generate-benchmark.mjs 200
```

Output: `corpus/benchmark.report.md` and `corpus/benchmark.report.json`.