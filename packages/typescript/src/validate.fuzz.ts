// Fuzz target (fuzz/run.mjs runs it with Jazzer.js; npm run fuzz).
// For any manifest and rule file, validatePlugin returns a list of problems and never throws,
// and every problem names a file and prints as one line.

import { resolve } from "node:path";
import { readFileSync } from "node:fs";
import { formatProblem, MANIFEST_FILE, validatePlugin } from "./validate.js";

const readSchema = (name: string): object => JSON.parse(readFileSync(resolve("../../schema", `${name}.schema.json`), "utf8")) as object;
const schemas = { manifest: readSchema("plugin-manifest"), ruleSet: readSchema("rule-set") };

/**
 * Tries one input. The text before the first NUL is the manifest; the rest is every other file the manifest points to.
 * Throws when a rule above breaks (that is what the fuzzer looks for).
 *
 * @param data - the input bytes
 * @example fuzz(Buffer.from('{"id":1}\0rules: []')) // → returns (validatePlugin reports a schema error)
 */
export function fuzz(data: Buffer): void {
  const text = data.toString("utf8");
  const cut = text.indexOf("\0");
  const manifest = cut === -1 ? text : text.slice(0, cut);
  const other = cut === -1 ? "" : text.slice(cut + 1);
  const folder = { name: "com.example.fuzz", inProject: false, read: (path: string) => (path === MANIFEST_FILE ? manifest : other) };
  for (const problem of validatePlugin(folder, schemas)) {
    if (problem.file === "" || /[\r\n]/.test(formatProblem(problem))) throw new Error(`bad problem: ${JSON.stringify(problem)}`);
  }
}
