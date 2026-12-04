//! The anchor: a folder outside the project that an agent cannot write (SPEC.md, decision 4).
//! It keeps each seal in a folder with a number: `seals/1`, `seals/2`, and so on.

use crate::manifest::is_folder;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The variable that gives the anchor when the flag `--anchor` is absent.
const VARIABLE: &str = "ZEROTRUST_ANCHOR";

/// The name of the file in the anchor that has the public key of the owner.
pub const KEY: &str = "key.pub";

/// Finds the anchor: the flag, or the variable. zerotrust has no default place, because an
/// agent can prepare a default place.
pub fn find(flag: Option<&str>) -> Result<PathBuf, String> {
    let given = match flag {
        Some(folder) => folder.to_string(),
        None => std::env::var(VARIABLE)
            .map_err(|_| format!("no anchor. Give `--anchor <folder>` or set {VARIABLE}."))?,
    };
    let project = fs::canonicalize(".").map_err(|e| format!("cannot read the project: {e}."))?;
    let absent = || format!("the anchor `{given}` is not a folder. Make it outside the project.");
    // A link in the path can go to a different anchor. An agent can change a link that is in
    // the project, and a link in a different place can go through the project. Thus no part
    // of the path is a link. With no link, `..` is the folder above.
    let mut anchor = project.clone();
    for part in Path::new(&given).components() {
        if part == Component::ParentDir {
            anchor.pop();
        } else if part != Component::CurDir {
            anchor.push(part);
        }
        if anchor.is_symlink() {
            return Err(format!(
                "the anchor `{given}` goes through the symbolic link `{}`. A link can go to a different anchor. Give the real path of the anchor.",
                anchor.display()
            ));
        }
    }
    // The name as the disk has it: a disk can ignore the case of letters.
    let anchor = fs::canonicalize(&anchor).map_err(|_| absent())?;
    // A path with no part is not the project folder: it is no path.
    if given.is_empty() || !anchor.is_dir() {
        return Err(absent());
    }
    if anchor.starts_with(&project) {
        return Err(format!(
            "the anchor `{given}` is inside the project. Use a folder that an agent cannot write."
        ));
    }
    // The other direction: an agent can write the project, and thus a part of that anchor.
    if project.starts_with(&anchor) {
        return Err(format!(
            "the project is inside the anchor `{given}`. Use a folder that does not have the project in it."
        ));
    }
    Ok(anchor)
}

/// Gives the number of the newest seal, or 0. The numbers are 1, 2, and so on, with no gap.
/// A clock does not decide which seal is the newest (SPEC.md, principle 1).
pub fn newest(anchor: &Path) -> Result<u64, String> {
    let seals = anchor.join("seals");
    // A link in the anchor can go into the project, and an agent can write the project.
    if is_folder(&seals)?.is_none() {
        return Ok(0);
    }
    let read = |e: std::io::Error| format!("cannot read `{}`: {e}.", seals.display());
    let mut numbers = Vec::new();
    for entry in fs::read_dir(&seals).map_err(read)? {
        let entry = entry.map_err(read)?;
        let name = entry.file_name();
        let number = name.to_str().and_then(|name| name.parse::<u64>().ok());
        // The name must be the number as zerotrust writes it: `1`, not `01` and not `+1`.
        match number.filter(|number| Some(number.to_string().as_str()) == name.to_str()) {
            Some(number) if entry.file_type().is_ok_and(|kind| kind.is_dir()) => {
                numbers.push(number);
            }
            _ => {
                let fix = "zerotrust did not make it. Move it out of the anchor.";
                return Err(format!("`{}` is not a seal. {fix}", entry.path().display()));
            }
        }
    }
    numbers.sort_unstable();
    for (index, number) in numbers.iter().enumerate() {
        let expected = index as u64 + 1;
        if *number != expected {
            return Err(format!(
                "seal {expected} is absent from the anchor, but seal {number} is there. A seal was deleted. Get the anchor back from a copy."
            ));
        }
    }
    Ok(numbers.len() as u64)
}

/// Makes the work folder `new` for one `seal`, and gives its path.
pub fn begin(anchor: &Path) -> Result<PathBuf, String> {
    let new = anchor.join("new");
    // `create_dir` fails if the folder is there. Thus only one `seal` writes at a time. The
    // folder is not in `seals`. Thus a `seal` that did not end does not stop `verify`.
    let fix = "If no other `seal` runs now, delete that folder.";
    fs::create_dir(&new).map_err(|e| format!("cannot make `{}`: {e}. {fix}", new.display()))?;
    Ok(new)
}

/// Says if the work folder is as `seal` wrote it: a folder, with each of these files and its
/// bytes. `seal` waits for the passphrase after it writes the first files. A program that can
/// write the anchor can change the folder in that time.
pub fn is_as_written(new: &Path, files: &[(&str, &[u8])]) -> bool {
    // `is_folder` gives an error for a link. `seal` wrote no link.
    matches!(is_folder(new), Ok(Some(true)))
        && files.iter().all(|(name, bytes)| {
            let path = new.join(name);
            matches!(is_folder(&path), Ok(Some(false)))
                && fs::read(&path).is_ok_and(|read| read == *bytes)
        })
}

/// Gives the work folder its number in one step. Thus a folder with a number is always
/// complete. It never changes a seal that is there.
pub fn finish(anchor: &Path, new: &Path, number: u64) -> std::io::Result<()> {
    let seals = anchor.join("seals");
    fs::create_dir_all(&seals)?;
    fs::rename(new, seals.join(number.to_string()))
}

/// Reads the file with the public key of the owner as text.
pub fn key(anchor: &Path) -> Result<String, String> {
    let path = anchor.join(KEY);
    // No link in the anchor, as in `newest`.
    if is_folder(&path)?.is_none() {
        let fix = "Run `zerotrust init --anchor <folder> --key <public key file>`.";
        return Err(format!("the anchor has no key. {fix}"));
    }
    fs::read_to_string(&path).map_err(|e| format!("cannot read `{}`: {e}.", path.display()))
}

/// Reads the bytes of one file of a seal. They are not text before the signature is good.
pub fn read(anchor: &Path, number: u64, name: &str) -> Result<Vec<u8>, String> {
    let path = anchor.join("seals").join(number.to_string()).join(name);
    // No link in the anchor, as in `newest`. An absent file gives the error below.
    is_folder(&path)?;
    let end = format!("Seal {number} is not complete.");
    fs::read(&path).map_err(|e| format!("cannot read `{}`: {e}. {end}", path.display()))
}
