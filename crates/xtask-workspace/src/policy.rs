//! Role: SVG出力先、解析条件、コード行数・役割説明の上限と可視性設定を読み込み検証する。
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::StylePolicy;
use serde::Deserialize;

/// Repository-owned settings for the adopted common rules.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// SVG destination, relative to the repository root unless absolute.
    #[serde(default = "default_output")]
    pub output: PathBuf,
    #[serde(default)]
    pub limits: Limits,
    /// Which cargo targets get module diagrams. Rules are checked for all targets.
    #[serde(default)]
    pub diagrams: Diagrams,
    #[serde(default, deserialize_with = "analysis_settings")]
    pub analysis: AnalysisSettings,
    /// Opt-in mechanical Google Rust style checks.
    #[serde(default, deserialize_with = "style_policy")]
    pub style: StylePolicy,
    #[serde(default)]
    pub visible_to: BTreeMap<String, Vec<String>>,
    /// Text that must not appear in files under some paths.
    #[serde(default)]
    pub forbidden_text: Vec<ForbiddenText>,
    /// Text that one file must contain.
    #[serde(default)]
    pub required_text: Vec<RequiredText>,
}

fn default_output() -> PathBuf {
    PathBuf::from("architecture")
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            output: default_output(),
            limits: Limits::default(),
            diagrams: Diagrams::default(),
            analysis: AnalysisSettings::default(),
            style: StylePolicy::default(),
            visible_to: BTreeMap::new(),
            forbidden_text: Vec::new(),
            required_text: Vec::new(),
        }
    }
}

/// Text that must not appear in files under some paths.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ForbiddenText {
    /// A label used in messages.
    pub name: String,
    /// Repository-relative path prefixes, `/`-separated (a folder ends with `/`). Required, non-empty.
    pub paths: Vec<String>,
    /// Literal tokens matched anywhere in a line.
    #[serde(default)]
    pub tokens: Vec<String>,
    /// Path tokens matched only at the start of a path: the character before is not one of
    /// `A-Z a-z 0-9 _ . - / \`, or the text before ends with `../` or `..\`.
    #[serde(default)]
    pub path_tokens: Vec<String>,
    /// File names (last path component) that are not checked.
    #[serde(default)]
    pub exempt_file_names: Vec<String>,
    /// Folder names; a file with any of them as a path component below the matched prefix is not checked.
    #[serde(default)]
    pub exempt_dirs: Vec<String>,
}

/// Text that one file must contain.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RequiredText {
    pub name: String,
    /// Repository-relative file path, `/`-separated.
    pub file: String,
    /// A literal that must occur in the file.
    pub text: String,
}

/// Selection of the cargo targets whose module diagrams are generated.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Diagrams {
    pub targets: DiagramTargets,
}

/// Target kinds that receive module diagrams. Test configurations of a selected
/// target are always included with it.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DiagramTargets {
    /// Every target: libraries, binaries, tests, benches, examples and build scripts.
    #[default]
    All,
    /// Library-like targets only (`lib`, `rlib`, `staticlib`, `cdylib`, `dylib`, `proc-macro`).
    Lib,
    /// Library-like targets and `bin` targets.
    LibBin,
}

impl DiagramTargets {
    /// Whether a target with these Cargo kinds receives module diagrams.
    pub fn includes<'a>(self, kinds: impl IntoIterator<Item = &'a str>) -> bool {
        let mut kinds = kinds.into_iter();
        match self {
            Self::All => true,
            Self::Lib => kinds.any(is_library_kind),
            Self::LibBin => kinds.any(|kind| kind == "bin" || is_library_kind(kind)),
        }
    }
}

fn is_library_kind(kind: &str) -> bool {
    matches!(
        kind,
        "lib" | "rlib" | "staticlib" | "cdylib" | "dylib" | "proc-macro"
    )
}

/// Repository-owned Cargo, cfg and expansion assumptions for module analysis.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct AnalysisSettings {
    pub target: Option<String>,
    pub features: Vec<String>,
    pub all_features: bool,
    pub default_features: bool,
    pub cfg: Vec<String>,
    pub trusted_attributes: BTreeSet<String>,
    pub trusted_derives: BTreeSet<String>,
    pub trusted_macros: BTreeSet<String>,
    /// External glob imports, as `crate::module` paths, known to provide no macros, derives or
    /// attributes, such as a framework's prelude of types and traits. Other external globs make
    /// macro and derive providers unknowable.
    pub trusted_globs: BTreeSet<String>,
}

impl Default for AnalysisSettings {
    fn default() -> Self {
        Self {
            target: None,
            features: Vec::new(),
            all_features: false,
            default_features: true,
            cfg: Vec::new(),
            trusted_attributes: BTreeSet::new(),
            trusted_derives: BTreeSet::new(),
            trusted_macros: BTreeSet::new(),
            trusted_globs: BTreeSet::new(),
        }
    }
}

