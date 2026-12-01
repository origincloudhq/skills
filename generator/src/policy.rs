//! What origincloudhq/mcp's `generator/tools.toml` says about methods that
//! the API definitions don't: the changes that can't be undone
//! (`[[one_way]]`), and the methods an agent isn't handed a tool for
//! (`[[no_tool]]`), and the methods whose output is secret material
//! (`[[sensitive]]`), each with its reason. That table is the one list of
//! one-way changes: the skills read it from the pinned commit of
//! origincloudhq/mcp rather than keeping a copy.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

/// The parts of `tools.toml` the skills use; its other tables are the MCP
/// tools' own business.
#[derive(Debug, Default, Deserialize)]
pub struct Policy {
    #[serde(default)]
    pub no_tool: Vec<NoTool>,
    #[serde(default)]
    pub one_way: Vec<OneWay>,
    #[serde(default)]
    pub sensitive: Vec<Sensitive>,
}

/// A method whose output is secret material, such as a secret's payload.
#[derive(Debug, Deserialize)]
pub struct Sensitive {
    pub service: String,
    pub method: String,
    pub why: String,
}

#[derive(Debug, Deserialize)]
pub struct NoTool {
    pub service: String,
    pub method: String,
    pub why: String,
}

#[derive(Debug, Deserialize)]
pub struct OneWay {
    pub service: String,
    pub method: String,
    /// A path from the request, such as `volume.size_gib`; none when the
    /// whole call can't be undone, such as `DestroySecretVersion`.
    pub field: Option<String>,
    /// What can't be undone.
    pub consequence: String,
}

impl Policy {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("reading {}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_mcp_table_and_ignores_the_rest() {
        let policy: Policy = toml::from_str(
            r#"
            [[exclude]]
            service = "pvs"
            method = "ImportVolume"
            field = "volume.source_snapshot"
            why = "y"

            [[sensitive]]
            service = "secretmanager"
            method = "AccessSecretVersion"
            why = "Returns the payload, decrypted."

            [[one_way]]
            service = "pvs"
            method = "UpdateVolume"
            field = "volume.size_gib"
            consequence = "A volume never shrinks back."

            [[one_way]]
            service = "secretmanager"
            method = "DestroySecretVersion"
            verb = "destroy"
            consequence = "Nothing can read the payload again."
            "#,
        )
        .unwrap();
        assert_eq!(policy.one_way.len(), 2);
        assert_eq!(policy.one_way[0].field.as_deref(), Some("volume.size_gib"));
        assert_eq!(policy.one_way[1].field, None);
        assert_eq!(
            policy.one_way[0].consequence,
            "A volume never shrinks back."
        );
        assert!(policy.no_tool.is_empty());
        assert_eq!(policy.sensitive.len(), 1);
        assert_eq!(policy.sensitive[0].method, "AccessSecretVersion");
        assert_eq!(policy.sensitive[0].why, "Returns the payload, decrypted.");
    }
}
