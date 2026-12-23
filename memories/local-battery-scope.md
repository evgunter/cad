---
name: local-battery-scope
description: Verify whichever way is faster, locally or on hosted CI, and only once — a local run that covers the gate counts; committed measurements come from hosted CI only
metadata:
  type: feedback
---

**The principle (Ev, 2026-12-23): hosted CI is there to speed you up.
Where a local run is faster, it is always preferred, and it counts.** A
change is verified once, not both ways. The rule lanes follow, and what
a local run has to cover to stand in for the gate, is section 2 of
`docs/prompts/implementer-discipline.md`.

**Which is faster is the whole calculus, and it moves.** Hosted rows run
in parallel on GitHub hardware, while the same rows locally serialize
behind one box's cores, and a cold local build alone can outlast the
hosted gate. Against that, count the wait for a runner
(`python3 scripts/ci-busy.py queue`) and whether the box is otherwise
idle, as a lane's own cloud session often is.

While iterating, before the change is ready to verify:

- Feature work: the touched-crate suites at default ε (their Interval
  lane rows included — every build compiles them). That is the
  standard implementer brief.
- Cross-cutting mechanical sweeps: "touched crates" ≈ the workspace and
  per-suite failure probability is tiny — workspace `cargo check` + the
  unit's own self-test + a spot suite per converted-site class.
- A KNOWN gate failure: always reproduce locally first; the red→fix→
  re-push loop is fast precisely because the reproduction is targeted.

Running the gate locally "to be safe" and then waiting for it on CI
as well: never. That is the same check paid for twice.

**Committed measurements come from hosted CI only.** A timing or a
rendered frame is worth nothing without the box that produced it, so
one reproducible box class produces every committed number and every
sample carries its own environment block; local runs read that history
and report against it, and are never committed
([[freecad-render-lane]]). Where an exact deterministic counter exists
(predicate decision counts, cell counts), reach for it before a
stopwatch.

**How to apply:** when writing an implementer brief, pick the local
scope by asking what failures are LIKELY for this change shape and what
runs surface them in minutes — write that, and say which of the two
verifies the finished change. Do not enumerate rules; apply the
principle. Related:
[[agent-lane-operations]], [[cad-working-style]].