fn analysis_settings<'de, D>(deserializer: D) -> Result<AnalysisSettings, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Serde's defaulted struct visitor also accepts an empty sequence. Policy
    // settings must be a TOML table rather than silently accepting `[]`.
    let table = toml::Table::deserialize(deserializer)?;
    toml::Value::Table(table)
        .try_into()
        .map_err(serde::de::Error::custom)
}

fn style_policy<'de, D>(deserializer: D) -> Result<StylePolicy, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let table = toml::Table::deserialize(deserializer)?;
    toml::Value::Table(table)
        .try_into()
        .map_err(serde::de::Error::custom)
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    #[serde(default = "default_max_code_lines")]
    pub max_code_lines: usize,
    /// Maximum Unicode scalar values in a module's Role description.
    #[serde(default = "default_max_role_chars")]
    pub max_role_chars: usize,
}

const fn default_max_code_lines() -> usize {
    1000
}

const fn default_max_role_chars() -> usize {
    80
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_code_lines: default_max_code_lines(),
            max_role_chars: default_max_role_chars(),
        }
    }
}

impl Policy {
    /// Read a policy file. Missing files and invalid fields are errors.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Self::from_toml(&text).map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn from_toml(text: &str) -> Result<Self, String> {
        let policy: Self = toml::from_str(text).map_err(|error| error.to_string())?;
        policy.validate()?;
        Ok(policy)
    }

    /// Validate the output path, configurable limits and visibility patterns. The common
    /// 1000-line ceiling can be tightened; Role limits may be any positive value.
    pub fn validate(&self) -> Result<(), String> {
        self.style.validate()?;
        if self.output.as_os_str().to_string_lossy().trim().is_empty() {
            return Err("output must be a nonempty path".into());
        }
        if self.limits.max_code_lines > 1000 {
            return Err("limits.max_code_lines must be at most 1000".into());
        }
        if self.limits.max_role_chars == 0 {
            return Err("limits.max_role_chars must be at least 1".into());
        }
        for (provider, consumers) in &self.visible_to {
            if provider.is_empty() || provider.contains('*') {
                return Err(format!("invalid visible_to provider `{provider}`"));
            }
            for pattern in consumers {
                let prefix = pattern.strip_suffix('*').unwrap_or(pattern);
                if pattern.is_empty() || prefix.contains('*') {
                    return Err(format!(
                        "invalid visible_to pattern `{pattern}` for `{provider}`; only a trailing `*` is supported"
                    ));
                }
            }
        }
        for rule in &self.forbidden_text {
            validate_forbidden_text(rule)
                .map_err(|problem| format!("forbidden_text {}: {problem}", rule.name))?;
        }
        for rule in &self.required_text {
            validate_required_text(rule)
                .map_err(|problem| format!("required_text {}: {problem}", rule.name))?;
        }
        Ok(())
    }

    /// Omitted providers are public; an empty list makes a provider private.
    pub fn visible(&self, provider: &str, consumer: &str) -> bool {
        provider == consumer
            || self
                .visible_to
                .get(provider)
                .is_none_or(|patterns| patterns.iter().any(|pattern| matches(pattern, consumer)))
    }
}

fn validate_forbidden_text(rule: &ForbiddenText) -> Result<(), String> {
    if rule.name.is_empty() {
        return Err("name is empty".into());
    }
    if rule.paths.is_empty() {
        return Err("paths is empty".into());
    }
    for path in &rule.paths {
        validate_text_path(path)?;
    }
    if rule.tokens.is_empty() && rule.path_tokens.is_empty() {
        return Err("needs at least one token or path_token".into());
    }
    if rule.tokens.iter().any(String::is_empty) || rule.path_tokens.iter().any(String::is_empty) {
        return Err("a token is empty".into());
    }
    Ok(())
}

fn validate_required_text(rule: &RequiredText) -> Result<(), String> {
    if rule.name.is_empty() {
        return Err("name is empty".into());
    }
    if rule.file.is_empty() {
        return Err("file is empty".into());
    }
    validate_text_path(&rule.file)?;
    if rule.text.is_empty() {
        return Err("text is empty".into());
    }
    Ok(())
}

fn validate_text_path(path: &str) -> Result<(), String> {
    if Path::new(path).is_absolute() || path.starts_with('/') {
        return Err(format!("path `{path}` is absolute"));
    }
    if path.contains('\\') || path.contains("..") {
        return Err(format!("path `{path}` contains `\\` or `..`"));
    }
    Ok(())
}

pub(crate) fn matches(pattern: &str, consumer: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => consumer.starts_with(prefix),
        None => consumer == pattern,
    }
}
