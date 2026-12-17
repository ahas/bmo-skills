//! The rules the skills carry for every job that loads them. A skill that lost one of these passages
//! would leave its rule read by nobody, so each is held here by the passage itself. Each test is named
//! after the case of the source tree that held the same passages (`docs/inventory.md`, 「Tests」).

use crate::support;

use support::{holds, lacks, skill, skill_flat};

#[test]
fn closes_a_job_on_the_review_s_turn_and_checks_the_work_by_machine() {
  let closing = skill_flat("bmo-closing-a-job");

  holds(
    "bmo-closing-a-job",
    &closing,
    &[
      "The close is a turn the review hands you",
      "it runs no suite",
      "You never deploy",
      "Verifying your work is yours",
      "never by reading a screenshot",
      "Nothing a check could settle is reported unchecked",
      "Ending with none is the ordinary ending",
      "run `bmo job done`",
      "`bmo job stop-here <id>",
      "No job raises a row.",
      "Left never proposes, suggests or defers an improvement",
      "load `bmo-ux-design-rules` again at the end",
      "it declares no check step the testbed already runs",
    ],
  );
  lacks(
    "bmo-closing-a-job",
    &closing,
    &[
      "the close runs the suite once",
      "put the change live",
      "the deploy job",
      "STRUCTURE.md",
      "bmo todo",
      "--unfinished",
    ],
  );
}

#[test]
fn the_workers_own_rules_stand_in_the_workers_own_texts_and_the_skill_says_where_each_rule_belongs() {
  holds(
    "bmo-docs-conventions",
    &skill_flat("bmo-docs-conventions"),
    &[
      "The worker's own rules stand in the worker's own texts, whatever repository the work is in",
      "hold that repository's own business",
      "A worker rule is never copied into a repository's document",
      "ask whether a worker in another checkout, doing other work, needs it",
    ],
  );
}

#[test]
fn the_restructuring_passes_are_found_by_the_owners_words_for_the_work_and_skipped_where_nothing_is_restructured()
 {
  holds(
    "bmo-code-design-patterns",
    &skill_flat("bmo-code-design-patterns"),
    &[
      "and reviewing a design mean the same",
      "Never start at a later pass and never reorder them.",
      "A change that restructures nothing reads none of the three.",
    ],
  );
}

#[test]
fn the_warm_prefix_skill_gives_a_job_the_launch_line_its_item_needs_and_what_a_warm_document_costs_to_edit()
{
  holds(
    "bmo-warm-prefix",
    &skill_flat("bmo-warm-prefix"),
    &[
      "changes that line as part of the item",
      "never worked around with a second road beside the one it should have had",
      "the whole of the change goes in one commit, once",
      "A document in a running session's system prompt",
      "It is expensive to edit.",
      "writes them once",
    ],
  );
}

#[test]
fn and_the_workers_beyond_the_checkout_skill_carries_the_same_rule_from_its_own_side() {
  let beyond = skill_flat("bmo-beyond-the-checkout");
  holds(
    "bmo-beyond-the-checkout",
    &beyond,
    &[
      "Ownership is settled by the domain the work serves**, never by the directory a file lands in",
      "belongs to the repository whose service it stands up",
      "even though not one byte of it is written inside the checkout",
    ],
  );
  lacks(
    "bmo-beyond-the-checkout",
    &beyond,
    &["A job works only inside the repository it runs in"],
  );
  holds(
    "bmo-closing-a-job",
    &skill_flat("bmo-closing-a-job"),
    &["Work the domain rule of the `bmo-beyond-the-checkout` skill gives a repository"],
  );
}

#[test]
fn with_the_estate_to_be_read_rather_than_remembered_and_no_credential_of_its_own() {
  holds(
    "bmo-beyond-the-checkout",
    &skill_flat("bmo-beyond-the-checkout"),
    &[
      "The estate is written down and you read it rather than remember it",
      "the platform's infrastructure repository, which the standing rules name, its `CLAUDE.md` first and then the document under its `docs/`",
      "none of it is copied here",
      "A key, a token or a password never appears in a document or in a report",
      "The permission is bounded by the service it was given for",
    ],
  );
}

