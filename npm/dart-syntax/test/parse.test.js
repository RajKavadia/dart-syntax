import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { parseDart } from "../index.js";

const corpus = join(dirname(fileURLToPath(import.meta.url)), "../../../corpus");

test("parseDart returns a compilation unit for decls.dart", () => {
  const source = readFileSync(join(corpus, "decls.dart"), "utf8");
  const parsed = parseDart(source);
  assert.equal(parsed.ok, true);
  assert.equal(parsed.diagnostics.length, 0);
  assert.equal(parsed.tree.kind, "CompilationUnit");
  assert.equal(parsed.tree.children[0].kind, "ClassDeclaration");
  assert.equal(parsed.tree.children[0].text, undefined);
  const greeter = parsed.tree.children[0].children[0];
  assert.equal(greeter.kind, "NameWithTypeParameters");
  assert.ok(parsed.tree.end > parsed.tree.start);
});

test("parseDart recovers from a broken parameter list", () => {
  const source = readFileSync(join(corpus, "broken.dart"), "utf8");
  const parsed = parseDart(source);
  assert.equal(parsed.ok, false);
  assert.ok(parsed.diagnostics.length > 0);
  assert.ok(JSON.stringify(parsed.tree).includes('"kind":"Placeholder"'));
});
