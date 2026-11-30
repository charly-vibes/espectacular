//! Tool config, thinned over `genesis::config`.
//!
//! The struct + `ConfigFile` impl live here; reading and parsing delegate
//! to genesis (`load()` goes through a `ConfigStore` backed by a
//! `ConfigRegistry`). Config *writes* remain tool-owned — `doctor --enable`
//! and `upgrade` do surgical text edits rather than full re-serialization,
//! so they don't go through `Config::write` — but the trait impl makes the
//! write path available for future use.

use anyhow::anyhow;
use genesis::config::{
    ConfigError, ConfigFile, ConfigRegistry, ConfigStore, ConfigValidation, ValidationSeverity,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

mod validate;

/// Marker path for the espectacular config, relative to the repo root.
pub const CONFIG_MARKER: &str = ".espectacular/config.toml";

/// Tool name under which the config is registered with `ConfigRegistry`.
pub const TOOL_NAME: &str = "espectacular";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub tool_version: String,
    pub paths: Paths,
    pub runners: HashMap<String, Vec<String>>,
    /// Per-runner batch composition (`[batch.<name>]` tables) — declared for
    /// runners whose bindings may join one batched invocation
    /// (generalize-runner-batched-execution). Absent section → empty map:
    /// unconfigured runners never batch, vitest keeps its built-in default.
    #[serde(default)]
    pub batch: HashMap<String, BatchComposition>,
    #[serde(default)]
    pub quality: QualityConfig,
    #[serde(default)]
    pub capabilities: CapabilitiesConfig,
    #[serde(default)]
    pub lint: LintConfig,
}

/// How one runner's batched invocation composes its selection tokens.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JoinStyle {
    /// Tokens OR-join into a single regex argument (vitest
    /// `--testNamePattern=(?:a)|(?:b)` shape); Rust-regex guard applies.
    Regex,
    /// Selection flag repeated once per token (`--var a --var b`).
    Repeat,
    /// Bare tokens appended as positional argv entries (pytest node ids,
    /// libtest filters).
    Positional,
}

/// One runner's declared batch composition (`[batch.<name>]`): the
/// selection-flag prefix whose bindings are batchable, the join style that
/// composes their tokens, and the flag enabling the runner's structured
/// reporter (jest-compatible JSON output contract).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct BatchComposition {
    /// Selection-flag prefix; empty for positional joins whose bindings
    /// carry bare tokens.
    pub selection: String,
    pub join: JoinStyle,
    pub reporter: String,
}

impl BatchComposition {
    /// Vitest's built-in composition (generalize-runner-batched-execution
    /// design D2): today's hardcoded `--testNamePattern`/`regex`/`json`
    /// shape, so existing corpora batch vitest with zero config. A
    /// documented legacy shim — a future deprecation cycle can require
    /// explicit config.
    pub(crate) fn vitest_default() -> BatchComposition {
        BatchComposition {
            selection: "--testNamePattern=".to_string(),
            join: JoinStyle::Regex,
            reporter: "--reporter=json".to_string(),
        }
    }

    /// The composition for one runner: its `[batch.<name>]` section when
    /// declared, else vitest's built-in default; other unconfigured runners
    /// get None and never batch.
    pub(crate) fn for_runner(config: &Config, name: &str) -> Option<BatchComposition> {
        config
            .batch
            .get(name)
            .cloned()
            .or_else(|| (name == "vitest").then(Self::vitest_default))
    }
}

/// Spec-lint settings (`[lint]` table). All keys optional; defaults keep
/// existing configs valid — lint is additive and advisory.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LintConfig {
    #[serde(default = "default_max_and_steps")]
    pub max_and_steps: usize,
}

impl Default for LintConfig {
    fn default() -> Self {
        LintConfig {
            max_and_steps: default_max_and_steps(),
        }
    }
}

fn default_max_and_steps() -> usize {
    5
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct QualityConfig {
    pub mutation: Option<MutationConfig>,
    pub composability: Option<QualityToolConfig>,
    pub cost: Option<QualityToolConfig>,
    pub boundary_coverage: Option<QualityToolConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QualityToolConfig {
    pub enabled: bool,
    pub command: Vec<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct CapabilitiesConfig {
    pub mutation: Option<CapabilityFlag>,
    pub property: Option<CapabilityFlag>,
    pub snapshot: Option<CapabilityFlag>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CapabilityFlag {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MutationConfig {
    pub enabled: bool,
    #[serde(default = "default_threshold")]
    pub threshold: f64,
    pub command: Vec<String>,
}

fn default_threshold() -> f64 {
    0.80
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Paths {
    pub specs: String,
    pub changes: String,
}

impl ConfigFile for Config {
    fn path(repo_root: &Path) -> PathBuf {
        repo_root.join(CONFIG_MARKER)
    }

    fn validate(&self) -> Result<Vec<ConfigValidation>, ConfigError> {
        let mut results = Vec::new();
        if self.tool_version.is_empty() {
            results.push(ConfigValidation::error(
                "tool_version",
                "tool_version must be non-empty",
            ));
        }
        validate::path_field("paths.specs", &self.paths.specs, &mut results);
        validate::path_field("paths.changes", &self.paths.changes, &mut results);
        for (name, argv) in &self.runners {
            validate::runner(name, argv, &mut results);
        }
        for (name, composition) in &self.batch {
            validate::batch_composition(name, composition, &mut results);
        }
        if self.lint.max_and_steps == 0 {
            results.push(ConfigValidation::error(
                "lint.max_and_steps",
                "lint.max_and_steps must be at least 1",
            ));
        }
        Ok(results)
    }
}

/// Build a `ConfigRegistry` with the espectacular config registered.
///
/// Registration happens here (and is exercised on every `load`); the
/// `ConfigStore` wraps it for discovery, validation, and typed access.
pub fn registry() -> ConfigRegistry {
    let mut reg = ConfigRegistry::new();
    reg.register::<Config>(TOOL_NAME, CONFIG_MARKER);
    reg
}

/// Load and validate the config from `repo_root/.espectacular/config.toml`.
///
/// All file I/O and parsing delegates to `genesis::config` via a
/// `ConfigStore` backed by [`registry`]. Validation errors (severity
/// `Error`) are surfaced as a single `anyhow` error so callers can treat
/// a bad config as a hard failure.
pub fn load(repo_root: &Path) -> anyhow::Result<Config> {
    let store = ConfigStore::new(registry());
    let cfg: Config = store
        .get(TOOL_NAME, repo_root)
        .map_err(|e| anyhow!("{}", e))?;
    let validations = cfg.validate().map_err(|e| anyhow!("{}", e))?;
    let errors: Vec<&ConfigValidation> = validations
        .iter()
        .filter(|v| v.severity == ValidationSeverity::Error)
        .collect();
    if errors.is_empty() {
        Ok(cfg)
    } else {
        let detail: Vec<&str> = errors.iter().map(|v| v.message.as_str()).collect();
        Err(anyhow!(
            "invalid config at {}: {}",
            Config::path(repo_root).display(),
            detail.join("; ")
        ))
    }
}

#[cfg(test)]
mod tests;
