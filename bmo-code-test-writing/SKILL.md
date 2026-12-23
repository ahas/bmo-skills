---
name: "bmo-code-test-writing"
bundle: coder
version: "1.2.0"
description: "Which test is worth writing, when a browser test is, and the rules it is written to: no real-clock wait, every process taken down, no check another test makes. Use before writing or changing a test."
---

# Writing a test

- **A test is paid for on every run of the suite after it**, so ask first whether it is worth
  writing, then write it to the rules below.
- **One run of a repository's tests aims at 5 minutes.** It is no absolute cap: somewhat over is
  tolerated, and a change is never rejected for that alone. Where a run is far past it or keeps
  growing, cut the slowest tests first.
- **A test worth writing guards a behaviour whose break would hurt**: login, rights, secrets,
  sending, saving, deleting, or logic others rely on. It never pins looks, wording or inner
  structure, and never checks again what another test already checks.
- **A browser test is written only for a flow whose break does serious harm** — login, rights,
  secrets, sending, saving, deleting — and only where a browser is needed to show it; it runs once,
  at one width. Everything else worth a test gets a fast one that starts no browser.
- **A failed browser test is mended from its own failure and run once more,** that test alone; no older
  code is stood up to compare with. Work split into parts runs its browser tests in the last part alone.
- **A test never waits on the real clock.**
  - Where the code under it waits on an interval or a deadline, the module owning the wait gives a
    seam — a parameter, or an environment override it reads itself — and the test sets it short, so
    what it checks still holds and only the seconds go.
  - A `sleep` standing in for a condition is replaced by a bounded wait on that condition.
- **A test that starts a process takes it down itself**, with everything that process started — a
  stand-in host, a fake CLI left sleeping, a resident program — since a descendant left running
  holds the file's output open and the suite waits on it as long as it lives.
- **A check another test already makes is not made again in another file.** A script's test checks
  what only the running script can show — its exit, its output, what it sends — and leaves the logic
  under it to the module's own tests.
