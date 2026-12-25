// Checks that the browser demo gives the same result as the command line tool.
// Usage: cargo build && node tests/web_demo.mjs
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";

const wasm = readFileSync("docs/medisimp.wasm");
const { instance } = await WebAssembly.instantiate(wasm);
const engine = instance.exports;

// Runs the function from the page itself, so the page is tested too
const page = readFileSync("docs/index.html", "utf8");
const source = page.match(/function simplify\([\s\S]*?\n    }\n/)[0];
const simplify = new Function("engine", `${source}; return simplify;`)(engine);

// src/lib.rs holds every abbreviation and label, and the tests hold every pattern
const demo = readdirSync("demo").filter((f) => /^\d/.test(f)).map((f) => `demo/${f}`);
const files = [...demo, "sample_report.txt", "discharge_summary.txt", "src/lib.rs", "tests/redaction.rs"];
let failed = false;
for (const file of files) {
  for (const redact of [true, false]) {
    const args = redact ? [file] : [file, "--no-redact"];
    const expected = execFileSync("target/debug/medisimp", args, { encoding: "utf8" });
    const same = simplify(readFileSync(file, "utf8"), redact) === expected;
    console.log(`${same ? "ok  " : "FAIL"} ${args.join(" ")}`);
    failed ||= !same;
  }
}
if (failed) {
  console.error("The browser demo is out of date. Run ./build-web.sh and commit docs/medisimp.wasm");
  process.exit(1);
}
