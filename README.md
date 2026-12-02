# dart-syntax

Fast Dart **syntax-only** parsing for Node, backed by Rust ([napi-rs](https://napi.rs/)). One function returns a JSON AST and parse diagnostics. Span layout is checked against the Dart SDK's `parseString` on a fixed corpus.

This is **not** a semantic analyzer: no types, elements, resolution, or lints.

```js
import { parseDart } from "dart-syntax";

const { ok, tree, diagnostics } = parseDart(source);
```

## Advantages

- **Speed on the supported subset** — In corpus benchmarks, `parseDart` is often **~10–20× faster** per file than SDK `parseString` (microseconds vs hundreds of microseconds on small files; see `corpus/benchmark.report.md`).
- **Simple npm surface** — Single export: `{ ok, tree, diagnostics }`. Spans are UTF-8 byte offsets; identifiers and literals include `text`.
- **Agent-friendly** — Syntax errors expose `diagnostics` with `message`, `start`, `end`; recovery can insert `Placeholder` nodes for partial trees.
- **Oracle-tested spans** — Integration tests compare preorder `kind`/`start`/`end` to `package:analyzer` on `corpus/*.dart` (requires a local Dart SDK checkout for the oracle).
- **Rust core + Node binding** — Parser lives in `crates/syntax`; `npm/dart-syntax` is a thin `dart:ffi`/`napi` wrapper with TypeScript types.
- **Reproducible benchmarks** — Scripts time Rust vs analyzer on local corpus, copied git samples, and a demo project (`benchmarks/`).

## Limitations

- **Syntax only** — No name resolution, types, flow analysis, constants, or linter rules.
- **Intentionally small language subset** — Directives, classes/mixins/enums, functions, fields, `if`/`return`, calls, binary/unary operators, literals, `await`, generics on types in the supported form. No patterns, `switch` expressions, records-as-syntax, extension types, augmentation, etc.
- **No `for` / `while` / `for-in` / `await for`** in the subset yet.
- **No assignment statements** — `v = expr;` is not parsed as a statement; use expression-only bodies for safe parsing.
- **No analyzer-compatible `CompilationUnit`** — Output is a plain JSON tree, not `package:analyzer` AST instances.
- **Native addon required** — Run `npm run build` in `npm/dart-syntax` (Rust toolchain + Node 18+). Prebuilt binaries are not published yet.
- **Oracle / benchmarks** — Full comparison scripts expect Dart SDK at `../../sdk` (sibling of this repo) for `package:analyzer` path deps in `oracle/` and `scripts/`.

## Blockers (known)

These are the main reasons some real-world files **must not** be parsed with `parseDart` today (benchmark manifest sets `parseDart: false`). Running `parseDart` on them can **hang** or **allocate gigabytes** due to error-recovery loops on unsupported syntax—not because Dart “needs that much memory.”

| Blocker | Symptom | Example sources |
|--------|---------|-----------------|
| **`for` / `for-in` / `while`** | Runaway block recovery, OOM | `dart-lang/samples` `constraint_solver`, `deploy_server` |
| **Assignment statements** | Token index stuck in `Block` | Any `v = v + 1;` inside a block |
| **Pattern / switch syntax** | OOM / extreme slowness | SDK `tests/language/patterns/*.dart` |
| **Enhanced enums** (`with` / `implements` on enum) | Hang | `enhanced_enums/complete_example.dart` |
| **Super-initializers / complex constructors** | Hang | `parameters/super_initalizer.dart` |
| **Generated / argparse-style code** | Hang | Demo `options.dart`, `options.g.dart` |
| **`await for`** | Unsupported async iteration | Demo `lib/github_activity.dart` |

**Mitigation today:** Use `parseDart` only on files marked `parseDart: true` in `benchmarks/manifest.json`. Use SDK `parseString` for full syntax coverage when benchmarking or validating.

**Engineering fix (future):** Fail-fast on unsupported constructs, cap recovery per block, then implement loops, assignments, and patterns incrementally.

## Quick start

```bash
# Rust parser tests (oracle calls `dart` from ./oracle)
cargo test -p syntax

# Node package
cd npm/dart-syntax
npm install
npm run build
npm test
```

## Benchmarks

```bash
# Sync samples from GitHub + SDK pattern fixtures (optional SDK sibling)
node scripts/sync-benchmark-samples.mjs

# Multi-source report → corpus/benchmark.report.md + .json
node scripts/generate-benchmark.mjs 200
```

## Layout

| Path | Role |
|------|------|
| `crates/syntax` | Lexer, parser, JSON serialization |
| `npm/dart-syntax` | npm package `parseDart` |
| `corpus/` | Analyzer-oracle fixtures |
| `benchmarks/git-files` | Small/medium/large samples from git |
| `benchmarks/projects/command_line_demo` | Demo app (from [dart-lang/samples/command_line](https://github.com/dart-lang/samples/tree/main/command_line)) |
| `oracle/` | Dart CLI: dump `parseString` spans |

## License

BSD-3-Clause (see [LICENSE](LICENSE)).