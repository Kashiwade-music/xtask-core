//! Role: 禁止文字列と必須文字列の規則を、リポジトリのファイルの内容と照らして検証する。
use std::fs;
use std::path::Path;
use std::process::Command;

use xtask_policy::{ForbiddenText, Policy, RequiredText};

/// Check every `forbidden_text` and `required_text` rule and return one message per violation.
pub(crate) fn check_text_rules(root: &Path, policy: &Policy) -> Vec<String> {
    let mut errors = Vec::new();
    for rule in policy.forbidden_text() {
        check_forbidden(root, rule, &mut errors);
    }
    for rule in policy.required_text() {
        check_required(root, rule, &mut errors);
    }
    errors
}

fn check_forbidden(root: &Path, rule: &ForbiddenText, errors: &mut Vec<String>) {
    let files = match list_files(root, rule) {
        Ok(files) => files,
        Err(error) => {
            errors.push(format!(
                "forbidden_text {}: cannot list files: {error}",
                rule.name()
            ));
            return;
        }
    };
    for file in files {
        if is_exempt(&file, rule) {
            continue;
        }
        // Sparse-checkout holes and files that are not UTF-8 text are not checked.
        let Ok(text) = fs::read_to_string(root.join(&file)) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            for token in violations_in_line(line, rule) {
                errors.push(format!(
                    "forbidden_text {}: {file}:{}: `{token}`",
                    rule.name(),
                    index + 1
                ));
            }
        }
    }
}

fn list_files(root: &Path, rule: &ForbiddenText) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
        ])
        .args(rule.paths())
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect())
}

/// A file is exempt by its last path component, or by a folder name below the longest
/// matched path prefix.
fn is_exempt(file: &str, rule: &ForbiddenText) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    if rule.exempt_file_names().iter().any(|exempt| exempt == name) {
        return true;
    }
    if rule.exempt_dirs().is_empty() {
        return false;
    }
    let prefix = rule
        .paths()
        .iter()
        .filter(|path| file.starts_with(path.as_str()))
        .max_by_key(|path| path.len());
    let below = prefix.map_or(file, |prefix| &file[prefix.len()..]);
    below
        .split('/')
        .any(|component| rule.exempt_dirs().iter().any(|dir| dir == component))
}

/// The distinct tokens that occur in one line: plain tokens anywhere, path tokens only at the
/// start of a path.
fn violations_in_line<'a>(line: &str, rule: &'a ForbiddenText) -> Vec<&'a str> {
    let mut found: Vec<&'a str> = Vec::new();
    for token in rule.tokens() {
        if line.contains(token.as_str()) && !found.contains(&token.as_str()) {
            found.push(token.as_str());
        }
    }
    for token in rule.path_tokens() {
        if path_token_at_start(line, token) && !found.contains(&token.as_str()) {
            found.push(token.as_str());
        }
    }
    found
}

fn path_token_at_start(line: &str, token: &str) -> bool {
    line.match_indices(token).any(|(index, _)| {
        let before = &line[..index];
        before.ends_with("../")
            || before.ends_with("..\\")
            || before.chars().next_back().is_none_or(|c| !is_path_char(c))
    })
}

fn is_path_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '/' | '\\')
}

fn check_required(root: &Path, rule: &RequiredText, errors: &mut Vec<String>) {
    match fs::read(root.join(rule.file())) {
        Err(_) => errors.push(format!(
            "required_text {}: {} is missing",
            rule.name(),
            rule.file()
        )),
        Ok(bytes) => {
            if !contains_bytes(&bytes, rule.text().as_bytes()) {
                errors.push(format!(
                    "required_text {}: {} does not contain `{}`",
                    rule.name(),
                    rule.file(),
                    rule.text()
                ));
            }
        }
    }
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    needle.is_empty()
        || haystack
            .windows(needle.len())
            .any(|window| window == needle)
}
