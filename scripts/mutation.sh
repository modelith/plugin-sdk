#!/usr/bin/env bash
# ミューテーションテストを動かす（CONTRIBUTING.md の「Measuring test quality」）。
# コードを少しずつ壊し（比較の向きを変える・値を変える・関数を空にするなど）、テストがそれに気づくかを数える。
#   scripts/mutation.sh rust   Rust（cargo-mutants）
#   scripts/mutation.sh ts     TypeScript（Stryker と Vitest）
#
# 時間がかかるので check.sh には入れず、手元と、週に 1 回の Quality ワークフロー（.github/workflows/quality.yml）で動かす。
# テストが気づかなかった変更（生き残り）があっても失敗にしない（割合の基準はまだ決めていない）。動かせなかったときだけ失敗にする。
#
# 注意: TypeScript は、ファイルをその場で書き換えて試し、終わったら元に戻す（Stryker の inPlace。テストが ../../schema を読むため）。
# 途中で止めたら git の差分を確かめる。
#
# 結果（どれもコミットしない）:
#   mutants.out/（生き残りは missed.txt）                       Rust
#   packages/typescript/reports/mutation/index.html            TypeScript
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

case ${1:-} in
  rust)
    command -v cargo-mutants >/dev/null || { echo "ERROR: cargo-mutants が必要です（cargo install --locked cargo-mutants）" >&2; exit 1; }
    status=0
    cargo mutants || status=$?
    # cargo-mutants の終了コード: 0 すべて殺せた、2 生き残りがある、3 時間切れがある。それ以外は動かせなかった
    case $status in
      0 | 2 | 3) ;;
      *) exit "$status" ;;
    esac
    ;;
  ts)
    npm run --prefix packages/typescript -s mutation
    ;;
  *)
    echo "使い方: scripts/mutation.sh rust | ts" >&2
    exit 1
    ;;
esac
