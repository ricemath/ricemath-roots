// Add-in tooling (standard library only): functions-json [--check], check-manifest, build <out>.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const excel = join(dirname(fileURLToPath(import.meta.url)), "..");
const repo = join(excel, "..");
const BASE_URL = "https://localhost:3000/";
// Files the build writes, relative to the build output (also the URL path below BASE_URL).
const BUILT = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/src/ricemath_roots_wasm.wasm",
  "excel/generated/functions.json",
];

function fail(message) {
  console.error(`addin: ${message}`);
  process.exit(1);
}

function option(args, name, fallback) {
  const at = args.indexOf(name);
  return at < 0 ? fallback : (args[at + 1] ?? fail(`${name} needs a value`));
}

function kind(type) {
  if (type.includes("string")) return "string";
  return type.includes("boolean") ? "boolean" : "number";
}

function shape(type) {
  return type.includes("[][]") ? "matrix" : "scalar";
}

function parseBlock(block, name) {
  const lines = block
    .replace(/^\/\*\*|\*\/$/g, "")
    .split("\n")
    .map((line) => line.replace(/^\s*\* ?/, "").trim());
  const tagAt = lines.findIndex((line) => line.startsWith("@"));
  const head = lines.slice(0, tagAt < 0 ? lines.length : tagAt);
  const description = head.filter(Boolean).join(" ");
  if (description === "") fail(`function ${name}: the block has no description`);
  const parameters = [];
  let result = { type: "number", dimensionality: "scalar" };
  let id = name.toUpperCase();
  let title = id;
  for (const line of lines) {
    const tag = /^@(\w+)\s*(.*)$/.exec(line);
    if (tag === null) continue;
    if (tag[1] === "customfunction") {
      const [first, second] = tag[2].split(/\s+/);
      id = first ? first.toUpperCase() : id;
      title = second ? second : id;
    } else if (tag[1] === "param") {
      const param = /^\{([^}]+)\}\s+(\w+)\s*-?\s*(.*)$/.exec(tag[2]);
      if (param === null || param[3] === "") fail(`function ${name}: a @param has no text`);
      parameters.push({
        name: param[2],
        description: param[3],
        type: kind(param[1]),
        dimensionality: shape(param[1]),
      });
    } else if (tag[1] === "returns") {
      const type = /^\{([^}]+)\}/.exec(tag[2])?.[1] ?? "number";
      result = { type: kind(type), dimensionality: shape(type) };
    }
  }
  return { id, name: title, description, parameters, result };
}

const BLOCK = /(\/\*\*(?:(?!\*\/)[\s\S])*?\*\/)\s*export\s+(?:async\s+)?function\s+(\w+)/g;

function functionsJson(srcDir) {
  const functions = [];
  const files = readdirSync(srcDir).sort();
  for (const file of files) {
    if (!file.endsWith(".ts")) continue;
    const text = readFileSync(join(srcDir, file), "utf8");
    for (const m of text.matchAll(BLOCK)) {
      if (m[1].includes("@customfunction")) functions.push(parseBlock(m[1], m[2]));
    }
  }
  return `${JSON.stringify({ functions }, null, 2)}\n`;
}

function runFunctionsJson(args) {
  const text = functionsJson(option(args, "--src", join(excel, "src")));
  const out = option(args, "--out", join(excel, "generated/functions.json"));
  if (args.includes("--check")) {
    const have = existsSync(out) ? readFileSync(out, "utf8").split("\n") : [];
    const want = text.split("\n");
    const line = want.findIndex((l, i) => l !== have[i]);
    if (line >= 0 || have.length !== want.length) {
      const at = Math.max(line, 0);
      const names = [...text.matchAll(/"id": "(\w+)"/g)].map((m) => m[1]).join(", ");
      fail(`${out} differs at line ${at + 1} (functions: ${names}); expected: ${want[at] ?? ""}`);
    }
    return;
  }
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, text);
}

function checkWellFormed(text) {
  const stack = [];
  const tags = text.replace(/<!--[\s\S]*?-->/g, "").matchAll(/<(\/?)([\w:.-]+)[^>]*?(\/?)>/g);
  for (const m of tags) {
    if (m[3] === "/") continue;
    if (m[1] === "") stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest is not well formed at </${m[2]}>`);
  }
  if (stack.length > 0 || !text.includes("<OfficeApp")) fail("manifest is not well formed");
}

function checkManifest(args) {
  const text = readFileSync(option(args, "--file", join(excel, "manifest.xml")), "utf8");
  checkWellFormed(text);
  const id = /<Id>([^<]*)<\/Id>/.exec(text)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    fail("Id is not a GUID");
  }
  if (!/<bt:String id="Functions\.Namespace" DefaultValue="ROOTS"\s*\/>/.test(text)) {
    fail("namespace is not ROOTS");
  }
  const pkg = JSON.parse(readFileSync(join(excel, "package.json"), "utf8"));
  const version = /<Version>([^<]*)<\/Version>/.exec(text)?.[1];
  if (version !== `${pkg.version}.0`) fail(`Version ${version} is not ${pkg.version}.0`);
  for (const m of text.matchAll(/<bt:Url id="[^"]*" DefaultValue="([^"]*)"/g)) {
    const url = m[1];
    if (!url.startsWith(BASE_URL) || !BUILT.includes(url.slice(BASE_URL.length))) {
      fail(`resource ${url} is not a file the build writes`);
    }
  }
}

function build(out) {
  const args = ["-p", join(excel, "tsconfig.json"), "--noEmit", "false", "--outDir", out];
  if (spawnSync("tsc", [...args, "--rootDir", repo], { stdio: "inherit" }).status !== 0) {
    fail("tsc failed");
  }
  const put = (from, to) => {
    mkdirSync(dirname(join(out, to)), { recursive: true });
    copyFileSync(from, join(out, to));
  };
  put(join(repo, "wasm/js/roots.js"), "wasm/js/roots.js");
  put(join(excel, "src/functions.html"), "excel/src/functions.html");
  put(join(excel, "manifest.xml"), "excel/manifest.xml");
  runFunctionsJson(["--out", join(out, "excel/generated/functions.json")]);
  const wasm = join(repo, "target/wasm/ricemath_roots_wasm.wasm");
  if (existsSync(wasm)) put(wasm, "excel/src/ricemath_roots_wasm.wasm");
  else console.log("addin: the wasm module is not built, so it is left out");
  for (const file of BUILT) {
    if (file.endsWith(".wasm") && !existsSync(wasm)) continue;
    if (!existsSync(join(out, file))) fail(`build did not write ${file}`);
  }
}

const [command, ...rest] = process.argv.slice(2);
if (command === "functions-json") runFunctionsJson(rest);
else if (command === "check-manifest") checkManifest(rest);
else if (command === "build") build(rest[0] ?? fail("build needs an output directory"));
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
