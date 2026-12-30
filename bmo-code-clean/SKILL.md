---
name: "bmo-code-clean"
bundle: coder
version: "2.9.0"
description: "Read before designing, writing or changing code: standing principles (no admin special case, hostile permissions, no unasked fallback) and the last line pass, also for readability or Rust."
---

# Clean Code — The Line Pass

- **Two parts:** what every change to code keeps, written or refactored, which is read before the first
  line is written (「The size of a function」, 「What a change never decides alone」, 「Every permission is
  hostile」, 「No administrator is special-cased」, 「Nothing is built for one」, 「The standing principles」),
  and the line pass of a refactoring, which runs where the next section says.

## Where this pass sits

- **Last of three: design patterns, then refactoring, then clean code.** The order, why it runs by
  reach, and the rule never to start later or reorder are in
  `bmo-code-design-patterns` 「Where this pass sits」. This pass, the narrowest, settles a name, a line, a
  comment, a signature.
- **It is also run on its own:** reading existing code for readability, reviewing a diff, or
  finishing a change that needed no restructuring is this pass alone, and skipping the first two is
  correct there.

## How to hold these rules

- **Trade-offs, not laws.** Every principle has a harm when overdone, which its reference entry
  names beside it. The 150-line ceiling of a function (「The size of a function」) is not traded.
- **Numeric rules are signals, never gates,** the 150-line ceiling of a function alone excepted. An
  argument count or one assertion per test says "look here", not "split this"; mechanically small
  functions are shallow, their logic entangled across them.
- **A code file is comfortable at 600 to 800 lines, and past 2,000 it gets bad to read and change.**
  Aim at 600 to 800 when writing new code. Neither number is an absolute cap: a somewhat larger file is
  left alone, and one far past 2,000 or growing steadily is split. Never split just to reach a number,
  and never reject a change for the length alone. Generated files and code vendored from elsewhere
  don't count.
- **The measure is the reader's load:** how much a developer must hold in mind to change this, and
  how plainly it is shown. A deep module, a simple interface over much hidden work, beats many
  shallow ones.
- **Principles mean what they first meant,** narrower than the folklore: single responsibility is
  one actor's reason to change, not "one thing"; DRY is about knowledge, not text; YAGNI is about
  speculative features, not refactoring or tests.
- **Where a rule and the codebase's own idiom disagree, follow the code around it** and report the
  disagreement. Long functions around it are no idiom to follow past the 150-line ceiling.

## The size of a function

- **The smaller the better: usually no more than 80 lines, and never more than 150,** however large the
  work. 80 is the usual size; 150 is a ceiling. The testbed's `function-length` check refuses a change that
  adds a function over 150 or grows one past it, and the ceiling holds too where the check cannot see:
  C++, C#, Kotlin, Lua, a function written inside a macro invocation, a Rust or Swift closure bound outside
  a function, a Python `lambda`.
- **Why:** thinking how to make a function smaller shows work that need not be done, work done twice and a
  better structure, and the optimisation comes from that. The number is what starts the thinking.
- **What is counted:**
  - The lines from the signature to the closing line, without the attributes, decorators and doc comments
    before it. Blank lines and lines holding only a comment, a Python docstring among them, do not count.
    Lines the formatter wrapped do.
  - A function is a function, method, constructor or accessor, each arm of a `macro_rules!` macro and, in
    TypeScript and JavaScript, a function value bound to a name or passed to a call.
  - An inner function or closure counts in the outer one; only the outermost is measured.
  - A test is held to the same ceiling. A `describe` callback is no function: each one inside is measured
    by itself.
  - Generated files, code under `vendor`, `vendored`, `third_party`, `fixtures/` or `node_modules/` and a
    submodule's are left out.
- **Think in this order before writing:**
  1. Say what it does in one sentence, and take out what need not be there: a value read twice, loops that
     can be one, a branch nothing reaches, work an existing function or library already does.
  2. Turn repeated branches or calls into a data table.
  3. Settle what is inline: a helper called once whose body says no more than its name, and steps that must
     not come apart, such as taking a lock and its critical section.
  4. Use a macro only for repetition no function or generic can express. An arm counts as a function, so a
     macro is no place to hide a long body.
  5. Split what remains where the stage or the level of abstraction changes and few values cross, and name
     each part by what it does. Where many values or shared state would have to be passed, the cut is in the
     wrong place: gather the state into a type first.
  6. Count again. Past 80 there is a reason it has to be one piece; past 150, go back to 1.
