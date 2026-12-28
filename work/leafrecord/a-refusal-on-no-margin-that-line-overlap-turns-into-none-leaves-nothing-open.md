---
id: a-refusal-on-no-margin-that-line-overlap-turns-into-none-leaves-nothing-open
kind: issue
title: A refusal on no margin that `line_overlap` turns into `None` leaves nothing open, so a leaf may certify over it
status: open
opened: 2026-12-28
priority: P2
cost: M
---

`edges_overlap` (`crates/topo/src/census.rs`) reads whether two line edges share a run under
`k_stats::unlogged_but_escalations` (ledger row F54). Where it refuses, that door puts its escalations on
the record, and nothing else. A question inside it that ended on no margin (`DoorRead::Unanswered`) goes
with the run. The refusal it hands back is an `Indeterminate` with no margin, which is on no record
either.

Two of its readers refuse on it (`collinear_overlaps`, `line_holds_another_edge`). The third,
`line_overlap`, turns the refusal into `None`, and its callers go on:

- `loop_crossing::shared_run`, whose comment says "`None` too where a reading escalated, which is on the
  log". That is true of an escalation, and **wrong of a refusal on no margin**.
- the tied corners' `one_carrier` (`tied_vertex.rs`), for which `None` is "not one line".
- the order of two sides at a point (`validate.rs`), which answers `RayPair::Unread` and refuses.

So by reading, a leaf could be built past an open question with nothing on its record to say so, and
certify. **Not shown**: no box is known where it does.

**Counted**, on main 08e12a9bead at 1e-9: none. Over the fast sets of geom-core, profile, geom-brep,
topo, sweep and editor-core, 56 slow rows of editor-core, and 90 unions of two unit rods at `f64`, one
tilted, `edges_overlap` refused 17 times, each on an escalation and never on such a question. So it is a
P2; a case that drops one makes it a P1.

**Done when** what `edges_overlap` leaves open stands on the record of a reader that goes on from it, by the
one reading (`Recorded::left_open`), and a row that is red without it puts such a refusal through
`line_overlap`; or an argument at `line_overlap` says why none gets there.
