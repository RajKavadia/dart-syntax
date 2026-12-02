import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { parseDart } from "../index.js";

const packageDir = dirname(fileURLToPath(import.meta.url));
const repo = join(packageDir, "../../..");
const corpus = join(repo, "corpus");
const files = ["directives.dart", "decls.dart", "expr.dart"];

function flatten(node, out = []) {
  out.push({ kind: node.kind, start: node.start, end: node.end });
  for (const child of node.children) {
    flatten(child, out);
  }
  return out;
}

function oracle(file) {
  const result = spawnSync(
    "dart",
    ["run", "bin/dump.dart", join(corpus, file)],
    { cwd: join(repo, "oracle"), encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stderr);
  return JSON.parse(result.stdout);
}

test("parseDart spans match parseString", () => {
  for (const file of files) {
    const source = readFileSync(join(corpus, file), "utf8");
    const parsed = parseDart(source);
    const ours = flatten(parsed.tree);
    const expected = oracle(file).nodes;
    assert.equal(ours.length, expected.length, file);
    for (let i = 0; i < ours.length; i++) {
      assert.deepEqual(
        ours[i],
        {
          kind: expected[i].kind,
          start: expected[i].start,
          end: expected[i].end,
        },
        `${file} node ${i}`,
      );
    }
  }
});