- **A cut made for the number breaks the rule too:** a `part2`, or a function called once that takes a
  string of arguments.
- **A function already past 150 is not grown** by a change that touches it; what is added goes into a new
  function.
- **A review holds code to the same:** these numbers, this count, and no cut made for the number alone.

## How the pass runs

1. Read the unit top to bottom as a reader who has never seen it.
2. Walk the checklist over what the change actually touched.
3. Fix what you find in the same pass; a rule you can meet is never left for somebody else.
4. Where a rule cannot be met, or meeting it would do the harm its entry warns of, say where and why.
   The 150-line ceiling is no such rule: it is met.

## The checklist

Each area's demand, broken shape, overuse and exceptions, and TypeScript form are in
`references/principles.md`; the TypeScript forms with the most leverage in
`references/typescript.md`; a Rust crate's layout, its lint standard and its Rust forms in
`references/rust.md`, read before writing or reviewing Rust.

- **Names** — intent-revealing, pronounceable, searchable; one word per concept; constants for magic
  values fixed by their nature; no encodings or repeated context; not so long they read awkwardly. A
  name says what the thing is, never a fact that can change — the `bmo-code-refactoring` skill's
  「Names that stay true」 is that rule and its test.
- **Functions** — the size 「The size of a function」 sets; one job at one level of abstraction; few
  arguments, no flag arguments; no hidden side effects; command or query, not both; return values, not
  output arguments. Tightly bound steps stay together, within the ceiling.
- **Comments** — what code can say is said in code; redundant, stale and commented-out code is
  deleted. Kept: intent, a warning of a consequence, an interface's contract the signature cannot
  give — format, ordering, behaviour on duplicates, side effects, argument limits.
- **Formatting** — top to bottom; related code close; variables near their use; callers above
  callees; the formatter settles the rest.
- **Objects and data structures** — objects hide data and expose behaviour, data structures expose
  data and carry none; no hybrids. Chains through service objects are the smell, through plain data
  not.
- **Error handling** — never swallow an error; expected failures as values, invariant breaks and
  unrecoverable faults as thrown `Error`s; no `null` passed around; no second path standing in for a
  failure (「What a change never decides alone」).
- **Boundaries** — wrap outside code; parse outside input once at the edge; never assert an outside
  shape with `as`.
- **Tests** — fast, independent, repeatable, self-validating, timely; one concept each; names read
  as requirements.
- **Classes and modules** — small, cohesive, one actor's reason to change; a base knows nothing of
  what derives from it; a module of exported functions often serves where a class would.
- **Concurrency** — kept apart from other code; shared state minimised; every promise awaited,
  returned or explicitly voided.
- **Design heuristics** — configurable data at a high level, without over-configurability; value
  objects; no negative conditionals; leave the code cleaner than found.

## What a change never decides alone

- **No functional fallback is built without the owner's consent.** A second path that takes over when
  the first fails (another source, a value the code makes up, a guessed answer, a looser rule, a retry
  against something else) hides the failure and decides in the owner's place. Without consent the code
  fails plainly where the first path fails and says what is missing.
- **A default the owner has set is that consent.** A default value stated where the owner decides it, in
  the request, a document, the configuration or the code's declared defaults, is the owner's word to use
  that value in that case, and the code uses it without asking again. Only a value nobody set, invented
  by the change for a case it does not know, is the fallback above.
- **The other fallback the owner has allowed is a supply road:** an agent's roads stand in a list, and a
  person's own account supply follows that person's supply order; in both, a later road answers only where
  those above it cannot answer for a clear reason. Only a declared default and a supply road remain; no
  other fallback is taken as allowed by likeness to these.
- **A fallback met in the code a change touches is removed in that change,** unless it is a declared
  default or a supply road. It is never left because it was there before.
- **Where the work needs a decision, nothing goes on without consent.** A choice the request, the
  documents and the code around it do not settle (a behaviour, a data shape, a trade-off, what to do
  when something is missing) is asked first, and no work goes on until the answer: not the step that
  depends on it, not a guess, and not a version built for now to be changed later.

