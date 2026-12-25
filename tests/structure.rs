//! The shape `docs/format.md` holds every skill to, beyond what the placer reads: each skill's name, its
//! folder and its bundle are read whole by the placer's own checks on this checkout (`placer.rs`).

use crate::support;

use regex::Regex;
use std::collections::BTreeSet;
use std::path::Path;
use support::{ROOT, files_under, front_matter, read, shown, skill, skill_names};

/// The cap a description holds to, in characters (`docs/format.md`, 「`SKILL.md`」).
const DESCRIPTION_MAX_CHARS: usize = 240;

#[test]
fn every_skill_says_when_it_is_read_in_one_line_within_its_cap() {
  for name in skill_names() {
    let description = front_matter(&name).description.unwrap_or_default();
    assert!(!description.trim().is_empty(), "{name} has no description");
    assert!(
      !description.contains('\n'),
      "{name}'s description spans lines; it is one line of when the skill is read"
    );
    let chars = description.chars().count();
    assert!(
      chars <= DESCRIPTION_MAX_CHARS,
      "{name}'s description runs to {chars} characters, over the {DESCRIPTION_MAX_CHARS}-character cap"
    );
  }
}

#[test]
fn every_file_beside_a_skill_is_named_by_it_and_every_file_it_names_is_there() {
  // A file in a folder of its own anywhere in the text, or one at the folder's top listed as an entry.
  let named = Regex::new(r"(?m)\b((?:references|skill)/[A-Za-z0-9_./-]+\.md)\b|^- `([a-z-]+\.md)` — ")
    .expect("a path");
  for name in skill_names() {
    let dir = Path::new(ROOT).join(&name);
    let text = skill(&name);
    for file in files_under(&dir) {
      let relative = file.to_string_lossy();
      if relative != "SKILL.md" {
        assert!(text.contains(relative.as_ref()), "{name}/SKILL.md never names {relative}");
      }
    }
    for found in named.captures_iter(&text) {
      let path = found.get(1).or(found.get(2)).expect("a path").as_str();
      assert!(dir.join(path).is_file(), "{name}/SKILL.md names {path} that is not there");
    }
  }
}

#[test]
fn every_skill_a_skill_names_is_there() {
  // A name followed as a skill is, a plugin call, or any backticked name of a skill's shape.
  let named = Regex::new(
    r"`([a-z0-9]+(?:-[a-z0-9]+)*)`(?: skill| 「)|bmo-worker:([a-z0-9-]+)|`(bmo(?:-[a-z0-9]+){2,})`",
  )
  .expect("a name");
  // A base library of that shape, which is no skill.
  let libraries = ["bmo-app-sdk"];
  let skills: BTreeSet<String> = skill_names().into_iter().collect();
  for name in &skills {
    let dir = Path::new(ROOT).join(name);
    for file in files_under(&dir)
      .iter()
      .filter(|file| file.extension().is_some_and(|kind| kind == "md"))
    {
      let relative = shown(&dir.join(file));
      for found in named.captures_iter(&read(&relative)) {
        let other = found.iter().skip(1).flatten().next().expect("a name").as_str();
        assert!(
          skills.contains(other) || libraries.contains(&other),
          "{relative} names the skill {other}, which is not here"
        );
      }
    }
  }
}
