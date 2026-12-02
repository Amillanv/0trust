//! The anchor: a folder outside the project that an agent cannot write (SPEC.md, decision 4).
//! It keeps each seal in a folder with a number: `seals/1`, `seals/2`, and so on.

use crate::manifest::is_folder;
use std::fs;
use std::path::{Path, PathBuf};

/// The variable that gives the anchor when the flag `--anchor` is absent.
const VARIABLE: &str = "ZEROTRUST_ANCHOR";

/// Finds the anchor: the flag, or the variable. zerotrust has no default place, because an
/// agent can prepare a default place.
pub fn find(flag: Option<&str>) -> Result<PathBuf, String> {
    let given = match flag {
        Some(folder) => folder.to_string(),
        None => std::env::var(VARIABLE)
            .map_err(|_| format!("no anchor. Give `--anchor <folder>` or set {VARIABLE}."))?,
    };
    let project = fs::canonicalize(".").map_err(|e| format!("cannot read the project: {e}."))?;
    match fs::canonicalize(&given).ok().filter(|path| path.is_dir()) {
        None => Err(format!(
            "the anchor `{given}` is not a folder. Make it outside the project."
        )),
        Some(anchor) if anchor.starts_with(&project) => Err(format!(
            "the anchor `{given}` is inside the project. Use a folder that an agent cannot write."
        )),
        Some(anchor) => Ok(anchor),
    }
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
                let path = entry.path();
                return Err(format!(
                    "`{}` is not a seal. zerotrust did not make it. Move it out of the anchor.",
                    path.display()
                ));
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

/// Adds the next seal: a folder with these files. It never changes a seal that is there.
/// The folder gets its number in one step. Thus a folder with a number is always complete.
pub fn add(anchor: &Path, files: &[(&str, &[u8])]) -> Result<u64, String> {
    let number = newest(anchor)? + 1;
    let seals = anchor.join("seals");
    let (new, done) = (
        seals.join(format!("{number}.new")),
        seals.join(number.to_string()),
    );
    let write = || -> std::io::Result<()> {
        fs::create_dir_all(&seals)?;
        // `create_dir` fails if the folder is there. Thus two runs at the same time cannot
        // write into one folder.
        fs::create_dir(&new)?;
        for (name, bytes) in files {
            fs::write(new.join(name), bytes)?;
        }
        fs::rename(&new, &done)
    };
    write().map_err(|e| {
        format!(
            "cannot write seal {number} into `{}`: {e}.",
            seals.display()
        )
    })?;
    Ok(number)
}

/// Reads one file of a seal as text.
pub fn read(anchor: &Path, number: u64, name: &str) -> Result<String, String> {
    let path = anchor.join("seals").join(number.to_string()).join(name);
    // No link in the anchor, as in `newest`. An absent file gives the error below.
    is_folder(&path)?;
    fs::read_to_string(&path).map_err(|e| {
        format!(
            "cannot read `{}`: {e}. Seal {number} is not complete.",
            path.display()
        )
    })
}
