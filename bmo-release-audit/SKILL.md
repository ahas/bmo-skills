---
name: "bmo-release-audit"
bundle: worker
version: "1.0.0"
description: "Read before every BMO release and when an item asks for the release audit: what breaks each of the three principles (no admin special case, hostile permissions, no undesigned fallback), the sweep, and the report every audit must file."
---

# Release audit

## When to read it

- **Before every BMO release, and in every stage of an item that asks for the release audit:** the plan, the
  work and the verification.
- **It audits three principles,** one section each below. `bmo-code-clean` holds the same principles for the
  moment code is written; a worker run cannot load it, so each axis's test stands here whole.

## No administrator is special-cased

- **The test:** does any code behave differently because the caller is an administrator? An administrator is an
  `admin` of `platform:root`.
- **A violation:**
  - A branch on an `is_admin` column or flag, an `Owner-Role` header, an `is_superuser` check, or a comparison
    with a role or group name, in a service, a client or a script.
  - A query that drops its owner filter for an administrator, or a second code path or endpoint only an
    administrator takes.
  - A role copied into a token or a header so that another service can branch on it.
- **Not a violation:**
  - The relation rules saying that an `admin` of `platform:root` passes every check: the one place it is written.
  - A relation check asked the same way of every caller.
  - A list of everything, offered to whoever the relation check lets through.
  - A view of your own (your usage, your Bmos, your settings) that lists only what you own, an administrator
    included. "Can handle everything" is not "shows as mine"; a view of your own that shows an administrator
    everything is the violation.

## Every permission is hostile

- **The test:** in service mode, does anything pass that no relation tuple grants?
- **A violation:**
  - A start-up configuration that may name no mode, or a mode that is not known, and is read as one; a third
    mode.
  - A fall from service mode to standalone mode on any failure: the console unreachable, a read failing, a
    policy that cannot be parsed.
  - Standalone mode checking a permission, or service mode skipping the check on any path, an endpoint, a job or
    a background task included.
  - A permission whose default grants, an allowance on a missing value, an error or a doubt, and an access that
    is not named by any relation yet passes.
  - A refusal that does not say which permission was missing.
- **A designed allowance is a relation tuple the install creates.** An access the design means to allow is a
  violation where it stands as a code branch or a looser default, where its tuple is added by hand after the
  install, and where its tuple does not exist. It is none where the install writes the tuple and what no tuple
  grants is refused.
- **Not a violation:** standalone mode checking no permission at all; that is its definition.

## No undesigned fallback

- **The test:** where the first path fails or is missing, does a second one take over, and is that second one a
  declared default or a supply road?
- **Allowed, and only these:**
  - A declared default: a value stated where the owner decides it, in a request, a document, the configuration
    or the code's declared defaults.
  - A supply road: an agent's roads, in the order its list gives, or a person's own account supply, in that
    person's supply order. A later road answers only where the roads above it cannot answer for a clear reason.
- **A violation** is every other second path:
  - Another source, a value the code makes up, a guessed answer, a looser rule.
  - A retry against something else.
  - An old setting name read when the new one is missing, a built-in address or a value taken when the
    configuration is empty, an error caught and turned into a default.
  - A supply road that takes over on any failure rather than for a clear reason.
- **Not a violation:** a retry of the same call against the same target.

## How to audit

- **A search is a lead and never the finding.** Search for the branches, headers, flags, defaults and catch
  blocks the three tests name, then read the code each hit stands in and judge it by the test.
- **Read the three places the verdicts rest on:** the relation rules, the install steps that write tuples, and
  every declared default.
- **Cover every repository the release holds.** One outside the checkout is reached as
  `bmo-beyond-the-checkout` says.
- **The sweep:** remove each violation in the repositories the item reaches and move each designed allowance into
  a tuple the install creates, writing the code by `bmo-code-clean`. A violation in a repository the item does not
  reach stays in the report, with why.
- **A judgement the code and the documents do not settle** (whether an access is designed, whether a value is a
  declared default) is asked as `bmo-asking` says, before the step that depends on it.

## The report

- **Every audit files one,** also where it found nothing, as a document for the owner as `bmo-asking` says.
- **It holds, in this order:**
  1. For each of the three axes, the list of violations: repository, file and line, what the code does, and the
     commit that removed it or why it remains. An axis with none says there are none.
  2. Every designed allowance, written as its relation tuple, and whether the install creates it.
  3. Every declared default that remains, with where it is declared and its value (a secret by its name, never
     its value), and every supply road that remains.
  4. What was not read, and why.
