//! 生成物が Rust の型と一致しているかを検証する。
//! `UPDATE_GENERATED=1` を付けて実行すると書き出す。

use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn generated_files_are_up_to_date() {
    // Arrange
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let update = std::env::var_os("UPDATE_GENERATED").is_some();
    let mut stale = Vec::new();
    // Act
    for (rel, content) in modelith_plugin_protocol::generate::files() {
        let path = root.join(rel);
        if update {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &content).unwrap();
        } else if std::fs::read_to_string(&path).ok().as_deref() != Some(content.as_str()) {
            stale.push(rel);
        }
    }
    // Assert
    assert!(
        stale.is_empty(),
        "stale generated files: {stale:?}\n\
         run: UPDATE_GENERATED=1 cargo test -p modelith-plugin-protocol --test generated"
    );
}

/// フォルダの中の、名前が `suffix` で終わるファイルを、リポジトリルートからの相対パスで並べる。
///
/// # 引数
///
/// - `root`：リポジトリルート
/// - `dir`：ルートからの相対パスのフォルダ（例：`"schema"`）
/// - `suffix`：ファイル名の終わり（例：`".schema.json"`）
///
/// # 戻り値
///
/// 例：`["schema/rule-set.schema.json", ...]`。フォルダが無ければ空。
fn files_in(root: &Path, dir: &str, suffix: &str) -> BTreeSet<String> {
    std::fs::read_dir(root.join(dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.ends_with(suffix))
        .map(|name| format!("{dir}/{name}"))
        .collect()
}

#[test]
fn every_generated_file_is_listed() {
    // 生成の一覧（generate::files）とフォルダの中身が同じであることを確かめる。上の検査は一覧にあるものしか見ないので、
    // 一覧から抜けたファイル（古いまま残る）や、一覧が空になったこと（何も確かめなくなる）には、ここで気づく。
    // Arrange
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut on_disk = files_in(&root, "schema", ".schema.json");
    on_disk.extend(files_in(&root, "packages/typescript/src/generated", ".ts"));
    // Act
    let listed: BTreeSet<String> = modelith_plugin_protocol::generate::files()
        .into_iter()
        .map(|(rel, _)| rel.to_owned())
        .collect();
    // Assert
    assert!(!listed.is_empty(), "generate::files() lists nothing");
    assert_eq!(
        listed, on_disk,
        "generate::files() and the generated folders differ"
    );
}
