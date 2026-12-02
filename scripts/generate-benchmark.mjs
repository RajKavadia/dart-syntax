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
const iterations = Number(process.argv.find((a) => /^\d+$/.test(a)) ?? 200);
const manifest = JSON.parse(
  readFileSync(join(repo, "benchmarks/manifest.json"), "utf8"),
);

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
  const files = run.stdout.match(/(\d+) files/);
  const bytes = run.stdout.match(/(\d+) bytes/);
  if (!match) {
    return { error: "unexpected project output" };
  }
  return {
    usPerPass: Number(match[1]),
    usPerFile: Number(match[2]),
    files: files ? Number(files[1]) : null,
    bytes: bytes ? Number(bytes[1]) : null,
  };
}

function measureFile(dartPath, n, { runParseDart }) {
  const source = readFileSync(dartPath, "utf8");
  const bytes = Buffer.byteLength(source, "utf8");
  const lines = source.split(/\r?\n/).length;

  let parseDartUs = null;
  let parseDartNote = null;
  let ok = null;
  let diagnostics = null;

  if (runParseDart) {
    const parsed = parseDart(source);
    ok = parsed.ok;
    diagnostics = parsed.diagnostics.length;
    const started = process.hrtime.bigint();
    for (let i = 0; i < n; i++) {
      parseDart(source);
    }
    parseDartUs = Number(process.hrtime.bigint() - started) / 1000 / n;
  } else {
    parseDartNote = "skipped";
  }

  const parseString = benchParseStringFile(dartPath, n);
  const speedup =
    parseDartUs != null && parseString.us != null
      ? parseString.us / parseDartUs
      : null;

  return {
    file: rel(dartPath),
    bytes,
    lines,
    ok,
    diagnostics,
    parseDartUs,
    parseDartNote,
    parseStringUs: parseString.us ?? null,
    parseStringError: parseString.error ?? null,
    speedup,
  };
}

