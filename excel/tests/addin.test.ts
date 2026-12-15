import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { FUNCTION_MAP } from "../src/register.ts";

const tool = new URL("../tools/addin.mjs", import.meta.url).pathname;
const manifest = new URL("../manifest.xml", import.meta.url).pathname;
const generated = new URL("../generated/functions.json", import.meta.url).pathname;

function run(...args: string[]): { status: number | null; stderr: string } {
  const r = spawnSync("node", [tool, ...args], { encoding: "utf8" });
  return { status: r.status, stderr: r.stderr };
}

function sample(text: string): string {
  return [
    "/**",
    " * Doubles a number.",
    " * @customfunction",
    ` * @param {number} x ${text}`,
    " * @returns {number} the double",
    " */",
    "export function twice(x: number): number {",
    "  return 2 * x;",
    "}",
    "",
  ].join("\n");
}

await test("a changed @param makes --check fail and names the function", (): void => {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  mkdirSync(join(dir, "src"));
  const src = join(dir, "src");
  const out = join(dir, "functions.json");
  writeFileSync(join(src, "a.ts"), sample("the input"));
  assert.equal(run("functions-json", "--src", src, "--out", out).status, 0);
  assert.equal(run("functions-json", "--check", "--src", src, "--out", out).status, 0);
  writeFileSync(join(src, "a.ts"), sample("another text"));
  const r = run("functions-json", "--check", "--src", src, "--out", out);
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /TWICE/);
});

await test("a @param without text fails and names the function", (): void => {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  writeFileSync(join(dir, "a.ts"), sample(""));
  const r = run("functions-json", "--src", dir, "--out", join(dir, "o.json"));
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /twice/);
});

await test("the manifest passes; a wrong namespace, resource or version fails", (): void => {
  assert.equal(run("check-manifest").status, 0);
  const text = readFileSync(manifest, "utf8");
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  const bad = (name: string, from: string, to: string): number | null => {
    writeFileSync(join(dir, name), text.replace(from, to));
    return run("check-manifest", "--file", join(dir, name)).status;
  };
  assert.notEqual(bad("ns.xml", 'DefaultValue="ROOTS"', 'DefaultValue="OTHER"'), 0);
  assert.notEqual(bad("res.xml", "excel/src/register.js", "excel/src/missing.js"), 0);
  assert.notEqual(bad("ver.xml", "0.1.0.0", "0.2.0.0"), 0);
});

await test("the map of register.ts holds every id of functions.json and no other", (): void => {
  const parsed = JSON.parse(readFileSync(generated, "utf8")) as { functions: { id: string }[] };
  assert.deepEqual(Object.keys(FUNCTION_MAP).sort(), parsed.functions.map((f) => f.id).sort());
});
