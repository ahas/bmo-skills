//! What the checks share: the root, the skill folders, and a skill's text as its readers take it.

use gray_matter::Matter;
use gray_matter::engine::YAML;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// A file of the repository, read as text.
pub fn read(relative: &str) -> String {
  fs::read_to_string(Path::new(ROOT).join(relative))
    .unwrap_or_else(|error| panic!("{relative} reads: {error}"))
}

/// A skill's `SKILL.md` as it stands.
pub fn skill(name: &str) -> String {
  read(&format!("{name}/SKILL.md"))
}

/// The name of every skill folder at the root: every folder holding a `SKILL.md`, in name order.
pub fn skill_names() -> Vec<String> {
  let mut names: Vec<String> = fs::read_dir(ROOT)
    .expect("the root reads")
    .map(|entry| entry.expect("an entry reads").path())
    .filter(|path| path.join("SKILL.md").is_file())
    .map(|path| path.file_name().expect("a folder name").to_string_lossy().into_owned())
    .collect();
  names.sort();
  names
}

/// The front matter keys a check reads.
#[derive(Deserialize)]
pub struct FrontMatter {
  pub description: Option<String>,
}

/// A skill's front matter, read the way the placer reads it.
pub fn front_matter(name: &str) -> FrontMatter {
  Matter::<YAML>::new()
    .parse::<FrontMatter>(&skill(name))
    .unwrap_or_else(|error| panic!("{name}: the front matter reads: {error}"))
    .data
    .unwrap_or_else(|| panic!("{name}: SKILL.md has front matter"))
}

/// Every file under `dir`, as paths relative to it.
pub fn files_under(dir: &Path) -> BTreeSet<PathBuf> {
  let mut found = BTreeSet::new();
  let mut pending = vec![dir.to_owned()];
  while let Some(next) = pending.pop() {
    for entry in fs::read_dir(&next).expect("the directory reads") {
      let path = entry.expect("the entry reads").path();
      if path.is_dir() {
        pending.push(path);
      } else {
        found.insert(path.strip_prefix(dir).expect("under the directory").to_owned());
      }
    }
  }
  found
}

/// A path as it reads relative to the root, with forward slashes, for a failure's message.
pub fn shown(path: &Path) -> String {
  let relative = path.strip_prefix(ROOT).unwrap_or(path);
  relative
    .components()
    .map(|part| part.as_os_str().to_string_lossy())
    .collect::<Vec<_>>()
    .join("/")
}