function walkDartFiles(rootDir, skipRel = []) {
  const out = [];
  const walk = (dir) => {
    for (const name of readdirSync(dir)) {
      const full = join(dir, name);
      const st = statSync(full);
      if (st.isDirectory()) {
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
      if (skipRel.some((s) => normalized.endsWith(s.replaceAll("\\", "/")))) {
        continue;
      }
      out.push(full);
    }
  };
  walk(rootDir);
  return out.sort();
}

function benchProject(project, n) {
  const dir = join(repo, project.path);
  if (!existsSync(dir)) {
    return { error: `missing ${project.path}` };
  }
  const allFiles = walkDartFiles(dir, []);
  const dartFiles = walkDartFiles(dir, project.parseDartSkip ?? []);
  const sources = dartFiles.map((p) => readFileSync(p, "utf8"));
  const bytes = sources.reduce((s, t) => s + Buffer.byteLength(t, "utf8"), 0);

  let parseDartUsPerPass = null;
  if (dartFiles.length > 0) {
    const started = process.hrtime.bigint();
    for (let i = 0; i < n; i++) {
      for (const source of sources) {
        parseDart(source);
      }
    }
    parseDartUsPerPass =
      Number(process.hrtime.bigint() - started) / 1000 / n;
  }

  const analyzer = benchParseStringProject(dir, Math.max(20, Math.floor(n / 4)));
  const speedup =
    parseDartUsPerPass != null && analyzer.usPerPass != null
      ? analyzer.usPerPass / parseDartUsPerPass
      : null;

  return {
    id: project.id,
    path: project.path,
    repo: project.repo,
    origin: project.origin,
    totalFiles: allFiles.length,
    parseDartFiles: dartFiles.length,
    skippedForParseDart: project.parseDartSkip ?? [],
    bytes,
    parseDartUsPerPass,
    parseDartUsPerFile:
      parseDartUsPerPass != null && dartFiles.length
        ? parseDartUsPerPass / dartFiles.length
        : null,
    parseStringUsPerPass: analyzer.usPerPass ?? null,
    parseStringUsPerFile: analyzer.usPerFile ?? null,
    parseStringError: analyzer.error ?? null,
    speedup,
  };
}

const corpusFiles = readdirSync(join(repo, "corpus"))
  .filter((n) => n.endsWith(".dart"))
  .sort()
  .map((n) => join(repo, "corpus", n));

const corpusResults = corpusFiles.map((p) =>
  measureFile(p, iterations, { runParseDart: true }),
);

const gitResults = manifest.gitFiles.map((entry) => {
  const path = join(repo, "benchmarks/git-files", entry.file);
  const measured = measureFile(path, iterations, {
    runParseDart: entry.parseDart !== false,
  });
  return {
    name: entry.file,
    tier: entry.tier,
    repo: entry.repo,
    syntax: entry.syntax ?? "",
    parseDart: entry.parseDart !== false,
    parseDartNote: entry.parseDartNote ?? measured.parseDartNote,
    ...measured,
  };
});

const projectResults = manifest.projects.map((p) => benchProject(p, iterations));

function fmtUs(v) {
  return v == null ? "—" : v.toFixed(1);
}

function fmtSpeed(v) {
  return v == null ? "—" : `${v.toFixed(1)}x`;
}

function tableRow(cells) {
  return `| ${cells.join(" | ")} |`;
}

const report = `# dart-syntax benchmark (multi-source)

Generated: ${new Date().toISOString()}
Iterations (per-file): ${iterations}

Sources: [dart-lang/samples](https://github.com/dart-lang/samples), local corpus, Dart SDK pattern tests (analyzer only).

Refresh git copies: \`node scripts/sync-benchmark-samples.mjs\`

## Local corpus

${tableRow(["File", "Bytes", "Lines", "ok", "diags", "parseDart µs", "parseString µs", "speedup"])}
${tableRow(["---", "---:", "---:", ":--:", "---:", "---:", "---:", "---:"])}
${corpusResults
  .map((r) =>
    tableRow([
      r.file,
      String(r.bytes),
      String(r.lines),
      String(r.ok),
      String(r.diagnostics),
      fmtUs(r.parseDartUs),
      fmtUs(r.parseStringUs),
      fmtSpeed(r.speedup),
    ]),
  )
  .join("\n")}

## Git / SDK files (by size)

${tableRow(["File", "Tier", "Repo", "Syntax", "parseDart", "parseString µs", "speedup", "note"])}
${tableRow(["---", "---", "---", "---", "---:", "---:", "---:", "---"])}
${gitResults
  .map((r) =>
    tableRow([
      `benchmarks/git-files/${r.name}`,
      r.tier,
      r.repo,
      r.syntax,
      r.parseDart ? fmtUs(r.parseDartUs) : "—",
      fmtUs(r.parseStringUs),
      r.parseDart ? fmtSpeed(r.speedup) : "—",
      r.parseDartNote ?? "",
    ]),
  )
  .join("\n")}

## Demo project: command_line ([dart-lang/samples/command_line](https://github.com/dart-lang/samples/tree/main/command_line))

${projectResults
  .map(
    (p) => `### ${p.id}

- Path: \`${p.path}\`
- Files (total / parsed by dart-syntax): ${p.totalFiles} / ${p.parseDartFiles}
- Bytes parsed by dart-syntax: ${p.bytes}
- Skipped for parseDart: ${p.skippedForParseDart.join(", ") || "none"}

| Metric | parseDart | parseString |
|--------|----------:|--------------:|
| µs per full project pass | ${fmtUs(p.parseDartUsPerPass)} | ${fmtUs(p.parseStringUsPerPass)} |
| µs per file (mean) | ${fmtUs(p.parseDartUsPerFile)} | ${fmtUs(p.parseStringUsPerFile)} |
| Speedup (parseString / parseDart) | — | ${fmtSpeed(p.speedup)} |
`,
  )
  .join("\n")}
`;

const jsonPath = join(repo, "corpus/benchmark.report.json");
const mdPath = join(repo, "corpus/benchmark.report.md");

writeFileSync(
  jsonPath,
  JSON.stringify(
    {
      generated: new Date().toISOString(),
      iterations,
      corpus: corpusResults,
      gitFiles: gitResults,
      projects: projectResults,
    },
    null,
    2,
  ),
  "utf8",
);
writeFileSync(mdPath, report, "utf8");

console.log(report);
console.log(`\nWrote ${mdPath}`);
console.log(`Wrote ${jsonPath}`);