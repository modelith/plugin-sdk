// 性能テスト（Vitest の bench。npm run bench）。速さでは失敗にしない（実行環境で揺れるため）。
// プラグインの作者とレジストリの CI が `modelith-plugin validate` で動かす検査（validatePlugin）を、ルールの数（10・100・1000）を変えて測る。
// あわせて、プラグインがホストのメッセージを受け取る道（connectToHost）の 1 通あたりの時間と、ID の確かめ（isValidPluginId）を測る。
// 入力は、ここで組み立てる合成のフォルダ（どれも検査に通る形）。
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, test } from "vitest";
import { connectToHost } from "./channel.js";
import { isValidPluginId } from "./index.js";
import { type PluginFolder, validatePlugin } from "./validate.js";

const root = join(import.meta.dirname, "../../..");
const readJson = (name: string): object => JSON.parse(readFileSync(join(root, "schema", `${name}.schema.json`), "utf8"));
const schemas = { manifest: readJson("plugin-manifest"), ruleSet: readJson("rule-set") };

const SIZES = [10, 100, 1000];

/**
 * `n` 個のルールを 1 つの rules.yaml に書いた、ルールのプラグインのフォルダを作る。
 *
 * @param n ルールの数
 * @returns 検査に通るフォルダ。例：n = 1 なら、ルール `rule-0` だけを持つ rules.yaml とマニフェスト
 */
function rulesFolder(n: number): PluginFolder {
  const rules = Array.from(
    { length: n },
    (_, i) => `  - id: rule-${i}
    severity: warning
    message: "Nothing satisfies {name}"
    match: { kind: requirement def, name: "^R${i}" }
    require: { incoming: satisfy, not: { outgoing: [derivation, flow] } }
`,
  ).join("");
  const files: Record<string, string> = {
    "modelith-plugin.json": JSON.stringify({
      id: "com.example.checks",
      name: "Checks",
      version: "0.1.0",
      apiVersion: "0",
      runtime: "rules",
      license: "MIT",
      contributes: { rules: ["rules.yaml"] },
    }),
    "rules.yaml": `rules:\n${rules}`,
  };
  return { name: "checks", inProject: false, read: (path) => files[path] };
}

for (const n of SIZES) {
  const folder = rulesFolder(n);
  describe(`rules: ${n}`, () => {
    test("validatePlugin", async ({ bench }) => {
      await bench(`validatePlugin ${n}`, () => {
        if (validatePlugin(folder, schemas).length > 0) throw new Error("the folder should pass");
      }).run();
    });
  });
}

describe("messages", () => {
  test("connectToHost: one message from the host", async ({ bench }) => {
    let deliver: (event: { data: unknown }) => void = () => {};
    let received = 0;
    const host = connectToHost({ postMessage: () => {}, addEventListener: (_, l) => (deliver = l), removeEventListener: () => {} });
    host.onMessage(() => received++);
    const message = { type: "didChange", version: 1, text: "", model: { elements: [], relations: [] } };
    await bench("connectToHost onMessage", () => deliver({ data: message })).run();
    if (received === 0) throw new Error("no message arrived");
  });

  test("isValidPluginId", async ({ bench }) => {
    // 取り込んだ名前を毎回引くと、Vitest のモジュールの仕組みの時間まで測ってしまうので、手元に置いてから呼ぶ
    const isValid = isValidPluginId;
    await bench("isValidPluginId", () => {
      if (!isValid("com.example.fmea-check")) throw new Error("should be valid");
    }).run();
  });
});
