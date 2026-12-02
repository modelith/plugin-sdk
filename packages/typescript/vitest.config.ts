// テスト（単体・結合）とカバレッジ（npm run coverage。scripts/coverage.sh が使う）の設定。
import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    coverage: {
      provider: "v8",
      include: ["src/**/*.ts"],
      exclude: ["**/*.test.ts", "**/*.bench.ts", "**/*.fuzz.ts", "src/generated/**"],
      reporter: ["text-summary", "html", "json-summary"],
      reportsDirectory: "reports/coverage",
    },
  },
});
