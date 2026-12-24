# CI and merging

Read this before you verify a change or merge one, as an implementer or
an orchestrator.

## CI is a tool, not a ritual

**It gives you information. Where you already have the information, or a
run would not give it to you, you do not need the run** (Ev, PR 10453,
2026-12-24). What follows from that today:

- **One verification is enough, local or CI** (Ev, 2026-12-23). Starting
  both is fine, since you may not know which will finish first, and they
  may cover different things. Once you know what you need to, do not wait
  for the rest.
- **If the tests are not paying, skip them, merge, and fix what breaks.**
  The usual case is a PR that keeps conflicting with main, so that each
  run is out of date before it ends. See that it compiles, and merge.
- **Merging is your judgement** (Ev, 2026-11-22). A check that is running
  or queued is no reason to wait where the risk is low. A change to docs,
  comments or renders on a green head merges at once.
- **What you break on main, you fix first.** A red that main already had
  does not block you.
- **Run more where you expect it to find something**: a slow test,
  another ε, a demo.

## What runs where

| Where | What runs |
|---|---|
| `ci.yml`, the gate | lint, and what your diff is likely to break: the fast tests of the crates that it touches, the slow tests that it edits, and the other ε rows and subjects (viewer, Python, demos, tools) that it touches. Not on a draft PR |
| `closure.yml` | the fast tests of the crates that depend on those. No reason to wait: a red that comes after your merge is filed for you |
| `nightly.yml` | everything. A red nightly is a red main, and an orchestrator assigns the fix |
| `probe.yml` | one job, with the tests that you name, on any branch |

**A test that costs 0.25 s or more, run alone, goes into the slow set**,
the `ci` filter of `.config/nextest.toml`, so that the gate stays quick.

## Runners

**Runners are a budget, and how sparing to be follows how short they are**
(Ev, 2026-09-28 and 2026-12-23). `python3 scripts/ci-busy.py status` says
which mode is on:

- **Normal**: mark a PR ready whenever its gate would tell you something.
- **Mindful**: keep a PR in draft until its review is in and its fixes
  are pushed.
- **Busy**: as in mindful, and prefer a local run. `closure.yml` is off,
  so run the tests of the dependents that you could break as well.

Any orchestrator changes the mode, by a one-word PR that merges at once.
Turn busy on when PR jobs wait a median of more than about 10 minutes for
a runner (`ci-busy.py queue`). Step down one mode at a time, once nothing
queues, and to normal only if the runners would keep up with nobody
holding back (`demand`).
