/**
 * Dart SDK analyzer (parseString) vs Rust dart-syntax (parseDart).
 *
 * Usage: node scripts/benchmark-dart-vs-rust.mjs [iterations]
 */
import {
  existsSync,
  readdirSync,
  readFileSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseDart } from "../npm/dart-syntax/index.js";

const repo = join(dirname(fileURLToPath(import.meta.url)), "..");
const iterations = Number(process.argv[2] ?? 150);
const manifest = JSON.parse(
  readFileSync(join(repo, "benchmarks/manifest.json"), "utf8"),
);

const DART_LABEL = "Dart analyzer (parseString)";
const RUST_LABEL = "Rust parser (parseDart + JSON)";

function rel(path) {
  return path.replaceAll("\\", "/").replace(`${repo.replaceAll("\\", "/")}/`, "");
}

function benchParseStringFile(dartPath, n) {
  const run = spawnSync(
    "dart",
    ["run", "bench_file.dart", dartPath, String(n)],
    { encoding: "utf8", cwd: join(repo, "scripts") },
  );
  if (run.status !== 0) {
    return { error: run.stderr.trim() || "parseString failed" };
  }
  const match = run.stdout.match(/parseString ([\d.]+) us\/parse/);
  return match ? { us: Number(match[1]) } : { error: "unexpected output" };
}

function benchParseStringProject(dirPath, n) {
  const run = spawnSync(
    "dart",
    ["run", "bench_project.dart", dirPath, String(n)],
    { encoding: "utf8", cwd: join(repo, "scripts") },
  );
  if (run.status !== 0) {
    return { error: run.stderr.trim() || "project bench failed" };
  }
  const match = run.stdout.match(
    /parseString_project ([\d.]+) us\/pass ([\d.]+) us\/file/,
  );
  if (!match) {
    return { error: "unexpected project output" };
  }
  return {
    usPerPass: Number(match[1]),
    usPerFile: Number(match[2]),
  };
}

function measurePair(dartPath, runRust, meta = {}) {
  const source = readFileSync(dartPath, "utf8");
  const bytes = Buffer.byteLength(source, "utf8");
  const dart = benchParseStringFile(dartPath, iterations);

  let rustUs = null;
  let rustOk = null;
  let rustDiags = null;
  if (runRust) {
    const first = parseDart(source);
    rustOk = first.ok;
    rustDiags = first.diagnostics.length;
    const t0 = process.hrtime.bigint();
    for (let i = 0; i < iterations; i++) {
      parseDart(source);
    }
    rustUs = Number(process.hrtime.bigint() - t0) / 1000 / iterations;
  }

  const speedup =
    rustUs != null && dart.us != null ? dart.us / rustUs : null;

  return {
    file: rel(dartPath),
    bytes,
    ...meta,
    dartAnalyzerUs: dart.us ?? null,
    dartAnalyzerError: dart.error ?? null,
    rustParserUs: rustUs,
    rustParserOk: rustOk,
    rustParserDiags: rustDiags,
    rustEnabled: runRust,
    speedupParseStringOverRust: speedup,
  };
}

function walkDartFiles(rootDir, skipSuffixes = []) {
  const out = [];
  const walk = (dir) => {
    for (const name of readdirSync(dir)) {
      const full = join(dir, name);
      if (statSync(full).isDirectory()) {
        if (name === ".dart_tool" || name === "build") {
          continue;
        }
        walk(full);
        continue;
      }
      if (!name.endsWith(".dart")) {
        continue;
      }
      const normalized = rel(full);
      if (skipSuffixes.some((s) => normalized.endsWith(s.replaceAll("\\", "/")))) {
        continue;
      }
      out.push(full);
    }
  };
  walk(rootDir);
  return out.sort();
}

const corpusPaths = readdirSync(join(repo, "corpus"))
  .filter((n) => n.endsWith(".dart"))
  .sort()
  .map((n) => join(repo, "corpus", n));

const corpusRows = corpusPaths.map((p) =>
  measurePair(p, true, { group: "corpus" }),
);

const gitRows = manifest.gitFiles.map((entry) => {
  const path = join(repo, "benchmarks/git-files", entry.file);
  return measurePair(path, entry.parseDart !== false, {
    group: "git",
    name: entry.file,
    tier: entry.tier,
    repo: entry.repo,
    syntax: entry.syntax,
    rustNote: entry.parseDartNote ?? null,
  });
});

const paired = [...corpusRows, ...gitRows].filter((r) => r.rustEnabled);
const analyzerOnly = [...corpusRows, ...gitRows].filter((r) => !r.rustEnabled);

const mean = (arr, key) => {
  const vals = arr.map((r) => r[key]).filter((v) => v != null);
  return vals.length ? vals.reduce((a, b) => a + b, 0) / vals.length : null;
};

const summaryPaired = {
  files: paired.length,
  dartAnalyzerUsMean: mean(paired, "dartAnalyzerUs"),
  rustParserUsMean: mean(paired, "rustParserUs"),
  speedupMean:
    mean(paired, "dartAnalyzerUs") != null && mean(paired, "rustParserUs") != null
      ? mean(paired, "dartAnalyzerUs") / mean(paired, "rustParserUs")
      : null,
};

