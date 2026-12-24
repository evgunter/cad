---
id: the-escalation-gate-reads-any-call-named-decide-as-a-band-decision
kind: issue
title: The escalation-question-marks gate reads any call whose name starts with decide as a band decision, so a function that decides nothing against a band must be renamed to pass
status: closed
opened: 2026-11-15
closed: 2026-12-24
priority: P3
cost: E
---


Filed by the BOXFINISH orchestrator from PR 6982 and its review.

**What happened.** `topo::props::quad_lane` gained a helper that reads
whether a rate's certified bracket lies wholly on one side of zero: a
comparison of an enclosure's bounds, no call to `decide`, no band. Its
author named it `decided_way` and
`scripts/gates/escalation-question-marks.sh` refused the file: the gate
matches a call spelled `decide…(…)?` inside a loop and takes it for a
band decision whose escalation is propagated with `?`. The helper was
renamed `way_along` to pass.

**Why it is filed.** The gate matches a name, not the door. A helper
that is no decision is refused for its spelling, and a real decision
reached through a function with another name is not seen. The review
judged the rename fair vocabulary, so nothing is wrong in that PR; the
gate's rule is what is loose.

**Also from the same PR,** for whoever owns the census gate: a test's
struct literal `LiftedRow { lift: … }` was read as a write of
`QuadLane`'s field `lift`, so the suites build their rows through a
`#[cfg(test)]` constructor instead. The review judged that a fair
constraint; it is noted here because it is the same shape (a gate
matching a field's name without its type).

**Where:** `scripts/gates/escalation-question-marks.sh`; the PR's
`crates/topo/src/props/quad_lane.rs` (`way_along`).

Moved from GUARD to CIW on 2026-11-20, by `git mv`, when GUARD merged into CIW: GUARD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CIW carries.

**Evidence from TANG U2b (2026-11-30).** The same rule read a
constructor: in `crates/topo/src/boolean/factored_crossing.rs`
(`factored_crossing`), `landing_held(y, face,
crate::held::Held::decided(pw, on.margin), band)?` reds
`escalation-question-marks.counts`, though `Held::decided` builds a
held point from a margin already decided and reads no band. The site
passes with the held point bound on the line above, where it lands in
the callee register instead.

## Closed (2026-12-24, tracker clean-up): fixed

The gate no longer forces a rename. Its registers became site markers
(2026-12-15), so a call that decides nothing against a band carries `//
question-mark: not-a-search — WHY` and passes under its own name. The
header of `scripts/gates/escalation-question-marks.sh` states the choice
("IT MATCHES NAMES, NOT DECISIONS"), names `strip_decided(` among the
calls it counts so, and lists what it misses.
