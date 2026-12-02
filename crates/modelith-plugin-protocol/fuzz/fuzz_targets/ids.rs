//! For any string, the Rust check of a plugin ID and of a rule ID gives the same answer as the
//! regular expression handed to TypeScript and JSON Schema (`PLUGIN_ID_PATTERN`, `RULE_ID_PATTERN`).
//! An accepted ID also reads back from JSON unchanged.
#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use modelith_plugin_protocol::{PLUGIN_ID_PATTERN, PluginId, RULE_ID_PATTERN, RuleId};
use regex_lite::Regex;

static PLUGIN_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(PLUGIN_ID_PATTERN).unwrap());
static RULE_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(RULE_ID_PATTERN).unwrap());

fuzz_target!(|s: &str| {
    let plugin = s.parse::<PluginId>();
    assert_eq!(plugin.is_ok(), PLUGIN_ID.is_match(s), "plugin id {s:?}");
    if let Ok(id) = plugin {
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(serde_json::from_str::<PluginId>(&json).unwrap(), id);
    }
    let rule = s.parse::<RuleId>();
    assert_eq!(rule.is_ok(), RULE_ID.is_match(s), "rule id {s:?}");
    if let Ok(id) = rule {
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(serde_json::from_str::<RuleId>(&json).unwrap(), id);
    }
});
