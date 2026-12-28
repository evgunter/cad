---
id: a-reading-taken-off-the-record-hands-on-its-escalations-alone-where-it-refuses
kind: issue
title: A reading taken off the record hands on its escalations alone where it refuses
status: open
opened: 2026-12-28
priority: P2
cost: M
---

`k_stats::unlogged_but_escalations` keeps a run's verdicts off the record, and puts its escalations on it
where the run refuses. A candidate that a search in the run left unread (`CandidateRead::Unread`), and a
question that ended on no margin (`DoorRead::Unanswered`), go with the run. `Recorded::left_open` reads all
three.

**It matters where the caller goes on from the refusal** with nothing open of its own. Where it refuses, or
leaves an open question itself, the drop is right, and the site should say so.

**Counted**, on main 08e12a9bead at 1e-9. "Tests" is the fast sets of geom-core, profile, geom-brep, topo,
sweep and editor-core and 56 slow rows of editor-core. "Rods" is 90 unions of two unit rods at `f64`, one
tilted (5 distances, 9 tilts, 2 axes).

| ledger row, site | refused on an escalation, tests | refused on a question with no margin, tests | the same, rods |
|---|---|---|---|
| F54 `census::curved::meet_unlogged_past` | 2,074 | 0 | 60, 46 of them with no escalation |
| F54 `touch_arc::about` | 33 | 0 | 0 |
| F54 `census::edges_overlap` | 17 | 0 | 0 |
| F78 `solid_contain.rs:2801` | 699 | 0 | 0 |
| F67 `curve_pair/span.rs:1207` | 101 | 0 | 0 |
| F102 `curve_pair.rs:683` | 23 | 0 | 0 |
| F95 `edge_wedge.rs:1253` | 15 | 0 | 0 |
| F61 `separating.rs:257` | 3 | 0 | 0 |
| F55 `curves/on_carrier.rs:1490`, F101 `solid_contain.rs:2157` | 0 | 0 | 0 |

No candidate left unread was dropped anywhere.

**Read so far:**

- `touch_arc::about`: right. Its caller refuses, or leaves an open question of its own. The site says so.
- `census::edges_overlap`: not right by reading, in
  `a-refusal-on-no-margin-that-line-overlap-turns-into-none-leaves-nothing-open`.
- `meet_unlogged_past`: **the one that drops some, and its callers are not all read.** It hands a typed
  fault back beside the refusal. `meeting_at_an_end` (`census/curved.rs:1023`) takes the refusal as `None`
  with `.ok()`, so it is the one to read first.

**Done when** the door hands on all that `left_open` reads, as `Undecided::stand` does, or each site says why
its caller is not left with a refusal and nothing open.
