#!/usr/bin/env bash
# テストのカバレッジ（テストが通ったコードの割合）を測る（CONTRIBUTING.md の「Measuring test quality」）。
#   scripts/coverage.sh
#
# テストを計測付きでもう一度動かすので check.sh には入れず、手元と、週に 1 回の Quality ワークフロー
# （.github/workflows/quality.yml）で動かす。割合で失敗にはしない（基準はまだ決めていない）。
#
# 結果（どれもコミットしない）:
#   target/llvm-cov/html/index.html                       Rust（crates/*）
#   packages/typescript/reports/coverage/index.html        TypeScript（Vitest）
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if ! command -v cargo-llvm-cov >/dev/null; then
  echo "ERROR: cargo-llvm-cov が必要です（rustup component add llvm-tools-preview && cargo install --locked cargo-llvm-cov）" >&2
  exit 1
fi

echo "==> Rust"
cargo llvm-cov clean --workspace
cargo llvm-cov --workspace --no-report --quiet
cargo llvm-cov report --html
cargo llvm-cov report --summary-only

echo "==> TypeScript"
npm run --prefix packages/typescript -s coverage
