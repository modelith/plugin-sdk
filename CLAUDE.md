# plugin-sdk — エージェント向け作業ガイド

Modelith とプラグインの**契約**（マニフェスト・レジストリ索引・`TextEdit` などの型、JSON Schema）を定義する MIT のリポジトリ。
本体（[modelith/modelith](https://github.com/modelith/modelith)、AGPL）・プラグイン作者・`plugin-registry` の CI がここに依存する。
設計の背景は本体の ADR-0004（プラグイン構成）と ADR-0006（ライセンス）。

## 単一の定義元

```
crates/modelith-plugin-protocol/src/*.rs   ← 唯一の定義元（Rust の型）
        │ UPDATE_GENERATED=1 cargo test -p modelith-plugin-protocol --test generated
        ├─▶ schema/*.schema.json                     （生成物）
        └─▶ packages/typescript/src/generated/*.ts   （生成物）
examples/*.json  ← Rust（serde）と TS（JSON Schema）の両方で検証する共通サンプル
```

- 生成物は手で編集しない（古いと結合テストが失敗する）。型を変えたら再生成してコミットする。
- 型を変えたら `examples/` も更新し、新しいフィールドの使用例を入れる。
- ID パターンなど両言語で使う定数も Rust 側に置き、生成物として TS へ渡す。

## 原則（スキル）

コード・スクリプト・フック・テストを書く／変える／レビューするときは、必ず次のスキルに従う。いずれも**厳守**（本体の ADR-0008）。

| スキル | 内容 |
| --- | --- |
| [programming-principles](.claude/skills/programming-principles/SKILL.md) | SOLID、テスト可能なコード（判断と I/O の分離・依存の注入）、YAGNI、可読性 |
| [testing-principles](.claude/skills/testing-principles/SKILL.md) | ISTQB の 7 原則、単体 → 結合 → 統合、同値分割・境界値・正常系／異常系、AAA パターン |

スキルは「書くときの指針」であり、ハーネスで強制するのは fmt・clippy・ShellCheck・テストの成否だけ（本体の ADR-0008）。
同じ種類の違反が繰り返されたら、その時点で機械的な検査を足す。

## 互換性ルール（最重要）

- `API_VERSION`（= マニフェストの `apiVersion`）は plugin-sdk の MAJOR と一致させる。1.0.0 未満の間は `"0"` で、互換性を約束しない。
- バージョンの規則全体は [modelith のバージョン規則](https://github.com/modelith/modelith/blob/dev/docs/reference/versioning.md) に従う。
- 既存プラグインを壊す変更（必須フィールドの追加、フィールド・列挙値の削除や改名、意味の変更）は**破壊的変更**。
  コミットに `!` を付け、本体側に ADR を追加してから行う。
- 互換を保つ追加は、任意フィールド（`Option` / `#[serde(default)]`）として入れる。
- マニフェストは `deny_unknown_fields`。未知のフィールドを許す方向への変更も ADR で判断する。

## 完了の定義（Definition of Done）

1. `scripts/check.sh` がグリーン（静的検査 → 単体 → 結合 → 統合の順に実行し、失敗した段階で止まる。生成物の最新性も結合テストで検証）
2. 振る舞いの変更にはテストを追加・更新している
3. トピックブランチ上でコミットし、Conventional Commits 形式のメッセージを付けている

## ブランチとコミット

本体と同じ戦略（[branching-strategy.md](https://github.com/modelith/modelith/blob/dev/docs/development/branching-strategy.md)、ADR-0007）に従う。

- 作業ブランチは `dev` から作り、PR は `dev` に向ける（GitHub の既定ブランチは `dev`。PR 作成時も base を `dev` と明示する。向け先の誤りは CI の `scripts/check-pr-base.sh` が検出する）。`main` / `dev` へ直接 commit / push しない。ブランチ名は `<type>/<topic>`
- **トピック → `dev` は許可なしでマージしてよい。** 条件は CI（`check` / `conventions`）がグリーンで、未解決のレビューコメントがないこと。方式は Squash
- **`main` へのマージ（PR のマージ、auto-merge の有効化を含む）はメンテナの明示的な許可を得てから行う。**
  `dev` → `main` はマイルストーン（リリース）ごと、方式はマージコミット。許可は PR ごとに取り、過去の許可や他の PR への許可を流用しない
- ステージはパスを明示する（`git add -A` / `.` はフックでブロックされる）。`node_modules`・`target`・ビルド成果物はコミットしない
- コミット / PR タイトル: `<type>(<scope>): <summary>`。scope: `protocol` / `schema` / `ts` / `harness`
- リリースは `dev` → `main` のマージ後、`main` に `vMAJOR.MINOR.PATCH` タグを打つ。crate と npm パッケージのバージョンをそろえる

## コマンド

| 目的 | コマンド |
| --- | --- |
| フルチェック（完了前に必須） | `scripts/check.sh` |
| 高速チェック | `scripts/check.sh --fast` |
| 生成物の再生成 | `UPDATE_GENERATED=1 cargo test -p modelith-plugin-protocol --test generated` |
| TS のテスト | `npm test --prefix packages/typescript` |
| ハーネスのテスト | `tests/harness/node_modules/.bin/bats tests/harness/{unit,integration}` |
| カバレッジ・ミューテーションテスト・性能テスト・ファジング（時間がかかるので check.sh に入れない。週に 1 回 CI で動く） | `scripts/coverage.sh`、`scripts/mutation.sh rust\|ts`、`cargo bench -p modelith-plugin-protocol`、`npm run --prefix packages/typescript bench`、`scripts/fuzz.sh`（nightly と cargo-fuzz が要る）、`npm run --prefix packages/typescript fuzz`（CONTRIBUTING.md の「Measuring test quality」） |

## ハーネス（自動で動くもの）

構成: 判断は `scripts/lib/policy.sh`（純粋関数）、入出力は `scripts/lib/hook-io.sh`、リポジトリ固有の値は `scripts/harness.conf`。
`scripts/lib/`・フック・`check-pr-*.sh`・`check-forbidden-files.sh` は modelith と同じ内容を保つ（固有の値は書かない）。

| タイミング | フック | 役割 |
| --- | --- | --- |
| セッション開始 | `session-start.sh` | rustfmt/clippy・npm 依存・shellcheck を用意し、現在ブランチと作業ルールを通知 |
| Bash 実行前 | `guard-git.sh` | main / dev への push・その上での commit・force-push・一括ステージ・禁止ファイルのコミットをブロック |
| マージ操作前 | `guard-merge.sh` | dev 向けの Squash は許可、main 向けは毎回ユーザーの承認を求め、方式の誤りは拒否 |
| 停止前 | `verify-on-stop.sh` | 変更があれば `check.sh --fast` を実行し、失敗なら差し戻し |

フックにブロックされたら、回避策を探さず、メッセージに従って手順を正すこと。
エージェントが同じミスを繰り返したら、ハーネス側に再発防止策を追加する PR（`chore(harness): ...`）を作る。
