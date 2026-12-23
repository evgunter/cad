---
name: cad-working-style
description: How Ev works on the CAD project — discuss/ratify in DESIGN.md before implementing; how docs, comments and memories read
metadata:
  type: feedback
---

**Discuss, ratify, commit.** Design decisions are refined through Ev's
pushback, then ratified into `docs/DESIGN.md`. Keep the doc synced with
every settled point. For a question that is really open, propose, with a
firm recommendation and honest counterarguments, and do not decide
alone. Prefer a structural solution to an escape hatch: Ev leaves out
fallback variants on purpose, as a design challenge. Fail loud, always.
See [[ev-profile]].

**A living doc states the PRESENT design only.** No history (the logs,
PR descriptions and git have it), and no reference to what is not
planned. A *Not yet* with its tracker row (`CLAUDE.md`, "Working style")
is part of the present state. When you retire a mechanism, a one-line
pointer at the PR is enough.

**A rule stands with the principle that it follows from.** Something
phrased as an exception usually follows from the same principle once
that is stated.

**Writing a memory** (Ev, 2026-08-18). `MEMORY.md` is read in every
session and its pointers are followed, so a memory costs something each
time. It has to pass two tests:

- **Is it unnecessary?** If deleting it would cost little, delete it:
  the obvious, the repetitive, what CI or a script already enforces, and
  any guard against a CHEAP failure. Nothing here is deployed, so main
  going red and being caught on the next PR is barely an issue.
- **Is it harmful?** If following it is worse than having no rule,
  delete it: a ceremony that costs more than it buys, or a shaky
  heuristic tied to a destructive act.

For what survives:

- **Be concise.** A rule is one imperative line, and the incident that
  earned it is not part of it.
- **No history.** What was tried, retired or superseded is in git.
- **No live counters** (ordinals, versions, status) and **no
  measurements.** A second copy is stale once it is written. Point at
  the one place that holds or re-takes the number.

**A code comment** (Ev, 2026-08-21) stays only if something would go
wrong without it: what a caller must uphold, why a match is exhaustive,
why an API is private, why a panic path is absent, what a refusal means,
a hazard that the code does not show. A style pass that finds a smell
and NARRATES it in place has not fixed it.
