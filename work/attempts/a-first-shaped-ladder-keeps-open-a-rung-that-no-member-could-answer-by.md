---
id: a-first-shaped-ladder-keeps-open-a-rung-that-no-member-could-answer-by
kind: issue
title: A ladder that climbs under Answering::First keeps open a rung that no member of the box could answer by
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`Answering::First` (`crates/geom-core/src/ladder.rs`) keeps every rung refused
ahead of the answer on the record, since such a rung "may truly have answered
first". Over a box that is not so for a rung whose refusing reading is in band
throughout (`Indeterminate::terminal_sliver`): every member is refused it too,
and goes on to the same later rungs. At a point there is no other member at all.
The leaf is then refused for good, as no narrower box decides the reading, though
nothing rests on it.

`Cone::reads_with` (`crates/topo/src/link.rs`) drops such a reference by itself,
and `climb_agreeing` has the rule already (`Run::passed`). The argument is the
ladder's and not the reader's, so it would hold for the rest: about fifteen
callers in `topo` and `geom-brep`, by `grep 'Answering::First'`. None is known to
refuse a document for it.

**What to mind.**

- The reading to judge is the one that refused the rung. One refused on no margin
  says nothing of what a member does.
- A rung that keeps the best of several refusals can hide one that a member may
  decide. `Sector::place` hands that one back for this reason.
- Where no rung answers, the refusal rests on them all.
