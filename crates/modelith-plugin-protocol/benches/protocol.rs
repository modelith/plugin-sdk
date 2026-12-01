//! 契約の型を読み書きする速さを測る性能テスト（criterion）。`cargo bench -p modelith-plugin-protocol` で動かす。
//!
//! 本体とレジストリが大きくなるにつれて読む量が増えるものを、大きさを変えて測る。
//! - レジストリの索引（`RegistryIndex`）：本体がプラグインの一覧を開くたびに読む。登録の数だけ大きくなる
//! - ルールの集まり（`RuleSet`）：本体がモデルを検査するたびに読む。ルールの数だけ大きくなる
//! - 利用の記録（`UsageReport`）：集計のサーバが届いた記録を 1 件ずつ読む。件数だけ時間がかかる
//! - プラグインの ID（`PluginId`）：上のすべての読み込みで確かめる
//!
//! 入力は `examples/` のサンプルを決まった数だけ複製して作る。測った結果は `target/criterion/` に残る。
//! CI では週に 1 回動かして結果を成果物に残す（.github/workflows/quality.yml）。速さで失敗させることはしない（実行環境で揺れるため）。

// 入力の準備や測る操作が失敗したら、測る意味がないのでその場で止める（テストと同じ扱い）。
#![allow(clippy::expect_used)]

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use modelith_plugin_protocol::{PluginId, RegistryIndex, RuleSet, UsageReport};
use serde_json::Value;

/// 測る大きさ（索引の登録・ルール・記録の数）。
const SIZES: [usize; 3] = [10, 100, 1000];

/// `examples/` のサンプルを JSON の値として読む。
///
/// # 引数
///
/// - `name`：`examples/` の中のファイル名（例：`"rule-set.json"`）
///
/// # 戻り値
///
/// 読んだ値。読めないときはパニックする（ベンチの準備の失敗なので、測らずに止める）。
fn example(name: &str) -> Value {
    let path = format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// 配列 `items` の要素を順に繰り返して `n` 個にし、`rename` で i 番目を書き換える（ID を重ねないため）。
///
/// # 引数
///
/// - `items`：元の要素（空でないこと）
/// - `n`：作る数
/// - `rename`：i 番目の要素を書き換える関数
///
/// # 戻り値
///
/// `n` 個の要素。例：`items` が `[a, b]`、`n` が 3 なら `[a', b', a'']`。
fn repeat(items: &[Value], n: usize, rename: impl Fn(&mut Value, usize)) -> Vec<Value> {
    (0..n)
        .map(|i| {
            let mut item = items[i % items.len()].clone();
            rename(&mut item, i);
            item
        })
        .collect()
}

/// `n` 件のプラグインを登録した索引の JSON を作る。ID は `com.example.p<i>`。
///
/// # 引数
///
/// - `n`：登録の数
///
/// # 戻り値
///
/// `RegistryIndex` として読める JSON の文字列。
fn registry_index(n: usize) -> String {
    let index = example("registry-index.json");
    let plugins = repeat(index["plugins"].as_array().expect("plugins"), n, |p, i| {
        p["id"] = Value::from(format!("com.example.p{i}"));
    });
    serde_json::json!({ "plugins": plugins }).to_string()
}

/// `n` 個のルールを並べたルールの集まりの JSON を作る。ID は `rule-<i>`。
///
/// # 引数
///
/// - `n`：ルールの数
///
/// # 戻り値
///
/// `RuleSet` として読める JSON の文字列。
fn rule_set(n: usize) -> String {
    let set = example("rule-set.json");
    let rules = repeat(set["rules"].as_array().expect("rules"), n, |r, i| {
        r["id"] = Value::from(format!("rule-{i}"));
    });
    serde_json::json!({ "rules": rules }).to_string()
}

/// `n` 件の利用の記録を、1 件ずつの JSON の文字列にする（サーバには 1 件ずつ届く）。
///
/// # 引数
///
/// - `n`：記録の数
///
/// # 戻り値
///
/// それぞれ `UsageReport` として読める JSON の文字列の並び。
fn usage_reports(n: usize) -> Vec<String> {
    let reports = example("usage-reports.json");
    repeat(reports.as_array().expect("reports"), n, |_, _| {})
        .iter()
        .map(Value::to_string)
        .collect()
}

/// レジストリの索引を読む・書く速さを測る。
fn bench_registry_index(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_index");
    for n in SIZES {
        let text = registry_index(n);
        let index: RegistryIndex = serde_json::from_str(&text).expect("the index reads");
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(BenchmarkId::new("read", n), &text, |b, text| {
            b.iter(|| {
                serde_json::from_str::<RegistryIndex>(black_box(text)).expect("the index reads")
            });
        });
        group.bench_with_input(BenchmarkId::new("write", n), &index, |b, index| {
            b.iter(|| serde_json::to_string(black_box(index)).expect("the index writes"));
        });
    }
    group.finish();
}

/// ルールの集まりを読む速さを測る（正規表現・ID の確かめを含む）。
fn bench_rule_set(c: &mut Criterion) {
    let mut group = c.benchmark_group("rule_set");
    for n in SIZES {
        let text = rule_set(n);
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(BenchmarkId::new("read", n), &text, |b, text| {
            b.iter(|| serde_json::from_str::<RuleSet>(black_box(text)).expect("the rules read"));
        });
    }
    group.finish();
}

/// 利用の記録を 1 件ずつ読む速さを測る（`n` 件を読む時間）。
fn bench_usage_reports(c: &mut Criterion) {
    let mut group = c.benchmark_group("usage_report");
    for n in SIZES {
        let texts = usage_reports(n);
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(BenchmarkId::new("read_each", n), &texts, |b, texts| {
            b.iter(|| {
                for text in texts {
                    black_box(
                        serde_json::from_str::<UsageReport>(black_box(text))
                            .expect("the report reads"),
                    );
                }
            });
        });
    }
    group.finish();
}

/// プラグインの ID を確かめる速さを測る（正しい ID と、断る ID）。
fn bench_plugin_id(c: &mut Criterion) {
    let mut group = c.benchmark_group("plugin_id");
    group.bench_function("valid", |b| {
        b.iter(|| {
            PluginId::try_from(black_box("com.example.fmea-check").to_owned()).expect("valid")
        });
    });
    group.bench_function("invalid", |b| {
        b.iter(|| {
            PluginId::try_from(black_box("Com.Example..Check").to_owned()).expect_err("invalid")
        });
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_registry_index,
    bench_rule_set,
    bench_usage_reports,
    bench_plugin_id
);
criterion_main!(benches);
