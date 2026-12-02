import { readFileSync, readdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseDart } from "./index.js";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../..");
const corpus = join(repo, "corpus");
const iterations = Number(process.argv[2] ?? 200);
const sources = readdirSync(corpus)
  .filter((name) => name.endsWith(".dart"))
  .map((name) => readFileSync(join(corpus, name), "utf8"));

const started = process.hrtime.bigint();
for (let i = 0; i < iterations; i++) {
  for (const source of sources) {
    parseDart(source);
  }
}
const elapsedUs = Number(process.hrtime.bigint() - started) / 1000;
const perFile = elapsedUs / iterations / sources.length;
console.log(
  `parseDart ${perFile.toFixed(1)} us/file (${iterations} passes, ${sources.length} files, includes JSON)`,
);

const analyzer = spawnSync(
  "dart",
  ["run", "bin/bench.dart", String(iterations)],
  { cwd: join(repo, "oracle"), encoding: "utf8" },
);
if (analyzer.status !== 0) {
  console.error(analyzer.stderr);
  process.exit(analyzer.status ?? 1);
}
process.stdout.write(analyzer.stdout);