## Every permission is hostile

- **Permissions follow the mode the service's start-up configuration names.** A service runs in one of
  two modes, stated there: service mode, attached to the BMO web console, and standalone mode, used on
  its own under any harness with a personal configuration. The rules below hold in service mode;
  standalone mode checks no permission at all.
- **No mode is ever guessed.** A configuration that names no mode, or names one that is not known, stops
  the start and says the mode is missing. Nothing falls from service mode to standalone mode: not when
  the console cannot be reached, not when a read fails, not on any other failure (「What a change never
  decides alone」).
- **In service mode, what is not explicitly allowed is denied.** Access, an action, a caller, a scope, a
  feature: a permission exists only where something grants it in so many words, and everything else is
  refused.
- **Doubt refuses.** A value that is missing, a read that fails, a policy that cannot be parsed and a
  check that cannot decide each end in refusal. None ends in allowing, in a looser rule, or in going on
  as if the permission were granted.
- **A permission's default grants nothing,** and a refusal says which permission was missing, so it can
  be granted where it belongs.
- **An allowance the design makes is a relation tuple the install creates.** Access that was always meant
  to be allowed is not a branch in the code or a looser default; it is a relation tuple, written by the
  install, and what no tuple grants is not allowed.

## No administrator is special-cased

- **Service code does not tell an administrator from anyone else.** No branch on an `is_admin` column, an
  `Owner-Role` header, an `is_superuser` check or a comparison with a role name; every caller is asked
  the same relation check.
- **That an administrator can create, read, change and delete every resource is written once, in the
  relation rules:** an `admin` of `platform:root` passes every check. The code holds nothing of it.
- **"Can handle everything" is not "shows as mine."** A view of your own (your usage, your Bmos, your
  settings) lists only what you own, an administrator included.

## Nothing is built for one

- **Default behaviour is tailored to no single one:** a person or organisation, a country or language, a model
  of any kind (language, voice, translation, image) or its maker, a machine or operating system, a messenger.
  This holds for code, shipped prompts, policy files, seeds and declared defaults alike.
- **Any model can be replaced by another of its kind through a setting alone.** The structure rests on the
  contract of the kind, never on one model's habit or limit. A limit the work needs is read from that model's
  own declaration.
- **One way covers every case, the one nobody listed included.** A rule or table that grows by one entry for
  each language, app or model is replaced by that one way.
- **Tuning for one is a setting laid over the default:** changed without touching code, kept across an update,
  reaching only whoever set it. The general behaviour with no such setting is the declared default, not a
  fallback.
- **The particular is allowed here, and only here:**
  - The member that owns one outside thing: a messenger's connector, a model provider's client or its own
    prompt text, an operating system's install step. It holds only what that outside thing forces, and common
    code never asks which member it is talking to (`bmo-code-boundaries`).
  - Plain data that is one row per case by nature, such as a language pack or a maintained library's locale
    data. A case without a row still works.
  - A setting's value, and test input.
- **The test:** put in a user, language, model or machine nobody named. It works with no change to common code;
  at most a new member brings its own files.
- **General is not speculative:** the default assumes nobody; it does not ask for extension points built ahead
  (YAGNI, `references/principles.md`).
- **A `notice:` of the `tailored` check is judged by this section:** the line moves to a setting or an owning
  member, or the report names which allowed place it stands in.

## The standing principles

- **SOLID, DRY, KISS, YAGNI, the Law of Demeter, Tell Don't Ask, command-query separation, least
  astonishment, and parse, don't validate with illegal states made unrepresentable** — each with its
  demand, its limit when overdone and its TypeScript form in `references/principles.md`.
  Duplication is far cheaper than the wrong abstraction.
- **What settles what is written at all,** in the same file: one implementation per piece of logic,
  built for WebAssembly where another runtime needs it rather than written again in its language; the
  maintained library first for anything standard; and markdown for people, structured data for
  whatever a program reads.
- **Held as direction rather than verdict:** composable, simple in the Unix sense, predictable,
  idiomatic, domain-based.

## What this pass hands on

- The lines finished, and where a rule was not met, the place and the reason. A reason does not excuse
  a function added or grown past 150 lines.
