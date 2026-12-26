---
id: main-red-a-segment-clears-a-far-conic-it-should-not-at-seed-d193f95f
kind: issue
title: main red (fuzz): a_segment_clears_a_far_centred_conic_only_where_it_is_clear finds one wrong clear at 1e6 m, seed 0xd193f95fb126ce25
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by PR 10021's local `topo` rows (2026-12-23), at ε 1e-12.
`splitting::section_loops::far_clear_rows::a_segment_clears_a_far_centred_conic_only_where_it_is_clear`
(`crates/topo/src/splitting/section_loops.rs`) draws its seed from the
clock, and at this one it reads, at every ε (the row's band is its own):

    CAD_FUZZ_SEED=0xd193f95fb126ce25 CAD_FUZZ_EFFORT=1
    [(1e4, (0, 0, 482)), (1e5, (0, 0, 423)), (1e6, (12, 11, 712))]

as `(far, (wrong, placed, clears))`. So of 12 segments cleared wrongly
beside an ellipse a million metres across, 11 are the touch that the
carrier walk drops, which the row allows
(`work/curve/a-centre-held-far-conics-touch-is-dropped-by-a-carrier-walk-on-points-evaluated-about-its-centre.md`
owns those), and one is not. Three other draws passed.

It is main's: at `97d439353e` the seed is red with the same counts, and
PR 10021 changes neither the row, nor `edges_clear`, nor the curve-pair
reader it goes through.
The one wrong clear has not been looked at: whether its exact belly stands
just past the band's zero, so that it is the same dropped touch, or the
reader is wrong there.

**A second seed** (ONEROUND's orchestrator, 2026-12-24): `CAD_FUZZ_SEED=0x77e04c7c28f54efa CAD_FUZZ_EFFORT=1`, met by the slow set of PR 9031 and red on main `a21e4c18c03` alone with the same counts: `[(1e4, (0, 0, 497)), (1e5, (0, 0, 479)), (1e6, (16, 15, 721))]`. One wrong clear past the touches again, and again at 1e6 m alone.

**A third seed** (the review of PR 10842, 2026-12-24): `CAD_FUZZ_SEED=0xeadee233259d9b14`, the same failure. It is red with that PR's polish and without it, so it is main's.
