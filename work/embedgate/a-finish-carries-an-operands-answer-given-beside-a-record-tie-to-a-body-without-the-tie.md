---
id: a-finish-carries-an-operands-answer-given-beside-a-record-tie-to-a-body-without-the-tie
kind: issue
title: A finish carries an operand's embedding answer given beside a record tie to a body without the tie, so a body the gate refuses alone finishes beside its operand
status: closed
opened: 2026-12-22
closed: 2026-12-23
priority: P1
cost: E
refs: [the-carrys-face-comparison-is-a-second-list-of-what-the-embedding-question-reads, a-finish-handed-fewer-records-than-its-contacts-owe-passes-the-subset, a-finish-carries-the-embedding-facts-of-unchanged-face-pairs]
branch: embedgate/carry-reads-ties
pr: 9790
---

## Finding

The embedding question reads a solid's record ties as shared cells
(`clearance::PointTies::of_tied`, off `Tier3Facts::record_ties`), and an
operand's answers were given beside the ties it held. `carry::same_face`
compared tier 3's kept ties (`Tier3Facts::ties`, two edges leaving a vertex
along one ray), never a record tie. `Validated::embedded` (`crates/topo/src/validate.rs`)
asks a solid whole where the finished body holds a record inside it, and
never looked at the operand, so a pair the operand certified "embedded,
apart from this recorded touch" was kept as "embedded" by a body without
the record.

**The witness.** A box with the apex of a four-sided pyramid resting
inside its top face, joined to it elsewhere: one solid, one vertex–face
record, finished. Its body finished again with no record:

- alone: `BoundaryMeetsItself` at the apex, 325 pairs asked;
- `.built_from([its finished self])`: `Ok`, 0 pairs asked.

A five-sided pyramid does the same. A three-sided one, a wedge's corner on
an edge and a ridge on a floor refused either way: at a corner of three
faces tier 3 keeps a face's run from the vertex only where a record ties
it, so the compared runs differed.

**A crossing record is a second way in, with no such guard.** Two edges a
record ties at a point inside both are read cut there, under a key no
vertex holds, which `same_face` never looks up. The unit cube and a part
whose edge crosses the cube's, joined by a bracket, every corner of three
faces: refused alone without its record, and finished beside its tied
self.

## Reach

The wrong answer needs a caller of `Built` that hands an operand and
leaves out a record of it, as in
`a-finish-handed-fewer-records-than-its-contacts-owe-passes-the-subset`.
No kernel door was found that does it. The doors read, each handing the
operands' carried records beside the operands:

- the Boolean's own finish (`boolean/ops.rs`, `recording(held.contacts)`);
- the split, each side (`splitting/mod.rs`, `Sides::carried_across`);
- the shell (`shell.rs`, `carried_through`);
- the blend (`sweep` `blend/surgery.rs`, `carry_contacts`);
- the n-ary re-chart and `carved` (`boolean/nary.rs`);
- the material's graft (`boolean/material.rs`);
- the moved leaf (`finish.rs`, `image_of`).

These are every `built_from`, `handed` and `image_of` call in `topo` and
`sweep` sources. Beside them, the one carry (`boolean/records.rs`, `landings`) lands a record by
lineage where the op held both its cells whole and unmoved. It drops a
record only where a cell was removed, moved or merged, or the touch lay on
a removed member or became structure; else the door refuses.

A door did reach the reuse itself: where it cut away the other side of a
tie, the faces left whole kept answers read beside it. Cutting the tied
pyramid off above its tip carried 67 pairs, and carries 56 now: the box's
top is asked again. No wrong verdict was found there. This was traced by reading, not proved.

## Fix

A face the operand read under a tie matches none
(`RecordTies::faces_read`): the faces a tie names, the sides of an edge it
names, and the faces at a vertex it names or on that vertex's point key. A
new kind of tie does not compile until it is read there.

Which faces a kind of tie reaches is now listed by hand twice:
`RecordTies::faces_read`, and `Tier3Facts::keep_record_ties`, which keeps
their runs. The two get one source with the carry's own list
(`the-carrys-face-comparison-is-a-second-list-of-what-the-embedding-question-reads`).
