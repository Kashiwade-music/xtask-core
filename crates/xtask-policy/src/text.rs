//! Role: 禁止文字列と必須文字列の規則を読み、検証して読出し専用の値として保持する。
use std::path::Path;

use serde::Deserialize;

/// Text that must not appear in files under some paths.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ForbiddenText {
    /// A label used in messages.
    name: String,
    /// Repository-relative path prefixes, `/`-separated (a folder ends with `/`). Required, non-empty.
    paths: Vec<String>,
    /// Literal tokens matched anywhere in a line.
    #[serde(default)]
    tokens: Vec<String>,
    /// Path tokens matched only at the start of a path: the character before is not one of
    /// `A-Z a-z 0-9 _ . - / \`, or the text before ends with `../` or `..\`.
    #[serde(default)]
    path_tokens: Vec<String>,
    /// File names (last path component) that are not checked.
    #[serde(default)]
    exempt_file_names: Vec<String>,
    /// Folder names; a file with any of them as a path component below the matched prefix is not checked.
    #[serde(default)]
    exempt_dirs: Vec<String>,
}

impl ForbiddenText {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn paths(&self) -> &[String] {
        &self.paths
    }

    pub fn tokens(&self) -> &[String] {
        &self.tokens
    }

    pub fn path_tokens(&self) -> &[String] {
        &self.path_tokens
    }

    pub fn exempt_file_names(&self) -> &[String] {
        &self.exempt_file_names
    }

    pub fn exempt_dirs(&self) -> &[String] {
        &self.exempt_dirs
    }
}

/// Text that one file must contain.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RequiredText {
    name: String,
    /// Repository-relative file path, `/`-separated.
    file: String,
    /// A literal that must occur in the file.
    text: String,
}

impl RequiredText {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn file(&self) -> &str {
        &self.file
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

/// Validate every forbidden-text rule, keeping them in the order written.
pub(crate) fn check_forbidden_text(
    rules: Vec<ForbiddenText>,
) -> Result<Vec<ForbiddenText>, String> {
    for rule in &rules {
        validate_forbidden_text(rule)
            .map_err(|problem| format!("forbidden_text {}: {problem}", rule.name))?;
    }
    Ok(rules)
}

/// Validate every required-text rule, keeping them in the order written.
pub(crate) fn check_required_text(rules: Vec<RequiredText>) -> Result<Vec<RequiredText>, String> {
    for rule in &rules {
        validate_required_text(rule)
            .map_err(|problem| format!("required_text {}: {problem}", rule.name))?;
    }
    Ok(rules)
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
