import { createRequire } from "node:module";
import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const here = dirname(fileURLToPath(import.meta.url));

function loadNative() {
  const packed = readdirSync(here).find((name) => name.endsWith(".node"));
  if (packed) {
    return require(join(here, packed));
  }
  const candidates = [
    join(here, "../../target/release/dart_syntax.node"),
    join(here, "../../target/debug/dart_syntax.node"),
  ];
  for (const path of candidates) {
    try {
      return require(path);
    } catch {
      // The next candidate may exist after `cargo build` or `napi build`.
    }
  }
  throw new Error(
    "dart-syntax native addon is not built. From npm/dart-syntax, run npm run build.",
  );
}

const native = loadNative();

/**
 * Parse Dart [source] into a syntax tree.
 * @param {string} source
 * @returns {{ ok: boolean, tree: object, diagnostics: object[] }}
 */
export function parseDart(source) {
  if (typeof source !== "string") {
    throw new TypeError("parseDart(source) expects a string");
  }
  return JSON.parse(native.parseDart(source));
}
