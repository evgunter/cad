---
id: a-plane-and-a-spline-face-across-the-edge-a-cut-left-in-the-plane-are-parted-by-nothing
kind: issue
title: A plane and a spline or fitted face across the edge a cut left in that plane refuse Departure, on the gate and by main's own question
status: open
opened: 2026-12-28
priority: P1
cost: M
---

## Finding

Two bodies that main builds and the gate refuses. Main's own question
(`topo::clearance::embedded`) refuses both as well, so no merge lost the
reading: neither side has one. Main ships them because its finish does not ask.

Read at the default ε with 65,536 pairs, on the gate at merge 5 (`139efb1dead`)
and on main at that merge's base (`18fccdcb6b`):

| body | pair | the gate | main's `embedded` |
|---|---|---|---|
| half a barrel united with a brick | plane 7v3 / spline 9v1 across edge 3v7 | `Departure` | `Departure`, 10.7 s |
| a box's curved fitted cap, moved by +0.05 | fitted face 1v1 / plane 3v1 across edge 9v1 | `Departure` | `Departure`, 14 s |
| the same cap, moved by −0.05 | fitted face 1v1 / plane 6v1 | not reached: its test stops at the line above | the pair budget, 147 s |

The half alone, before the brick, is `Embedded` on main in 0.9 s, and the gate
builds it.

## The bodies

**The half and the brick**, `a_cut_half_against_a_brick_flush_with_its_cut`
(`crates/sweep/tests/a_cut_loft_unites_again.rs`; PR 10300). The barrel is a loft
of degree 2 through squares of half-width 1, 1.2 and 1 at `z` 0, 1 and 2, so its
half-width is `w(z) = 1.2 − 0.2·(z − 1)²`. The half is what lies in
`y ≤ 0.13`. The brick is `(−5, 5) × (0.13, 5) × (−5, 5)`. Two of the half's cut
edges are splines, `(±w(z), 0.13, z)`, and in the union they lie in the brick's
face `y = 0.13`, which carries on past them. The refused pair is that plane and
the spline wall, across one of the two.

**The moved cap**, `a_moved_curved_fitted_cap_builds_where_its_fit_certifies`
(`crates/sweep/tests/encl_curved_loft_shell.rs`). The box is
`[0, 2] × [0, 2] × [0, 1]`. Its top wears a biquadratic patch over `[−1, 3]²`
with the middle control point 0.1 above `z = 1`, and is moved along its normal by
±0.05, which makes it a fitted face. Its edges are the sections of the fit by the
box's side planes. Before main could measure such a cap's volume, tier 3 refused
the body first, and the gate was never asked.

**They are valid by volume**, as far as the tests go: the union against its closed
form, and the cap at +0.05 to within 1.5e-4. The cap at −0.05 is not measured.

## What is shared, and what is not known

Each of the first two is a plane and a free-form face across an edge that a plane
cut from that face, `Departure` at the shared edge. That both want one reading is a
guess from the kinds; the cells were not traced. The third may be another cause.

## Re-asked on 2026-12-28: two causes

**The half and the brick: read on main since PR 10466** (merged 2026-12-24,
after merge 5's base), which reads a plane along a spline wall's own image of
their edge. Main just before that merge refuses the pair, and the merge itself
is `Embedded`. On main at `519da4d58f` the half and every union, difference and
intersection of its test are `Embedded` at ε 1e-9, 1e-6 and 1.37e-12, as built
and turned. The gate at `7f8c3d78ca` still refuses the union. `embedgate/merge-main-6`
at `1b8439541c`, which holds PR 10466, embeds it. So this half closes with that
merge.

**The moved caps are another cause.** Main at `519da4d58f`, with PR 10466,
refuses them as before:

| cap | asked whole | asked against one face |
|---|---|---|
| +0.05 | `Departure`, 1v1 / 3v1 across 9v1, 27 s | `Departure` against each of the four side planes, across 9v1, 10v1, 11v1 and 12v1; `Embedded` against the bottom |
| −0.05 | the pair budget, 1v1 / 5v1, 171 s | `Embedded` against the bottom; the sides were not asked to the end |

The cap is a fitted face (`Surface::Approx`), where the half's wall is a spline
face. Which reading a fitted face lacks was not traced.

**Done when** both tests pass on the gate. The second needs both of its caps.

## Holders

The half and its brick: no work left but the merge of main. The caps: the tiny-corner lane.