const project = manifest.projects[0];
const projectDir = join(repo, project.path);
let projectComparison = null;
if (existsSync(projectDir)) {
  const rustFiles = walkDartFiles(projectDir, project.parseDartSkip ?? []);
  const rustSources = rustFiles.map((p) => readFileSync(p, "utf8"));
  const rustBytes = rustSources.reduce(
    (n, s) => n + Buffer.byteLength(s, "utf8"),
    0,
  );
  let rustUsPerPass = null;
  if (rustFiles.length > 0) {
    const t0 = process.hrtime.bigint();
    for (let i = 0; i < iterations; i++) {
      for (const source of rustSources) {
        parseDart(source);
      }
    }
    rustUsPerPass = Number(process.hrtime.bigint() - t0) / 1000 / iterations;
  }
  const dartProj = benchParseStringProject(
    projectDir,
    Math.max(15, Math.floor(iterations / 5)),
  );
  projectComparison = {
    id: project.id,
    path: project.path,
    dartFilesTotal: walkDartFiles(projectDir, []).length,
    rustFilesParsed: rustFiles.length,
    rustBytes,
    dartAnalyzerUsPerPass: dartProj.usPerPass ?? null,
    dartAnalyzerUsPerFile: dartProj.usPerFile ?? null,
    rustParserUsPerPass: rustUsPerPass,
    rustParserUsPerFile:
      rustUsPerPass != null && rustFiles.length
        ? rustUsPerPass / rustFiles.length
        : null,
    speedup:
      rustUsPerPass != null && dartProj.usPerPass != null
        ? dartProj.usPerPass / rustUsPerPass
        : null,
    rustSkipped: project.parseDartSkip,
  };
}

function fmt(v) {
  return v == null ? "—" : v.toFixed(1);
}

const md = `# Dart analyzer vs Rust parser

Generated: ${new Date().toISOString()}  
Iterations per file: ${iterations}

Compare **${DART_LABEL}** (SDK \`package:analyzer\`, syntax parse only) with **${RUST_LABEL}** (this repo).

> Full semantic analysis (types, elements, lints) exists only on the Dart side. Rust times include JSON serialization returned to Node.

## Summary (files where both engines ran)

| Metric | ${DART_LABEL} | ${RUST_LABEL} | Speedup (Dart / Rust) |
|--------|----------------:|--------------:|----------------------:|
| Mean µs/parse | ${fmt(summaryPaired.dartAnalyzerUsMean)} | ${fmt(summaryPaired.rustParserUsMean)} | ${summaryPaired.speedupMean != null ? `${summaryPaired.speedupMean.toFixed(1)}x` : "—"} |
| File count | ${summaryPaired.files} | ${summaryPaired.files} | — |

## Corpus

| File | Bytes | Dart µs | Rust µs | Speedup | Rust ok |
|------|------:|--------:|--------:|--------:|:--:|
${corpusRows
  .map(
    (r) =>
      `| ${r.file} | ${r.bytes} | ${fmt(r.dartAnalyzerUs)} | ${fmt(r.rustParserUs)} | ${r.speedupParseStringOverRust != null ? `${r.speedupParseStringOverRust.toFixed(1)}x` : "—"} | ${r.rustEnabled ? r.rustParserOk : "—"} |`,
  )
  .join("\n")}

## Git / SDK fixtures

| File | Tier | Dart µs | Rust µs | Speedup | Note |
|------|------|--------:|--------:|--------:|------|
${gitRows
  .map(
    (r) =>
      `| ${r.name ?? r.file} | ${r.tier ?? ""} | ${fmt(r.dartAnalyzerUs)} | ${fmt(r.rustParserUs)} | ${r.speedupParseStringOverRust != null ? `${r.speedupParseStringOverRust.toFixed(1)}x` : "—"} | ${r.rustNote ?? (r.rustEnabled ? "" : "Rust skipped")} |`,
  )
  .join("\n")}

## Analyzer-only fixtures (Rust not run — unsupported syntax)

| File | Bytes | Dart µs |
|------|------:|--------:|
${analyzerOnly
  .map((r) => `| ${r.name ?? r.file} | ${r.bytes} | ${fmt(r.dartAnalyzerUs)} |`)
  .join("\n")}

${
  projectComparison
    ? `## Demo project: ${projectComparison.id}

| | Dart (full tree, all .dart files) | Rust (subset: ${projectComparison.rustFilesParsed} files) |
|--|--:|--:|
| µs per project pass | ${fmt(projectComparison.dartAnalyzerUsPerPass)} | ${fmt(projectComparison.rustParserUsPerPass)} |
| µs per file (mean) | ${fmt(projectComparison.dartAnalyzerUsPerFile)} | ${fmt(projectComparison.rustParserUsPerFile)} |
| Speedup (Dart / Rust) | — | **${projectComparison.speedup != null ? `${projectComparison.speedup.toFixed(1)}x` : "—"}** |

Rust skips: ${projectComparison.rustSkipped.join(", ")}
`
    : ""
}

Regenerate: \`node scripts/benchmark-dart-vs-rust.mjs ${iterations}\`
`;

const jsonPath = join(repo, "corpus/dart-vs-rust.benchmark.json");
const mdPath = join(repo, "corpus/dart-vs-rust.benchmark.md");

writeFileSync(
  jsonPath,
  JSON.stringify(
    {
      generated: new Date().toISOString(),
      iterations,
      labels: { dart: DART_LABEL, rust: RUST_LABEL },
      summaryPaired,
      corpus: corpusRows,
      gitFiles: gitRows,
      analyzerOnly,
      project: projectComparison,
    },
    null,
    2,
  ),
  "utf8",
);
writeFileSync(mdPath, md, "utf8");
console.log(md);
console.log(`\nWrote ${mdPath}`);
console.log(`Wrote ${jsonPath}`);