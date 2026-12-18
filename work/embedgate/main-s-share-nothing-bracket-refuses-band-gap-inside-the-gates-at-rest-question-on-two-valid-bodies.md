---
id: main-s-share-nothing-bracket-refuses-band-gap-inside-the-gates-at-rest-question-on-two-valid-bodies
kind: issue
title: Main's share-nothing bracket, asked inside the gate's at-rest and cavity questions, refuses BandGap on two valid bodies the gate's walk certified
status: open
opened: 2026-12-18
priority: P1
cost: M
---

## Finding

The gate's merge of main `2c4601fa37` (PR 9561) asks main's
share-nothing bracket (`topo::clearance::least_distance`, refined against
the band) inside the gate's injectivity question. It is asked at the
at-rest gate's finish and at the shell's cavity question. On two valid
bodies that the gate's own walk certified, it now refuses
`EngineRefusal::BandGap`.

CI's `test (kernel)` on PR 9561 (job 154816090219, head `045fe86907`)
reds them. Both pass on PR 9553's kernel job, and the second passes at
1e-6 when run locally on the gate (`10dca666b7`):

- `sweep::all band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own`
  (`crates/sweep/tests/band_turn_overrun_fillet.rs:1131`, "the leaning
  prism in band builds its overrun"), at every ε. The blended body is
  refused at its finish: "two faces that share nothing may stand within
  the band of each other".
- `sweep::all shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root`
  (`crates/sweep/tests/shell_curved_mouth.rs:633`, gap `1e-9`), at ε 1e-6
  only. Its refusal is `NotValid { EmbeddingUncertified { BandGap { a: 2v1,
  b: 5v5, separation: (1.62e-6, 0.466) } } }`.

The dome's bracket has its lower end in the band and its upper end
0.47 m past it. That is the stalled case of `Least::AtBand`, which main's
doc calls weak evidence: "a bracket whose upper end is past the band may
hold a pair a deeper bracket would part". The gate's walk, splitting the
same pair on to its budget, certified it apart.

## The question

On main the bracket answers the bound questions directly. Main runs no
at-rest gate, so main never asks it of a finished body. Through the merge,
a stall-at-band reading now refuses a body at rest that the walk parts
deeper. Which should hold?
- **(a)** The bracket's `AtBand` from a stall refuses at rest too: the band
  decides nothing there. The two tests move to the refusal.
- **(b)** At rest, a stalled `AtBand` hands the pair back to the walk
  (`Least::Open`), as the bracket already does where its lower end is at
  zero. Only a bracket wholly in the band refuses.

That is a design fork for the at-rest gate's owners. Neither is applied
on 9561.

