# Boundary

What this repository offers the other units, how each of them receives it, and what each skill calls on
another unit. What is not here is internal and may change in any release.

## What this repository is

- **A data repository with one tool:** the skills, one folder each (`format.md`), the bmo-worker plugin's
  manifest, and the `bmo-skills` binary that places them. It runs no server, exposes no API and depends on
  no other repository.
- **No unit's code reads this repository or its paths.** A consumer receives the skills as a copy the
  `bmo-skills` binary places in that consumer's own tree. The copy is a step of the consumer's own build:
  bmo-agency places from this repository's `origin/main` as the checkout beside its own fetches it,
  bmo-research from the checkout beside its own as it stands, and either takes the folder `BMO_SKILLS_DIR`
  names instead. This repository's testbed declaration declares no deployment of its own.

## The `bmo-skills` binary

One binary, whose first word is the verb. Every verb reads the skills from the folder `--from` names, the
current directory where it is left out, and every line it prints is English.

### `list`

```
bmo-skills list [--json] [--from <root>]
```

- Prints one line per skill folder, in name order: the name and the bundle.
- **`--json`** prints one array instead, one object per skill: `name`, `bundle` and `files`, the folder's
  file paths relative to it, in order.

### `place --bundle`

```
bmo-skills place --bundle worker|coder|producer --into <dir> [--from <root>]
```

- Writes the bmo-worker plugin into `<dir>` in Claude Code's standard plugin layout: the manifest at
  `.claude-plugin/plugin.json`, and every skill of the bundle named at `skills/<name>/`, each file of
  its folder byte for byte. Nothing else stands in `<dir>` afterwards.
- `<dir>` is replaced whole, and only where it is absent, empty, or an earlier placement: a directory whose
  `.claude-plugin/plugin.json` names the plugin `bmo-worker`.
- Prints one line naming how many skills it placed and where.

### `place --skill`

```
bmo-skills place --skill <name> --into <dir> [--from <root>]
```

- Writes the one skill's folder at `<dir>/<name>/`, each file byte for byte; `<dir>` is made where it is
  absent, and nothing else in it is touched.
- `<dir>/<name>` is replaced only where it is absent, empty, or an earlier placement of that skill: a folder
  whose `SKILL.md` names it.
- Prints one line naming the skill and where it went.

### Placing

- **A placement is built beside its target and swapped in,** so a reader never sees half a bundle, and a
  placement that fails leaves the target as it was.
- **Every skill is read before anything is written.** A folder without a readable `SKILL.md`, a name that
  differs from its folder, or a missing or unknown bundle fails the verb, naming the folder.

### Exit codes

| Code | Meaning |
|---|---|
| 0 | Done |
| 1 | Failed: a skill that does not read as `format.md` says, or a write that did not go through; the line names it |
| 2 | Refused: words that do not read, a skill name with no folder, or a target that is neither absent, empty nor an earlier placement; nothing is written |

## The manifest

- **The plugin is named `bmo-worker`,** and every skill of any placed bundle is called as
  `bmo-worker:<name>`.
- **Its version is a placeholder that never moves;** the set's version is the release tag (「Versions」).
- **Its licence is `MIT`,** the repository's, stated in the manifest beside the root `LICENSE`.
- **It names no skill folder,** since a placement puts the skills in the standard layout's own folder.

## Who receives what

