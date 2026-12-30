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
first". Over a box that is not so for a rung whose whole run left only readings
in band throughout (`Indeterminate::terminal_sliver`), and nothing on no margin:
every member is refused it too, and goes on to the same later rungs. At a point there is no other member at all.
The leaf is then refused for good, as no narrower box decides the reading, though
nothing rests on it.

A mode that drops such a rung, by the rule that `climb_agreeing` has, is written
on `attempts/a-reference-in-band` (`Answering::first_over::<T>()`, PR 12218). It
was stopped at its first caller, `Cone::reads_with`: a reading in band throughout
is every member's only where all that it rests on is
(`a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers`). So each
caller owes that first. There are about fifteen in `topo` and `geom-brep`, by `grep 'Answering::First'`. None is known to
refuse a document for it.

**What to mind.**

- The rung's **whole run** is judged, and not the reading that its refusal names.
  A cone's reference was refused by a wedge whose first ray was in band
  throughout and whose second only straddled: a member decided the second,
  answered by that reference, and read another class under a leaf that certified.
- So a rung has to leave on the record all that it was refused by. One lost on no
  margin leaves a name (`k_stats::read_candidate`), as `REFERENCES_PASSED` does,
  or the mode drops it wrongly beside a reading in band.
- A step of a rung that one reading answers leaves that answer and not the
  reading, or a member that decides two where its box decides one parts the leaf
  with nothing open.
- Where no rung answers, the refusal rests on them all.
