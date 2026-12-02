# dart-syntax benchmark

Generated: 2026-12-02T19:00:06.073Z
Iterations per file: 300

## Per file

| File | Bytes | Lines | ok | diags | parseDart µs/parse | parseString µs/parse | speedup |
|------|------:|------:|:--:|------:|-------------------:|---------------------:|--------:|
| corpus/benchmark.dart | 2899 | 165 | true | 0 | 360.7 | 1175.0 | 3.3x |
| corpus/broken.dart | 51 | 6 | false | 1 | 7.0 | 669.1 | 95.9x |
| corpus/decls.dart | 422 | 32 | true | 0 | 42.5 | 731.9 | 17.2x |
| corpus/directives.dart | 154 | 7 | true | 0 | 8.8 | 469.2 | 53.1x |
| corpus/expr.dart | 294 | 17 | true | 0 | 33.3 | 602.2 | 18.1x |

## Summary (mean over 5 files)

| Engine | µs/parse |
|--------|--------:|
| parseDart (Rust + JSON) | 90.5 |
| parseString (SDK analyzer) | 729.5 |
| Speedup (parseString / parseDart) | 8.1x |

## Corpus + full pass

Run from repo root:

```bash
node scripts/generate-benchmark.mjs 300
node npm/dart-syntax/bench.mjs 300
```

Single file:

```bash
node scripts/generate-benchmark.mjs corpus/benchmark.dart 300
```