| Consumer | What it receives | From where | How it reads it |
|---|---|---|---|
| bmo-agency | the `worker`, `coder` and `producer` bundles, and single skills | its own plugin directories, placed with `place --bundle` and `place --skill` at its build | each line hands its directory to Claude Code as the plugin; its prefix digest reads the manifest and every `skills/<name>/SKILL.md` |
| every general job worker | the `worker` bundle | the agency's worker plugin directory, through its launch line | Claude Code lists the skills to the job, and a job whose line shows no listing reads them at the skills path its trailer names |
| a coder's run | the `coder` bundle and five of the `worker` skills | the agency's coder plugin directory, through its launch line | its coding and design work reads those skills |
| a producer's run | the `producer` bundle and every `worker` skill | the agency's producer plugin directory, through its launch line | its video work reads those skills |
| a scout's and a verifier's run | the `worker` bundle's manifest and the `worker` skills the agency chooses for the role | the agency's plugin directory of that role, through its launch line | its planning or review reads those skills |
| bmo-research | the research skills its runner names: every `bmo-research-…` skill and `bmo-docs-plain-writing` | its own deploy tree's `prompts/skills/`, each placed with `place --skill <name>` for every name `bmo-research skills` prints, at its build | its runner composes a run's instructions of the skills' bodies, and its tool's two skill readers answer one whole |
| the chat agent's sessions | the research skills | bmo-research's placed copy, through the tool `research/skill` the chat line's `research` namespace carries | the tool's description names each skill with the kind of request it binds; the chat agent reads the one that fits, with the asker's own rule for it, before it answers such a request itself |
| gates | none | | |

A consumer that keeps a skill's name in its own text or policy relies on that name: renaming or removing
a skill is a major change (「Versions」).

## What each skill calls on another unit

A skill reaches another unit only through words it tells a job to run or to read. A `bmo` command is bmo-cli's,
which hands it to the unit that serves it, as bmo-cli's own boundary document states: `job ask`, `job
stop-here` and `job add` go to bmo-job; `job borrow`, `job done` and the document reload to bmo-agency;
`artifact doc` to bmo-artifact; `brief-attach` to bmo-voice; `check` and `cargo` to bmo-testbed. A skill
that calls no other unit has no row.

| Skill | What it calls | The unit that answers |
|---|---|---|
| `bmo-asking` | `job ask`, both to ask and to answer a talk; `artifact doc`; `brief-attach` | bmo-job; bmo-artifact; bmo-voice |
| `bmo-beyond-the-checkout` | `job borrow`; the report's 미결; the checkout's own `CLAUDE.md`; the platform's infrastructure repository | bmo-agency; the job's supervisor; the checkout; outside every unit |
| `bmo-closing-a-job` | `job done`; `job stop-here` and `job add`; the close and the suite it runs; the testbed declaration's check steps and the static and change checks that make a Cargo step redundant; the document reload | bmo-agency; bmo-job; bmo-job; bmo-testbed; bmo-agency |
| `bmo-code-korean-out` | `check korean` and its `--settle`; `check quick`; `cargo clippy` and `cargo fmt`; the language pack and its document | bmo-testbed; bmo-testbed; bmo-testbed; bmo-web |
| `bmo-docs-eli5` | `artifact doc --html` | bmo-artifact |
| `bmo-docs-plain-writing` | the chat agent's answer-shape rulebook; the send path's dash replacement | bmo-agency; bmo-agency |
| `bmo-open-source-audit` | `check`; the forbidden-names file and the audit records in the deployment's data folder; the umbrella repository's privacy scan | bmo-testbed; the deployment; the umbrella repository |
| `bmo-release-audit` | the relation rules, the install steps that write relation tuples and the declared defaults of the repositories a release holds; the report's document | the units that hold them; bmo-artifact |
| `bmo-research-deep-dives` | `web_fetch` | the web tools of the tool host's `web` namespace |
| `bmo-research-investment` | the site tools the task's catalogue lists | the web tools of the tool host's `web` namespace |
| `bmo-research-kinds` | `eye/see`; `web_search`, `web_fetch` and the site tools the task's catalogue lists; the voice that speaks the narration; `research/run`, the one way a research runs | bmo-eye; the web tools of the tool host's `web` namespace; bmo-voice; bmo-research |
| `bmo-research-products` | `web_fetch` and the site tools the task's catalogue lists; the chat agent's answer-shape rulebook | the web tools of the tool host's `web` namespace; bmo-agency |
| `bmo-research-restaurants` | `eye/see`; the asker's own rule, through `research/rulebook` in a run and `research/skill` elsewhere | bmo-eye; bmo-research |
| `bmo-research-routine` | the brain; the arbiter's card holds; the archive; the voice | bmo-brain; bmo-arbiter; bmo-artifact; bmo-voice |
| `bmo-tools-find-skills` | the skills.sh directory and its `npx skills` commands; `bmo/skill_put`, the chat agent's save of a personal skill; this repository's rule for writing a built-in skill | outside every unit; bmo-agency; this repository |
| `bmo-tools-researching-and-benching` | `job ask`; `artifact doc`; `brief-attach`; the brain's knowledge chunk on the compute nodes; a card's hold through its node's arbiter | bmo-job; bmo-artifact; bmo-voice; bmo-brain; bmo-arbiter |
| `bmo-ux-nuxt-ui` | the Nuxt UI MCP server's `search-components`, `search-composables` and `search-icons`; the launch line document that says which line carries it; the outside documentation sites it links | outside every unit, handed over by the agency's launch line; bmo-agency; outside every unit |
| `bmo-ux-wording` | bmo-web's `WORDING.md` at that repository's root and the console's Korean pack, which the guide names | bmo-web |
| `bmo-video-shotcraft` | `bmo/theater_file`; the video-shotcraft studio's own repository and its `tools/render-on-card.py`, which takes a card ticket | bmo-theater; outside every unit; bmo-arbiter |
| `bmo-warm-prefix` | the launch lines and the document reload | bmo-agency |

## Words other units match

The skills keep these exactly as written, since another unit reads them as written.

- **A report's strand marks,** read by the job's supervisor: `미결`, and the two marks that open each strand of one,
  `감독자 몫:` and `요청자 몫:`, each naming a part in the work and never a person or an agent.
- **The item states as bmo-web's console names them:** `재개 대기` and `중지`.
- **The names and the sections bmo-research composes a run of:** every research skill's name as its
  `prompts/runner.toml` names it; each heading it cuts a skill at, `Whether this rulebook applies at all` in
  every research skill but `bmo-research-kinds` and `bmo-research-references`, `The narration` and
  `The shape of the body` in `bmo-research-kinds` and `The review` in `bmo-research-deep-dives`; the
  structure lines a result writes
  (`ANSWERED:`, `TITLE:`, `RULE:`, `VERDICT:`, `SECTION:`, `UNCONFIRMED:` and the rest), which its document
  reader matches; and the line `THE ASKER'S OWN RULE:` its skill readers answer a person's own rule under,
  which `bmo-research-restaurants` names.
