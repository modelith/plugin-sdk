//! Any JSON text either fails to read as a contract type, or reads, writes and reads back to the same value.
//! It tries every top-level type that Modelith, plugins and the registry exchange.
#![no_main]

use std::fmt::Debug;

use libfuzzer_sys::fuzz_target;
use modelith_plugin_protocol::{
    EditProposal, EditRequest, HostMessage, PluginManifest, PluginMessage, ProblemReport,
    ProjectOutline, RegistryEntry, RegistryIndex, RuleSet, UsageReport,
};
use serde::{Serialize, de::DeserializeOwned};

/// Reads `text` as a `T`; if it reads, checks that writing it and reading it again gives the same value.
///
/// - `text`: the JSON text
///
/// Example: `round_trip::<PluginId>("\"a.b\"")` passes; `round_trip::<PluginId>("1")` does nothing.
fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(text: &str) {
    let Ok(value) = serde_json::from_str::<T>(text) else { return };
    let written = serde_json::to_string(&value).unwrap();
    let again: T = serde_json::from_str(&written).unwrap();
    assert_eq!(again, value, "{written}");
}

fuzz_target!(|text: &str| {
    round_trip::<PluginManifest>(text);
    round_trip::<RegistryEntry>(text);
    round_trip::<RegistryIndex>(text);
    round_trip::<RuleSet>(text);
    round_trip::<HostMessage>(text);
    round_trip::<PluginMessage>(text);
    round_trip::<UsageReport>(text);
    round_trip::<ProjectOutline>(text);
    round_trip::<ProblemReport>(text);
    round_trip::<EditRequest>(text);
    round_trip::<EditProposal>(text);
});
