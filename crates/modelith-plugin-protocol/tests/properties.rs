//! 契約の型の約束を、たくさんの入力で確かめるプロパティベーステスト（proptest）。
//!
//! - プラグイン ID：Rust の検査（`PluginId` の読み込み）と、TypeScript・JSON Schema に渡す正規表現 `PLUGIN_ID_PATTERN` が、
//!   どの文字列でも同じ答えを出す（両方の言語で同じ ID だけが通る）
//! - テキスト編集と診断：JSON に書いて読み戻すと元と同じになる（どんな文字列・位置でも）
//!
//! 破れる入力が見つかったら、proptest がそれを小さく縮めて示し、`tests/properties.proptest-regressions` に残す（コミットする）。

// テストの準備に失敗したら、その場で落とす
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modelith_plugin_protocol::{
    Diagnostic, DiagnosticSeverity, PLUGIN_ID_PATTERN, PluginId, Position, Range, TextEdit,
};
use proptest::prelude::*;
use regex_lite::Regex;

/// ID らしい文字列：ID に使う文字と、使えない文字（大文字・下線・空白・多バイト文字）を混ぜて並べる。
fn id_like() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop::sample::select(
            &[
                "a", "z", "m", "0", "9", "-", ".", ".", "A", "_", " ", "é", "x1", "co", "-a",
            ][..],
        ),
        0..12,
    )
    .prop_map(|parts| parts.concat())
}

/// 正しい形の ID（逆ドメイン形式。2〜4 つの区切り）。
fn valid_id() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9-]{0,6}(\\.[a-z][a-z0-9-]{0,6}){1,3}"
}

/// 位置（行と列）。
fn position() -> impl Strategy<Value = Position> {
    (any::<u32>(), any::<u32>()).prop_map(|(line, character)| Position { line, character })
}

/// 範囲。
fn range() -> impl Strategy<Value = Range> {
    (position(), position()).prop_map(|(start, end)| Range { start, end })
}

proptest! {
    #[test]
    fn plugin_id_check_agrees_with_the_pattern(s in prop_oneof![valid_id(), id_like(), any::<String>()]) {
        // Arrange
        let pattern = Regex::new(PLUGIN_ID_PATTERN).unwrap();
        // Act
        let parsed = s.parse::<PluginId>();
        // Assert
        prop_assert_eq!(parsed.is_ok(), pattern.is_match(&s), "{:?}", s);
    }

    #[test]
    fn plugin_id_survives_json(s in valid_id()) {
        // Arrange
        let id: PluginId = s.parse().unwrap();
        // Act
        let back: PluginId = serde_json::from_str(&serde_json::to_string(&id).unwrap()).unwrap();
        // Assert
        prop_assert_eq!(back.as_str(), s.as_str());
    }

    #[test]
    fn plugin_id_from_json_rejects_what_parse_rejects(s in prop_oneof![valid_id(), id_like()]) {
        // Arrange
        let json = serde_json::to_string(&s).unwrap();
        // Act
        let from_json = serde_json::from_str::<PluginId>(&json);
        // Assert
        prop_assert_eq!(from_json.is_ok(), s.parse::<PluginId>().is_ok());
    }

    #[test]
    fn text_edit_survives_json(range in range(), new_text in any::<String>()) {
        // Arrange
        let edit = TextEdit { range, new_text };
        // Act
        let back: TextEdit = serde_json::from_str(&serde_json::to_string(&edit).unwrap()).unwrap();
        // Assert
        prop_assert_eq!(back, edit);
    }

    #[test]
    fn diagnostic_survives_json(
        range in range(),
        severity in prop::sample::select(&[
            DiagnosticSeverity::Error,
            DiagnosticSeverity::Warning,
            DiagnosticSeverity::Information,
            DiagnosticSeverity::Hint,
        ][..]),
        message in any::<String>(),
        code in any::<Option<String>>(),
        source in any::<Option<String>>(),
    ) {
        // Arrange
        let d = Diagnostic { range, severity, message, code, source };
        // Act
        let back: Diagnostic = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        // Assert
        prop_assert_eq!(back, d);
    }
}
