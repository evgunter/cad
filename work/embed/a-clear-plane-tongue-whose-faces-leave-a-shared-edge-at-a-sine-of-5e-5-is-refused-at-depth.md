---
id: a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth
kind: issue
title: A clear plane body whose two faces leave their shared edge at a sine of 5e-5 is refused at the depth floor (the tongue, y0 <= 1e-3)
status: open
opened: 2026-12-06
priority: P1
---

## Finding

Measured 2026-12-06 for the EMBED program on `embed/near-locus-probe`,
and reproduced on `origin/main` at `f2c44841aa` (fixture alone, gate
profile, both scalars, `ε = 1e-9`).

The pair `A, B` of the clear tongue (`the_tongue(5·band, y0, 0.2, xt)`,
`crates/topo/src/near_run_bodies/rows.rs`, described in
`a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing.md`),
asked alone through `clearance::embedded`. The fixture's own `budgets()`
are depth 40 and 65 536 pairs.

| y0 | xt | sine(A,B) | verdict | splits |
|---|---|---|---|---|
| 1e-2 | 1.5 | 5e-6 | Embedded | 2397 |
| 1e-3 | 1.0 | 5e-5 | Refused(Budget{Depth 40}, A 7v1, B 1v1) | 19978 |
| 1e-3 | 1.05 | 5e-5 | same | 13941 |
| 1e-3 | 1.2 | 5e-5 | same | 12653 |
| 1e-4 | 1.01 | 5e-4 | same | 14152 |

The body is plane-faced and tier 3 passes it. `B`'s nearest part away
from what the pair shares is `T`, five bands over `A`, `y0` to `xt − 1`
from `S`. Its run times the sine is at least 5e-8 (five bands) in every
row: 5e-8 at `y0 = 1e-3, xt = 1`, 2.5e-6 to 1e-5 in the others.

**Not** `work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`'s
defect: with `clearance::cut_at` forced to the midpoint (that row's
separating probe), every reading and split count above is unchanged.
Not traced further. The raising site is the depth floor, not a
`departure` return; the cell chain that splits to it is not recorded.

Reproduction: `cargo test -p topo --lib the_clear_tongues_pair_is_read
-- --ignored --nocapture` on `embed/near-locus-probe`.

### The revolved notch turned (EMBEDCHART, 2026-12-06)

The same shape on cones: the revolved notch's control
(`crates/topo/src/revolved_notch_bodies/rows.rs`, `the_revolved_notch(clear(), pose)`),
built turned 0.7 rad about `(1, 2, 3)` through `(0.3, −0.2, 0.1)`, and
its finished mirror across a generic plane, read `P` against `T` alone:
`Refused(Budget { Depth { 40 } })` at ε 1e-9 and 1e-12, both scalars,
and `Embedded` at 1e-6. Turned, that is also the whole body's verdict. `T`
rises from `S`'s narrow rim, five bands over `P`. As built, a hundred
units out and at non-dyadic coordinates it is `Embedded`. A midpoint
`cut_at` reads the pair the same. Pinned there by
`the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`.

## 2026-12-06: not the shallow dome's root (EMBEDCHART)

The curved shallow-angle neighbour
(`work/embedchart/a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex.md`)
was traced to a sphere cell wholly off its face that the face's extent
did not read missed (`Extent::Wraps` dropped `v` on a chart with
poles), not to a separator at a shallow crease. A plane face takes no
`Wraps` arm, so that fix does not reach this row, and its trace stays
to be done.

## 2026-12-06: the revolved notch's half reads `Embedded`; the plane tongue's is not that cause (`embed/framed-support`)

The revolved notch turned and mirrored, `P` against `T` alone, at
`332c835a9d` (gate profile, one thread): `Embedded` with 0 splits at ε
1e-9 and 1e-12, both scalars, against main's `Depth{40}` at 4 825 to
4 871 splits. Cause: `T` is a cone, and its support along a direction
read each partial enclosed in world coordinates
(`a-curved-cells-support-along-a-direction-loses-its-cancellation-off-the-axes`).

The plane tongue (`the_tongue`, on `embed/near-run`) is not reached by
that fix: a plane chart's support was `⟨o, n⟩ + u·⟨u_ref, n⟩ + v·⟨v_ref, n⟩`
in both forms (its partials are constant), so the reading that refuses
it is elsewhere. Not measured on the branch, the fixture being on
`embed/near-run`. What remains of this row is the plane tongue's half.
