# dart-syntax

<p align="center">
  <img src="docs/dart-syntax-hero.jpg" alt="dart-syntax — fast Rust Dart syntax parser for Node" width="720" />
</p>

Fast Dart **syntax-only** parsing for Node, backed by Rust ([napi-rs](https://napi.rs/)). One function returns a JSON AST and parse diagnostics. Span layout is checked against the Dart SDK's `parseString` on a fixed corpus.

This is **not** a semantic analyzer: no types, elements, resolution, or lints.

```js
import { parseDart } from "dart-syntax";

const { ok, tree, diagnostics } = parseDart(source);
```

## Quick summary

| | **dart-syntax (`parseDart`)** | **SDK `parseString`** | **Full analyzer** |
|--|--|--|--|
| Purpose | JSON syntax tree for tools/agents | Official parse + `CompilationUnit` | Types, elements, diagnostics, lints |
| Speed (paired benchmark) | ~238 µs/file (+ JSON) | ~1 934 µs/file (`parseString`) | Much slower (resolution) |
| Language coverage | Minimal subset | Current Dart grammar | Current Dart + semantics |
| Safe on arbitrary pub code | **No** — see blockers | Yes | Yes |
| Node without Dart VM | Yes (native addon) | No (needs `dart` + analyzer) | No |

---

## Detailed analysis

### 1. Problem and positioning

Most Dart tooling assumes `package:analyzer` or the analysis server. That stack is correct and complete, but for **Node-based agents** and **high-volume syntactic checks** you often only need:

- “Is this snippet syntactically valid?”
- “Where does this construct start/end?”
- “What is the shallow structure (class / method / import)?”

`dart-syntax` targets that niche: **parse once, return JSON**, without spinning up the analyzer workspace or building the full Dart AST in memory on the JS side.

It deliberately does **not** replace the analyzer for IDE features, refactors, or type-aware search.

### 2. Architecture

```text
  Node                          Rust (crates/syntax)
  ----                          --------------------
  parseDart(source)  ──napi──►  tokenize → parse → Node tree
        │                       serde_json → string
        └◄ JSON.parse ────────────┘
```

| Layer | Responsibility |
|-------|----------------|
| `crates/syntax/src/lex.rs` | Byte-scoped lexer, keywords, strings, numbers, comments skipped |
| `crates/syntax/src/parse.rs` | Recursive-descent parser, error recovery, span propagation |
| `crates/syntax/src/lib.rs` | `ParseOutput { ok, tree, diagnostics }`, JSON export |
| `npm/dart-syntax` | napi-rs `cdylib`, ESM loader, TypeScript declarations |
| `oracle/` | Dart CLI comparing spans to `parseString` (development only) |

**Crossing the boundary:** Each call allocates one tree in Rust, serializes to a single JSON string, then Node parses JSON. Cost is **O(nodes)** in both Rust and JS heap. There is no incremental reuse or file cache yet.

### 3. AST contract

Each node:

```json
{
  "kind": "ClassDeclaration",
  "start": 0,
  "end": 188,
  "text": null,
  "children": [ … ]
}
```

- **`start` / `end`**: UTF-8 byte offsets (matches analyzer on the oracle corpus for supported kinds).
- **`text`**: Present on `SimpleIdentifier`, literals, etc.
- **`ok`**: `false` if any parse diagnostic was recorded.
- **`diagnostics`**: `{ message, start, end }` — not analyzer error codes.
- **`Placeholder`**: Recovery stub when parsing cannot continue cleanly.

Node kind names aim to mirror analyzer `*Impl` names without the `Impl` suffix (e.g. `CompilationUnit`, `MethodInvocation`).

### 4. Language coverage

**Supported well enough for oracle tests** (`corpus/*.dart`):

- Directives: `library`, `import`, `export`, `part`, `part of` (with `show`/`hide`/prefix syntax as nodes)
- Declarations: class, mixin, enum, top-level and member functions, fields, getters (arrow body)
- Types: `NamedType`, type arguments, type parameters (basic)
- Statements: blocks, `if`/`else`, `return`, local `var`/`final`, expression statements
- Expressions: literals, identifiers, calls, `.` access, `await`, unary/binary operators, parentheses
- Clauses: `extends`, `with`, `implements`

**Explicitly out of scope today** (treat as **blockers** for `parseDart`):

| Category | Examples |
|----------|----------|
| Loops | `for`, `for-in`, `while`, `do`, `await for` |
| Assignment statements | `x = expr;`, `+=`, cascade-heavy statement positions |
| Patterns | `switch` patterns, record patterns, destructuring |
| Modern enum/class forms | `enum E with M implements I`, complex super-initializers |
| Many generated styles | Large `built_value` / `args` generated files |

The SDK **analyzer** accepts all of the above; this package does not.

### 5. Dart analyzer vs Rust parser (benchmark)

Head-to-head: SDK **`parseString`** (syntax only, `package:analyzer`) vs **`parseDart`** (Rust + JSON). Full semantic analysis is **not** included on either column—only parse time.

Source: [`corpus/dart-vs-rust.benchmark.md`](corpus/dart-vs-rust.benchmark.md) (generated 2026-12-02, **80 iterations** per file, Windows). Re-run: `node scripts/benchmark-dart-vs-rust.mjs 150`

#### Summary (10 files where both engines ran)

| Metric | Dart analyzer (`parseString`) | Rust parser (`parseDart` + JSON) | Speedup (Dart / Rust) |
|--------|------------------------------:|---------------------------------:|----------------------:|
| Mean µs/parse | **1933.5** | **238.0** | **8.1×** |

#### Corpus

| File | Bytes | Dart µs | Rust µs | Speedup |
|------|------:|--------:|--------:|--------:|
| `corpus/directives.dart` | 154 | 1038.6 | 9.1 | 114.7× |
| `corpus/broken.dart` | 51 | 1401.5 | 5.7 | 247.1× |
| `corpus/expr.dart` | 294 | 1371.2 | 27.4 | 50.0× |
| `corpus/decls.dart` | 422 | 1720.7 | 35.7 | 48.2× |
| `corpus/benchmark.dart` | 2899 | 3017.1 | 366.8 | 8.2× |

#### Git fixtures (paired rows)

| File | Tier | Dart µs | Rust µs | Speedup |
|------|------|--------:|--------:|--------:|
| `git-small-native_main.dart` | small | 983.1 | 5.2 | 187.9× |
| `git-small-ffi_hello.dart` | small | 1737.9 | 57.2 | 30.4× |
| `git-small-plain_enum.dart` | small | 944.0 | 5.5 | 171.6× |
| `git-medium-extension_fluid_api.dart` | medium | 2130.8 | 46.7 | 45.6× |
| `git-large-synthetic_repeat.dart` | large | 4990.6 | 1821.1 | 2.7× |

#### Analyzer-only (Rust skipped — unsupported syntax)

| File | Bytes | Dart µs only |
|------|------:|-------------:|
| `git-medium-enhanced_enums.dart` | 2145 | 2405.2 |
| `git-large-constraint_solver.dart` | 4160 | 3127.4 |
| `sdk-large-patterns_const.dart` | 16394 | 5463.6 |
| … | | See full table in `corpus/dart-vs-rust.benchmark.md` |

#### Demo project: `command_line_demo`

| | Dart (7 `.dart` files) | Rust (2 files: `formatter`, `util`) |
|--|--:|--:|
| µs per project pass | 16720.6 | 246.6 |
| µs per file (mean) | 2388.7 | 123.3 |
| Speedup (Dart / Rust) | — | **67.8×** |

**How to read these numbers:**

- **Small files:** `parseString` has higher fixed overhead; Rust+JSON often wins by **30–200×** on tiny sources (not typical for whole apps).
- **~12 KB synthetic (`git-large-synthetic_repeat.dart`):** Speedup drops to **~2.7×** as tree build + JSON dominate.
- **Mean ~8×** on paired files blends corpus + git safe samples.
- **Demo ~68×** compares a **full** Dart tree parse vs Rust on **two** safe files only—useful for agents that only need syntax on a subset, not apples-to-apples full-project parity.
- Dart numbers vary with machine load; treat as reproducible trends, not absolute truth.

Older corpus-only timings (300 iter) remain in `corpus/benchmark.report.json`.

### 6. Memory and blockers (root cause)

High memory use is **not** normal Dart analysis. It happens when **unsupported syntax meets aggressive error recovery**:

1. Parser enters a `while` loop over statements or declarations.
2. A construct it does not understand fails to advance the token index.
3. Recovery appends another child node (often `Placeholder`) and retries.
4. The loop can continue until the process allocates **gigabytes** of nodes.

This was observed on:

- SDK pattern tests (very large pattern/switch syntax)
- Samples with `for` / `for-in` (`constraint_solver`, `deploy_server`)
- Enhanced enums, super-parameters, `options.g.dart`, `await for` in the demo app

**Mitigation in this repo:** `benchmarks/manifest.json` flags `"parseDart": false` for dangerous files.

**Proper fixes (roadmap):**

1. **Fail-fast** — detect unsupported keywords and stop with one diagnostic (no tight loop).
2. **Recovery budget** — max N recovery steps per block/file.
3. **Implement features** — loops and assignment statements first (highest real-world impact).
4. **Optional:** arena + flat AST ids to cap structural duplication.

### 7. Correctness strategy

- **Oracle:** Rust span tests spawn `dart run oracle/bin/dump.dart` and compare preorder `(kind, start, end)` to `parseString` on `corpus/*.dart`.
- **Node:** `npm test` loads the native addon and re-checks spans + one structural smoke test.
- **Not guaranteed:** Semantic equivalence, every analyzer node kind, or error message parity.

If oracle and Rust disagree on a corpus file, **analyzer wins** unless the file documents an intentional subset gap.

### 8. Using this with AI agents

**Recommended flow:**

1. Call `parseDart(source)` on a snippet or file.
2. If `!ok`, map `diagnostics` to lines and suggest edits at `[start, end)`.
3. Walk `tree` for structure (imports, class names, method spans) without resolving symbols.
4. For full Dart grammar or types, **fall back** to `dart analyze` / analyzer — do not chain-only on `parseDart`.

**Safe inputs:** Generated snippets without loops/assignments, directive-heavy files, class skeletons, expression-heavy fragments in the supported subset.

**Unsafe inputs:** Whole packages, generated `.g.dart`, pattern-heavy tests, anything with `for` or `v = …` in a block.

### 9. When to use what

| Use case | Recommendation |
|----------|----------------|
| Agent syntax check on pasted class | `parseDart` if subset matches |
| CI syntax on entire Flutter app | SDK analyzer / `dart analyze` |
| Span-accurate refactor preview | Analyzer AST |
| npm tool, no Dart SDK installed | `parseDart` (after `npm run build`) on safe subset only |
| Compare parse speed in research | This repo’s `scripts/generate-benchmark.mjs` |

### 10. Repository map

| Path | Role |
|------|------|
| `crates/syntax` | Lexer, parser, JSON serialization |
| `npm/dart-syntax` | npm package `parseDart` |
| `corpus/` | Analyzer-oracle fixtures |
| `benchmarks/git-files` | Copied samples (small → large) |
| `benchmarks/projects/command_line_demo` | Demo app fixture |
| `benchmarks/manifest.json` | `parseDart` allow/deny per file |
| `benchmarks/sources/` | **Not in git** — clone via `sync-benchmark-samples.mjs` |
| `oracle/` | Dart CLI: dump `parseString` spans |

---

## Advantages

- **Speed on the supported subset** — Paired benchmark mean **~8.1×** faster than `parseString` (§5); up to **~200×** on tiny files.
- **Simple npm surface** — Single export: `{ ok, tree, diagnostics }`.
- **Agent-friendly** — Diagnostics + optional `Placeholder` for partial trees.
- **Oracle-tested spans** — Rust tests + Node tests against the analyzer on the corpus.
- **Rust core + Node binding** — Parser in `crates/syntax`; thin napi wrapper.
- **Reproducible benchmarks** — Local corpus, git copies, demo project scripts.

## Limitations

- **Syntax only** — No resolution, types, flow, lints (see §1).
- **Small language subset** — See §4; no patterns, loops, assignment statements, etc.
- **JSON AST** — Not `CompilationUnit` / analyzer visitors.
- **Native build** — `npm run build`; prebuilds not published yet.
- **Oracle requires SDK** — Sibling `../../sdk` for path-dep `package:analyzer` in `oracle/` and `scripts/`.

## Blockers (known)

| Blocker | Symptom | Example sources |
|--------|---------|-----------------|
| **`for` / `for-in` / `while`** | Runaway recovery, OOM | `constraint_solver`, `deploy_server` |
| **Assignment statements** | Stuck `Block` loop | `v = v + 1;` in a block |
| **Pattern / switch syntax** | OOM | SDK `tests/language/patterns/*.dart` |
| **Enhanced enums** | Hang | `enhanced_enums/complete_example.dart` |
| **Super-initializers** | Hang | `super_initalizer.dart` |
| **Generated argparse code** | Hang | `options.dart`, `options.g.dart` |
| **`await for`** | Unsupported | Demo `lib/github_activity.dart` |

**Mitigation:** Only parse files with `"parseDart": true` in `benchmarks/manifest.json`. See §6.

---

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

**Dart analyzer vs Rust parser** (side-by-side `parseString` vs `parseDart`):

```bash
node scripts/benchmark-dart-vs-rust.mjs 150
# → corpus/dart-vs-rust.benchmark.md + .json
```

Full multi-source report:

```bash
node scripts/sync-benchmark-samples.mjs
node scripts/generate-benchmark.mjs 200
```

## License

BSD-3-Clause (see [LICENSE](LICENSE)).