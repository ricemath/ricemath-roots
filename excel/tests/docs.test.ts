import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { load } from "../../wasm/js/roots.js";
import type { Fn, Root } from "../../wasm/js/roots.d.ts";
import { call, engine, setEngine } from "../src/engine.ts";

const doc = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const generated = new URL("../generated/functions.json", import.meta.url);

function block(after: string, lang: string): string {
  const start = doc.indexOf(after);
  assert.notEqual(start, -1, `marker not found: ${after}`);
  const open = "```" + lang + "\n";
  const from = doc.indexOf(open, start);
  assert.notEqual(from, -1, `no ${lang} block after ${after}`);
  const body = from + open.length;
  return doc.slice(body, doc.indexOf("```", body));
}

await test("the output of example.ts equals the text block of the document", (): void => {
  const module = process.env.RICEMATH_ROOTS_WASM;
  assert.ok(module, "RICEMATH_ROOTS_WASM is not set");
  const r = spawnSync("node", ["--experimental-strip-types", exampleUrl.pathname, module], {
    encoding: "utf8",
  });
  assert.equal(r.status, 0, r.stderr);
  const got = r.stdout.split("\n");
  const want = block("<!-- expected output of excel/examples/example.ts -->", "text").split("\n");
  for (let i = 0; i < Math.max(got.length, want.length); i += 1) {
    assert.equal(got[i], want[i], `docs/excel.md output line ${String(i + 1)} differs`);
  }
});

await test("the ts block of the document equals the example source", (): void => {
  const source = readFileSync(exampleUrl, "utf8");
  assert.equal(block("The source:", "ts"), source);
});

await test("the document names every id of functions.json and has no TODO", (): void => {
  const parsed = JSON.parse(readFileSync(generated, "utf8")) as { functions: { id: string }[] };
  for (const f of parsed.functions) {
    assert.ok(doc.includes(f.id), `docs/excel.md does not name ${f.id}`);
  }
  assert.ok(!doc.includes("TODO"));
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(doc.includes(`\n## ${heading}\n`), `missing section ${heading}`);
  }
});

await test("the page has the user-page line, the footer and no internal text", (): void => {
  assert.ok(doc.includes("<!-- user-page -->"));
  assert.ok(doc.includes("**[justanyone.com](https://justanyone.com)** is the home page"));
  assert.ok(doc.startsWith("# "));
  const body = doc.slice(0, doc.indexOf("\n## Technical notes\n"));
  for (const banned of [
    "## Status",
    "## Why this route",
    "## Lint and tests",
    "PLAN.md",
    "dev-0",
    "mutants",
    "fixture",
    "route O",
    "route X",
    "names no overlap",
  ]) {
    assert.ok(!body.includes(banned), `banned text: ${banned}`);
  }
});

const fns = ["bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley"];
const fields = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"];

await test("each public function has its own section with the seven fields", (): void => {
  for (const name of fns) {
    const head = `\n### \`${name}\`\n`;
    const start = doc.indexOf(head);
    assert.notEqual(start, -1, `no section for ${name}`);
    const next = doc.indexOf("\n#", start + head.length);
    const section = doc.slice(start, next);
    for (const field of fields) {
      assert.ok(section.includes(`**${field}:**`), `${name}: missing ${field}`);
    }
    assert.ok(section.includes("| Name | Type | Unit | Meaning | Limits |"), `${name}: no table`);
    assert.ok(doc.includes(`](#${name})`), `${name}: not in the index`);
  }
});

await test("the example of each function shows the cell that the solver gives", async () => {
  const module = process.env.RICEMATH_ROOTS_WASM;
  assert.ok(module, "RICEMATH_ROOTS_WASM is not set");
  setEngine(await load(readFileSync(module)));
  const f64 = engine().f64;
  const square: Fn = (x) => x * x - 2;
  const slopes: Record<string, () => Root> = {
    bisect: () => f64.bisect(square, 0, 2),
    brent: () => f64.brent(square, 0, 2),
    toms748: () => f64.toms748(square, 0, 2),
    chandrupatla: () => f64.chandrupatla(square, 0, 2),
    itp: () => f64.itp(square, 0, 2),
    ridders: () => f64.ridders(square, 0, 2),
    newton: () => f64.newton((x) => [x * x - 2, 2 * x], 0, 2, 1),
    halley: () => f64.halley((x) => [x * x - 2, 2 * x, 2], 0, 2, 1),
  };
  for (const name of fns) {
    const args = name === "newton" || name === "halley" ? "0, 2, 1" : "0, 2";
    const run = slopes[name];
    assert.ok(run, `no solver for ${name}`);
    const cell = call(run).root.toPrecision(12);
    const fence = "```";
    const formula = `=ROOTS.${name.toUpperCase()}(${args})`;
    const shown = `${fence}text\n${formula}\n${fence}\n\nThe cell shows \`${cell}\`.`;
    assert.ok(doc.includes(shown), `${name}: the example in the document differs`);
  }
});