- **The command forms** of every `bmo` command in the table above, as bmo-cli and the unit behind it read
  them. A skill names each by the bare `bmo`, the entry point bmo-cli links onto `PATH`.

## Paths named as they stand

These paths stand in the skills literally, so what is behind each keeps it reachable:

- bmo-web's `WORDING.md` at that repository's root, the UI wording guide `bmo-ux-wording` sends a job to
  read and to grow; that repository keeps it by hand.
- `env/oss-forbidden-names` and `oss-audit/<repository>` under the deployment's data folder, and the
  umbrella repository's `tools/privacy-scan`, which `bmo-open-source-audit` reads.
- `studio/video-shotcraft` under a producer's own repository and that repository's
  `tools/render-on-card.py`, which `bmo-video-shotcraft` runs.

## Versions

The version is the set's, the git tag `v<version>` a release puts on the commit (bmo-chat's
`docs/conventions.md`, 「Versions」); no file here holds it, and the package's and the manifest's versions are
placeholders that never move. A change counts toward the next release as follows:

- **Major:** a skill renamed or removed, a skill moved to another bundle, a word another unit matches
  changed, or a change to the `bmo-skills` grammar, its exit codes or the fields of its JSON.
- **Minor:** a skill added, or a field added to the JSON.
- **Patch:** a skill's text changed, every name and matched word left as it was.
