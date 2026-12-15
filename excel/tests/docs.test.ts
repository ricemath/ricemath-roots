import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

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
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${heading}\n`), `missing section ${heading}`);
  }
});
