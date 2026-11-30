// プロパティベーステスト（fast-check）。どんな入力でも成り立つはずの性質を書き、入力は fast-check が作る。
// 破れる入力が見つかったら、fast-check がそれを小さく縮めて示す（失敗の表示に、もう一度試すための seed と path が出る）。
import { readFileSync } from "node:fs";
import { join } from "node:path";
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { isValidPluginId } from "./index.js";
import { isInsideFolder, looksLikeModule, MANIFEST_FILE, type PluginFolder, validatePlugin } from "./validate.js";

/** フォルダの中の名前として使える 1 つの区切り（`.` と `..` と空は除く）。 */
const segment = fc.stringMatching(/^[A-Za-z0-9_-][A-Za-z0-9._-]{0,7}$/).filter((s) => s !== "." && s !== "..");
const root = join(import.meta.dirname, "../../..");
const readJson = (name: string): object => JSON.parse(readFileSync(join(root, "schema", `${name}.schema.json`), "utf8"));
const schemas = { manifest: readJson("plugin-manifest"), ruleSet: readJson("rule-set") };

describe("isInsideFolder（プロパティ）", () => {
  it("フォルダの中の名前をつないだパスは、中にある", () => {
    fc.assert(
      fc.property(fc.array(segment, { minLength: 1, maxLength: 5 }), (parts) => {
        // Arrange
        const path = parts.join("/");
        // Act
        const inside = isInsideFolder(path);
        // Assert
        expect(inside).toBe(true);
      }),
    );
  });

  it("たどった深さより多く .. で戻るパスは、外に出る", () => {
    fc.assert(
      fc.property(fc.array(segment, { maxLength: 5 }), fc.integer({ min: 1, max: 3 }), (parts, extra) => {
        // Arrange
        const path = [...parts, ...Array<string>(parts.length + extra).fill("..")].join("/");
        // Act
        const inside = isInsideFolder(path);
        // Assert
        expect(inside).toBe(false);
      }),
    );
  });

  it("/ で始まるパスと \\ を含むパスは、外とみなす", () => {
    fc.assert(
      fc.property(fc.string(), fc.string(), (a, b) => {
        // Arrange
        const paths = [`/${a}`, `${a}\\${b}`];
        // Act
        const results = paths.map(isInsideFolder);
        // Assert
        expect(results).toEqual([false, false]);
      }),
    );
  });
});

describe("isValidPluginId（プロパティ）", () => {
  it("小文字で始まる区切りを 2 つ以上 . でつないだものだけを通す", () => {
    const label = fc.stringMatching(/^[a-z][a-z0-9-]{0,6}$/);
    fc.assert(
      fc.property(fc.array(label, { minLength: 2, maxLength: 4 }), fc.string(), (labels, junk) => {
        // Arrange
        const id = labels.join(".");
        // Act
        const results = [isValidPluginId(id), isValidPluginId(labels[0] ?? ""), isValidPluginId(`${id}${junk}`)];
        // Assert（後ろに付け足したものが、ID に使える文字だけのときは通ってよい）
        expect(results[0]).toBe(true);
        expect(results[1]).toBe(false);
        expect(results[2]).toBe(/^[a-z0-9-]*(\.[a-z][a-z0-9-]*)*$/.test(junk));
      }),
    );
  });
});

describe("validatePlugin（プロパティ）", () => {
  it("マニフェストが何であっても例外を投げず、問題の一覧を返す", () => {
    const manifest = fc.oneof(fc.string(), fc.json(), fc.jsonValue().map((v) => JSON.stringify({ id: "com.example.x", ...(typeof v === "object" && v !== null ? v : { v }) })));
    fc.assert(
      fc.property(manifest, (text) => {
        // Arrange
        const folder: PluginFolder = { name: "x", inProject: false, read: (path) => (path === MANIFEST_FILE ? text : undefined) };
        // Act
        const problems = validatePlugin(folder, schemas);
        // Assert
        expect(Array.isArray(problems)).toBe(true);
      }),
    );
  });
});

describe("looksLikeModule（プロパティ）", () => {
  it("行頭の import と export の文を見つけ、前に何があっても答えは変わらない", () => {
    fc.assert(
      fc.property(fc.stringMatching(/^[^\n]*$/), fc.constantFrom("import x from 'y';", "export const a = 1;", "import('y');"), (before, statement) => {
        // Arrange
        const code = `${before}\n${statement}`;
        // Act
        const found = looksLikeModule(code);
        // Assert
        expect(found).toBe(true);
      }),
    );
  });
});
