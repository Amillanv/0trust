//! The policy: one YAML file that names the protected paths (SPEC.md, "Words").
//! zerotrust reads a strict subset of YAML. Thus the file has one meaning, and no feature of
//! YAML can hide a path or change a rule.

/// The name of the policy file. It is in the root of the project.
pub const FILE: &str = "zerotrust.yaml";

/// When one of these is first in a path, YAML reads a feature: an alias, a tag, a quote, a list.
const YAML_SIGNS: &str = "&*!|>'\"%@`{}[],#?-:";

/// Gives the protected paths of a policy. A path that ends with '/' is a folder.
pub fn parse(text: &str) -> Result<Vec<String>, String> {
    let mut paths: Vec<String> = Vec::new();
    let (mut version, mut protected, mut below_protected) = (false, false, false);
    for (index, raw) in text.lines().enumerate() {
        let fail = |what: String| Err(format!("{FILE}, line {}: {what}", index + 1));
        let line = raw.trim_end();
        let body = line.trim_start_matches(' ');
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        if line.contains('\t') {
            return fail("the line has a tab. Use spaces.".into());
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

/// Says why a path is not permitted, or gives `None`.
fn path_problem(path: &str, paths: &[String]) -> Option<String> {
    let is_inside = |folder: &str, other: &str| folder.ends_with('/') && other.starts_with(folder);
    if path.starts_with('/') || path.contains('\\') {
        return Some(
            "use a path that is relative to the project, with `/` between the names.".into(),
        );
    }
    let not_plain = path.starts_with(|sign| YAML_SIGNS.contains(sign));
    if not_plain || path.contains(" #") || path.ends_with(' ') {
        return Some("YAML does not read this path as it is written. Rename the path.".into());
    }
    if path
        .trim_end_matches('/')
        .split('/')
        .any(|name| matches!(name, "" | "." | ".."))
        || path.ends_with("//")
    {
        return Some("a path must stay in the project. Do not use `..`, `.`, or `//`.".into());
    }
    if path.contains(char::is_control) {
        return Some("the path has a control character. Rename the path.".into());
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
