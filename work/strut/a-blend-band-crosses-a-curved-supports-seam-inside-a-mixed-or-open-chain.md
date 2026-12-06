---
id: a-blend-band-crosses-a-curved-supports-seam-inside-a-mixed-or-open-chain
kind: issue
title: a blend band crosses a curved support's seam inside a mixed or open chain
status: closed
opened: 2026-12-04
priority: P1
cost: H
refs: [7924]
closed: 2026-12-04
branch: strut/a-blend-band-crosses-a-seam-inside-a-mixed-or-open-chain
pr: 8187
---


Ev's ruling on PR 7924 (2026-12-04): a band that crosses a curved
support's period cut inside a mixed or open chain refuses
`BlendError::SeamCrossing` as `Refusal::Unbuilt`. The refusal names
this blocker and gives no workaround. This row is the work that lifts
that refusal.

**Today.** `junction::admit` (`crates/sweep/src/blend/junction.rs:109`)
refuses every junction whose verdict is `SupportPairs::AcrossCut`: two
links on one support record pair, across the cut between two faces of
one record. Only the closed rim on one support pair crosses such a cut.
`resolve_rim` hands it to `resolve_seam_split_rim`
(`crates/sweep/src/blend/surgery.rs:1268`), whose annulus carve plans
one `AnnulusSeam` per crossing (`surgery.rs:536`, built at
`surgery.rs:1723`). The open and mixed carves have no such move.

**Witness.** The stadium boss on a round post,
`sweep::test_support::stadium_on_a_post`
(`crates/sweep/src/test_support.rs:2324`). Its top rim is one closed
mixed chain of lines and arcs, and it crosses the post's period cut at
`(1, 0, 1)`. Both verbs refuse there today:
`blend_junction_verdict::a_band_crossing_a_period_cut_refuses_at_the_cut`
(`crates/sweep/tests/blend_junction_verdict.rs:106`). The slot on the
same post (`test_support.rs:2309`) is the open-run and mixed-loop case
of the same cut.

**The work.** Generalise the annulus's crossing move, the seam meridian
split at the trimline plus the band's slit at the crossing, so that
the mixed carve and the open carve each cross the cut as one band.
Then turn the witness rows from refusals into carves at a closed-form
volume, and retire `SeamCrossing` if no site is left that reaches it.

## Closed (2026-12-04): built

The junction verdict's `AcrossCut` is now a passage, not a refusal:
`junction::admit` returns `Passage::Crossing` beside the trihedron,
and both doors group the chain's links into runs (`junction::runs`),
one band face per run. One move, `junction::carry_through`, crosses
the cut for the annulus, the closed mixed rim and the open band: the
crossing `kev` re-bases the split mate piece into the cut, then a
`kef` of that piece merges the two band sectors. A run's chart is
seamed opposite the run's middle (`junction::run_middle`). Its face
is named in `BlendNaming::bands` by the run's edges.
`BlendError::SeamCrossing` had no site left and is deleted, with its
text, its tag and its recourse rows. The witnesses (the stadium's
closed rim and the slot's open run on the round post) fillet and
chamfer to tier 3 at Pappus by pieces, in three poses, at `f64` and
`Interval` (`band_mixed_chain_across_a_cut`). At `Interval` at
ε = 1e-12 they refuse as every mixed rim there refuses.
