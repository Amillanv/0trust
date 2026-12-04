//! The policy: one YAML file that names the protected paths (SPEC.md, "Words").
//! zerotrust reads a strict subset of YAML. Thus the file has one meaning, and no feature of
//! YAML can hide a path or change a rule.

/// The name of the policy file. It is in the root of the project.
pub const FILE: &str = "zerotrust.yaml";

/// Gives the protected paths of a policy. A path that ends with '/' is a folder.
pub fn parse(text: &str) -> Result<Vec<String>, String> {
    let mut paths: Vec<String> = Vec::new();
    let (mut version, mut protected, mut below_protected) = (false, false, false);
    for (index, raw) in text.lines().enumerate() {
        let fail = |what: String| Err(format!("{FILE}, line {}: {what}", index + 1));
        // The rule has no exception: no tab in a comment, and no tab at the end of a line.
        if raw.contains('\t') {
            return fail("the line has a tab. Use spaces.".into());
        }
        // Only a space is removed. A different white space stays, and it gives an error below.
        let line = raw.trim_end_matches(' ');
        let body = line.trim_start_matches(' ');
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        // As in YAML, the key ends at the first ": ". Thus a key cannot contain ": ".
        let (key, value) = match (body.split_once(": "), body.strip_suffix(':')) {
            (Some((key, value)), _) => (key, value.trim_start_matches(' ')),
            (None, Some(key)) => (key, ""),
            (None, None) => return fail("the line is not `key: value`.".into()),
        };
        match (line.len() - body.len(), key) {
            (0, "version") if version => {
                return fail("the key `version` is there two times.".into());
            }
            (0, "version") if value != "1" => return fail("write `version: 1`.".into()),
            (0, "version") => (version, below_protected) = (true, false),
            (0, "protected") if protected => {
                return fail("the key `protected` is there two times.".into());
            }
            (0, "protected") if !value.is_empty() => {
                return fail("`protected:` must be alone on its line.".into());
            }
            (0, "protected") => (protected, below_protected) = (true, true),
            (0, _) => {
                return fail(format!(
                    "unknown key `{key}`. The keys are `version` and `protected`."
                ));
            }
            (2, _) if below_protected => {
                if let Some(problem) = path_problem(key, &paths) {
                    return fail(format!("the path `{key}`: {problem}"));
                }
                match value {
                    "immutable" => paths.push(key.to_string()),
                    "append_only" => {
                        return fail("the rule `append_only` is not built yet.".into());
                    }
                    _ => return fail(format!("unknown rule `{value}`. Write `{key}: immutable`.")),
                }
            }
            (2, _) => return fail("a path must be below `protected:`.".into()),
            _ => return fail("put two spaces before a path, and no space before a key.".into()),
        }
    }
    if !version {
        return Err(format!(
            "{FILE}: the key `version` is absent. Add the line `version: 1`."
        ));
    }
    if paths.is_empty() {
        let example = "  data/: immutable";
        return Err(format!(
            "{FILE} protects nothing. Add a path below `protected:`, for example `{example}`."
        ));
    }
    Ok(paths)
}

/// Says if one of these paths of a policy protects a file: the path is the file, or the path
/// is a folder that has the file.
pub fn protects(paths: &[String], file: &str) -> bool {
    let has = |path: &String| path == file || (path.ends_with('/') && file.starts_with(&**path));
    paths.iter().any(has)
}

/// Says why a path is not permitted, or gives `None`.
fn path_problem(path: &str, paths: &[String]) -> Option<String> {
    let is_inside = |folder: &str, other: &str| folder.ends_with('/') && other.starts_with(folder);
    // This is a list of what is permitted, not of what is not. Thus no sign of YAML can be in
    // a path, and nothing can be forgotten. A file with a different name is protected by its folder.
    let permitted = |c: char| c.is_ascii_alphanumeric() || "._-/".contains(c);
    if !path.chars().all(permitted) || path.starts_with('-') {
        let rule = "ASCII letters, digits, `.`, `_`, `-`, and `/`, and it does not start with `-`";
        return Some(format!(
            "a path can have only {rule}. For a different name, protect its folder."
        ));
    }
    if path.starts_with('/') {
        return Some("use a path that is relative to the project.".into());
    }
    let mut names = path.trim_end_matches('/').split('/');
    if names.any(|name| matches!(name, "" | "." | "..")) || path.ends_with("//") {
        return Some("a path must stay in the project. Do not use `..`, `.`, or `//`.".into());
    }
    for other in paths {
        if other == path {
            return Some("it is there two times. Name each path one time.".into());
        }
        if is_inside(other, path) || is_inside(path, other) {
            return Some(format!(
                "it and `{other}` name the same files: one is inside the other."
            ));
        }
    }
    None
}