#[test]
fn the_rules_only_some_jobs_meet_stand_in_skills_of_their_own_each_saying_when_it_is_read() {
  holds(
    "bmo-asking",
    &skill_flat("bmo-asking"),
    &[
      "`bmo job ask --item <id>",
      "Each holder has a minute, and nothing lengthens it.",
      "it exits 1, prints nothing on stdout and closes the question unsent",
      "An acknowledgement is written on the question and handed to nobody, so it wakes nobody",
      "`bmo artifact doc --title",
      "a question or a closing that carries such an address is refused",
      "A document with a narration is handed over only once its sound is kept",
    ],
  );
  holds(
    "bmo-tools-researching-and-benching",
    &skill_flat("bmo-tools-researching-and-benching"),
    &[
      "Use before the first step of any item that measures, compares, tunes or researches",
      "**1. The maker's material first.**",
      "The work stops only when no option a job can try now is left",
      "Never `bmo job ask` between options the job can try",
      "**It is reported only once its voice is ready.**",
      "**The job releases it before it reports:**",
    ],
  );
  holds(
    "bmo-code-test-writing",
    &skill_flat("bmo-code-test-writing"),
    &[
      "A test never waits on the real clock.",
      "A test that starts a process takes it down itself",
      "A check another test already makes is not made again in another file.",
    ],
  );
  holds(
    "bmo-beyond-the-checkout",
    &skill_flat("bmo-beyond-the-checkout"),
    &["`bmo job borrow <repository>`"],
  );
  holds(
    "bmo-code-boundaries",
    &skill("bmo-code-boundaries"),
    &["## A list a person edits is a table"],
  );
  holds(
    "bmo-code-refactoring",
    &skill_flat("bmo-code-refactoring"),
    &[
      "It also carries the rule that a name never becomes a wrong name later",
      "- **A name is chosen so that it never becomes a wrong name later.**",
      "If the name would mislead them, it is a wrong name already.",
      "the code reads it from its source",
      "3. Leave no alias on the old name",
    ],
  );
  holds(
    "bmo-code-clean",
    &skill_flat("bmo-code-clean"),
    &["「Names that stay true」 is that rule and its test."],
  );
}

#[test]
fn the_design_rules_carry_the_sweep_the_closing_skill_sends_a_job_back_to() {
  holds(
    "bmo-ux-design-rules",
    &skill("bmo-ux-design-rules"),
    &[
      "## Sweeping a screen before the work is closed",
      "Sweep only the screens this change built or touched",
      "Fix what the sweep finds in the same pass",
      "A place left unmet is named,",
    ],
  );
}

#[test]
fn the_three_restructuring_skills_each_name_the_order_and_their_place_in_it() {
  holds(
    "bmo-code-design-patterns",
    &skill_flat("bmo-code-design-patterns"),
    &[
      "## Where this pass sits",
      "design patterns, then refactoring, then clean code",
      "The order is by reach",
    ],
  );
  for (name, place) in [("bmo-code-refactoring", "Second of three"), ("bmo-code-clean", "Last of three")] {
    let body = skill_flat(name);
    holds(
      name,
      &body,
      &[
        "## Where this pass sits",
        &format!("{place}: design patterns, then refactoring, then clean code"),
        "`bmo-code-design-patterns` 「Where this pass sits」",
      ],
    );
    lacks(name, &body, &["The order is by reach"]);
  }
}

#[test]
fn a_skill_a_person_asks_to_add_is_personal_unless_they_plainly_say_built_in() {
  let find = skill_flat("bmo-tools-find-skills");

  holds(
    "bmo-tools-find-skills",
    &find,
    &[
      "A skill a person asks to add is their personal skill by default,",
      "the chat agent saves with `bmo/skill_put`",
      "names the save in its report, with the skill it found, as the chat agent's step",
      "only when that person plainly says so,",
      "A refused personal save is told to the person,",
      "never made built-in instead",
      "adopted as above (personal by default), never installed",
      "suggest a personal skill of the person's for it",
      "Nothing is installed or updated through it here.",
      "`~/.claude` is left alone",
    ],
  );
  lacks(
    "bmo-tools-find-skills",
    &find,
    &[
      "suggest a skill of the bmo-skills repository's own",
      "it is written into this repository as above",
    ],
  );
}
