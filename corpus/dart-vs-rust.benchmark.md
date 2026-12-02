# Dart analyzer vs Rust parser

Generated: 2026-12-02T19:28:56.538Z  
Iterations per file: 80

Compare **Dart analyzer (parseString)** (SDK `package:analyzer`, syntax parse only) with **Rust parser (parseDart + JSON)** (this repo).

> Full semantic analysis (types, elements, lints) exists only on the Dart side. Rust times include JSON serialization returned to Node.

## Summary (files where both engines ran)

| Metric | Dart analyzer (parseString) | Rust parser (parseDart + JSON) | Speedup (Dart / Rust) |
|--------|----------------:|--------------:|----------------------:|
| Mean µs/parse | 1933.5 | 238.0 | 8.1x |
| File count | 10 | 10 | — |

## Corpus

| File | Bytes | Dart µs | Rust µs | Speedup | Rust ok |
|------|------:|--------:|--------:|--------:|:--:|
| corpus/benchmark.dart | 2899 | 3017.1 | 366.8 | 8.2x | true |
| corpus/broken.dart | 51 | 1401.5 | 5.7 | 247.1x | false |
| corpus/decls.dart | 422 | 1720.7 | 35.7 | 48.2x | true |
| corpus/directives.dart | 154 | 1038.6 | 9.1 | 114.7x | true |
| corpus/expr.dart | 294 | 1371.2 | 27.4 | 50.0x | true |

## Git / SDK fixtures

| File | Tier | Dart µs | Rust µs | Speedup | Note |
|------|------|--------:|--------:|--------:|------|
| git-small-native_main.dart | small | 983.1 | 5.2 | 187.9x |  |
| git-small-ffi_hello.dart | small | 1737.9 | 57.2 | 30.4x |  |
| git-small-plain_enum.dart | small | 944.0 | 5.5 | 171.6x |  |
| git-medium-extension_fluid_api.dart | medium | 2130.8 | 46.7 | 45.6x |  |
| git-large-synthetic_repeat.dart | large | 4990.6 | 1821.1 | 2.7x |  |
| git-medium-enhanced_enums.dart | medium | 2405.2 | — | — | enum mixins / implements |
| git-medium-super_initializers.dart | medium | 2344.0 | — | — | super parameters subset |
| git-medium-ffi_structs.dart | medium | 2903.2 | — | — | native types subset |
| git-large-constraint_solver.dart | large | 3127.4 | — | — | for / for-in |
| git-large-deploy_server.dart | large | 4510.0 | — | — | for-loops |
| sdk-large-patterns_const.dart | large | 5463.6 | — | — | patterns |
| sdk-medium-patterns_relational.dart | medium | 3367.2 | — | — | patterns |

## Analyzer-only fixtures (Rust not run — unsupported syntax)

| File | Bytes | Dart µs |
|------|------:|--------:|
| git-medium-enhanced_enums.dart | 2145 | 2405.2 |
| git-medium-super_initializers.dart | 3274 | 2344.0 |
| git-medium-ffi_structs.dart | 4126 | 2903.2 |
| git-large-constraint_solver.dart | 4160 | 3127.4 |
| git-large-deploy_server.dart | 9536 | 4510.0 |
| sdk-large-patterns_const.dart | 16394 | 5463.6 |
| sdk-medium-patterns_relational.dart | 8792 | 3367.2 |

## Demo project: command_line_demo

| | Dart (full tree, all .dart files) | Rust (subset: 2 files) |
|--|--:|--:|
| µs per project pass | 16720.6 | 246.6 |
| µs per file (mean) | 2388.7 | 123.3 |
| Speedup (Dart / Rust) | — | **67.8x** |

Rust skips: lib/github_activity.dart, bin/github_activity.dart, lib/src/options.dart, lib/src/options.g.dart, test/github_stats_test.dart


Regenerate: `node scripts/benchmark-dart-vs-rust.mjs 80`
