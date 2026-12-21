---
id: the-embedding-question-spells-one-in-solid-meeting-three-ways
kind: issue
title: The embedding question refuses one fact, a piece of a solid within the band of a piece it does not meet, three ways: Sliver{near} beside a shared cell (Zero and in band alike), BandGap or Crosses(Coincidence) for faces that share nothing
status: open
opened: 2026-12-20
priority: P2
cost: M
---


Found by designer A of the census-and-question fork (`[ev]` PR 9621,
2026-12-20; the report is `round-1/A.md` on
`analysis/design-fork/one-number-read-by-the-census-and-the-question`).

**The fact.** Within one solid, "a piece of the boundary within the
band of a piece it does not meet" is one decision. The embedding
question refuses it in three spellings:
- beside a cell two faces share, a part off what they share, whether
  its distance reads Zero or in the band:
  `EngineRefusal::Sliver { near: Some(NearPart { .. }) }`, from
  `clearance/part_distance.rs` `ask`;
- for faces that share nothing, in the band: `BandGap`, from the walk;
- for faces that share nothing, at Zero: `Crosses(Coincidence)`.

`[tolerance.recourse]` (i) and (iv) give one decision one story. Under
PR 9621 the question becomes the one in-solid search, so these become
the only refusals for an unstated in-solid meeting, and their story
should be one.

**Also.** `EngineRefusal::Sliver`'s doc (`clearance.rs`, "A genuine
semantic sliver: the deciding enclosure sits WHOLLY inside the
ambiguity band") does not hold for the part ask, which raises it at
1e-11 on the L body of `near_run_bodies/rows.rs`, a Zero at ε 1e-9.

Not measured: whether every arm is reachable within one solid. Not
decided: which refusal the three become (a design question if it
changes what a user is told; otherwise a naming fix).
(EMBED orchestrator)
