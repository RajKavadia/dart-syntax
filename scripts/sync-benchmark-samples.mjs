import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const repo = join(dirname(fileURLToPath(import.meta.url)), "..");
const manifest = JSON.parse(
  readFileSync(join(repo, "benchmarks/manifest.json"), "utf8"),
);
const samplesRoot = join(repo, "benchmarks/sources/dart-lang-samples");
const sdkRoot = join(repo, "..", "sdk");

if (!existsSync(samplesRoot)) {
  console.log("Cloning dart-lang/samples …");
  mkdirSync(join(repo, "benchmarks/sources"), { recursive: true });
  const clone = spawnSync(
    "git",
  [
    "clone",
    "--depth",
    "1",
    "https://github.com/dart-lang/samples.git",
    samplesRoot,
  ],
    { stdio: "inherit" },
  );
  if (clone.status !== 0) {
    process.exit(clone.status ?? 1);
  }
}

const copies = [
  ["native_app/bin/main.dart", "git-small-native_main.dart"],
  ["ffi/hello_world/hello.dart", "git-small-ffi_hello.dart"],
  ["extension_methods/example/fluid_api.dart", "git-medium-extension_fluid_api.dart"],
  ["enhanced_enums/lib/complete_example.dart", "git-medium-enhanced_enums.dart"],
  ["enhanced_enums/lib/plain.dart", "git-small-plain_enum.dart"],
  ["parameters/lib/super_initalizer.dart", "git-medium-super_initializers.dart"],
  ["ffi/structs/structs.dart", "git-medium-ffi_structs.dart"],
  ["package_constraint_solver/lib/constraint_solver.dart", "git-large-constraint_solver.dart"],
  ["tool/deploy_server.dart", "git-large-deploy_server.dart"],
];

const destDir = join(repo, "benchmarks/git-files");
mkdirSync(destDir, { recursive: true });
for (const [rel, name] of copies) {
  copyFileSync(join(samplesRoot, rel), join(destDir, name));
}

if (existsSync(sdkRoot)) {
  copyFileSync(
    join(sdkRoot, "tests/language/patterns/invalid_const_pattern_test.dart"),
    join(destDir, "sdk-large-patterns_const.dart"),
  );
  copyFileSync(
    join(
      sdkRoot,
      "tests/language/patterns/relational_pattern_expression_precedence_test.dart",
    ),
    join(destDir, "sdk-medium-patterns_relational.dart"),
  );
}

const synthetic = readFileSync(join(repo, "corpus/benchmark.dart"), "utf8");
writeFileSync(
  join(destDir, "git-large-synthetic_repeat.dart"),
  `${synthetic}\n\n${synthetic}\n\n${synthetic}\n\n${synthetic}`,
  "utf8",
);

const projectSrc = join(samplesRoot, "command_line");
const projectDst = join(repo, "benchmarks/projects/command_line_demo");
if (existsSync(projectSrc)) {
  spawnSync(
    "robocopy",
    [projectSrc, projectDst, "/E", "/XD", ".dart_tool", "build", "/NFL", "/NDL", "/NJH", "/NJS"],
    { stdio: "ignore", shell: true },
  );
}

console.log("Synced benchmarks/git-files and command_line_demo from git sources.");