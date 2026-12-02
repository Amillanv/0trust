//! The manifest: the hashes of all records of all protected files (SPEC.md, "Words").
//! In Stage 1 a record is a block of bytes of one fixed size.

use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::Path;

/// The number of bytes in one block. The manifest states it. Thus a program with a different
/// block size cannot read an old manifest in a wrong way.
const BLOCK: u64 = 1 << 20;

/// Reads each protected file one time and gives the text of the manifest.
/// The same files always give the same text: the files are in byte order of the path, and the
/// text has no time and no absolute path.
pub fn build(paths: &[String]) -> Result<String, String> {
    let mut files = Vec::new();
    for path in paths {
        list(path, &mut files).map_err(|e| format!("the policy names `{path}`: {e}"))?;
    }
    files.sort();
    let mut text = format!("zerotrust manifest 1\nblock {BLOCK}\n");
    for path in files {
        let (size, hashes) = hash(&path)?;
        text.push_str(&format!("file {size} {path}\n{hashes}"));
    }
    Ok(text)
}

/// Adds the files of one path of the policy. A path that ends with '/' is a folder.
fn list(path: &str, files: &mut Vec<String>) -> Result<(), String> {
    let name = path.trim_end_matches('/');
    // A link above the path can move the path out of the project. Examine each folder above.
    for (end, _) in name.match_indices('/') {
        is_folder(&name[..end])?;
    }
    match (is_folder(name)?, path.ends_with('/')) {
        (true, true) => walk(name, files)?,
        (false, false) => files.push(name.to_string()),
        (true, false) => {
            return Err(format!(
                "`{name}` is a folder. Write `{name}/` in the policy."
            ));
        }
        (false, true) => {
            return Err(format!(
                "`{name}` is not a folder. Write `{name}` in the policy."
            ));
        }
    }
    Ok(())
}

/// Says if a path is a folder (`true`) or a file (`false`). Each other thing is an error:
/// zerotrust does not follow a symbolic link (SPEC.md, principle 2).
fn is_folder(path: &str) -> Result<bool, String> {
    let kind = fs::symlink_metadata(path)
        .map_err(|e| format!("cannot read `{path}`: {e}. A path starts at the project folder."))?
        .file_type();
    if kind.is_symlink() {
        return Err(format!(
            "`{path}` is a symbolic link. Protect the real file, not the link."
        ));
    }
    if !kind.is_dir() && !kind.is_file() {
        return Err(format!("`{path}` is not a file and not a folder."));
    }
    Ok(kind.is_dir())
}

/// Adds each file below a folder. It examines the names in byte order. Thus two runs find the
/// same first error.
fn walk(folder: &str, files: &mut Vec<String>) -> Result<(), String> {
    let read = |e: std::io::Error| format!("cannot read the folder `{folder}`: {e}.");
    let mut names = Vec::new();
    for entry in fs::read_dir(folder).map_err(read)? {
        names.push(entry.map_err(read)?.file_name());
    }
    names.sort();
    for name in names {
        let Some(name) = name
            .to_str()
            .filter(|name| !name.contains(char::is_control))
        else {
            return Err(format!(
                "a name in `{folder}` is not UTF-8 text or has a control character: {name:?}. Rename it."
            ));
        };
        let path = format!("{folder}/{name}");
        if is_folder(&path)? {
            walk(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// Reads one file one time. Gives its size and one line of 64 hex characters for each block.
fn hash(path: &str) -> Result<(u64, String), String> {
    let fail = |e: std::io::Error| format!("cannot read `{path}`: {e}.");
    let mut file = fs::File::open(Path::new(path)).map_err(fail)?;
    let (mut size, mut hashes, mut block) = (0, String::new(), Vec::new());
    loop {
        block.clear();
        let count = (&mut file)
            .take(BLOCK)
            .read_to_end(&mut block)
            .map_err(fail)? as u64;
        if count > 0 {
            for byte in Sha256::digest(&block) {
                hashes.push_str(&format!("{byte:02x}"));
            }
            hashes.push('\n');
            size += count;
        }
        if count < BLOCK {
            return Ok((size, hashes));
        }
    }
}
