---
id: an-honest-printed-section-refuses-against-the-imports-own-second-fit
kind: issue
title: An edge printed within ε of its section refuses when the import's own fit of that section lies the other way
status: closed
opened: 2026-12-27
closed: 2026-12-27
pr: 11743
priority: P1
cost: H
---

Found by the review of PR 11743 (two bodies) and by that branch's own draw (two
more). Our own files, refused with "miss each other by at least 1.03e-9 m
(`Reading::EdgeOnDescription`)" at ε 1e-9.

## The cause

The export prints a marched section as a spline within ε of the section. The
import marches the section again, which gives a second spline within ε of it,
and measures the printed one against **that** (`on_description`,
`crates/step-import/src/build.rs`). Two curves each within ε of a third stand
up to 2ε apart, and past ε the edge reads in band and refuses. The section itself
is never asked.

Measured on the file's digits alone, apart from our reader, for a flat face
against a loft's wall (degree 1 by 2): the greatest distance of the printed
curve from the exact section over the edge.

| body | ε | printed off the exact section | the refusal says |
|---|---|---|---|
| review's seed 9 (loft less a post) | 1e-9 | 8.93e-10 m | 1.027e-9 m |
| review's seed 48 (loft plus and less posts) | 1.37e-12 | 1.288e-12 m | 1.397e-12 m |

Both files are within what they declare. Seed 48 and seed 9 refuse with the
same numbers on `importgate/section-past-the-edge` merged with PR 11743
(`2dd39a55f9`), so PR 11498 does not mend it.

How often: of 63 lofts and sweeps with one or two pockets or bosses, exported
and read back (the review's survey, seeds 0–29 at ε 1e-9, 0–23 at 1e-6, 40–55
at 1.37e-12), three refuse, all for this: seeds 9 and 29 (1.034e-9 m) and 48.

Refused the same way, and not measured against the exact section: a spline wall
less a shallow cylinder, 1.047e-9 m at ε 1e-9 and 1.093e-6 m at ε 1e-6; and a
loft of 20 sections less three posts, 1.026e-9 m. It is any marched section's,
and not only a spline wall's: main refuses the same at ε 1e-6.

## What would close it

The printed curve read against the two surfaces, over its whole trim: a point
within `d` of both, where they cross at the angle `θ` or more, is within
`d / sin θ` or so of their section, and that bound has no fit of ours in it.
Which component it is on is still read off the built carrier. Or the printed
curve taken as the edge's carrier where it proves out against both
(`an-import-drops-the-proof-its-march-made-of-the-edges-curve` is near this).

**Done when** the bodies above come back, and a curve printed 5ε off its
section still refuses.

## Closed (2026-12-27, PR 11743)

Where a wall is a spline, a printed curve past the band's zero from the
import's fit, and short of the band's end, is asked for itself (`beside_a_wall`, `crates/step-import/src/build.rs`).
It is certified against both surfaces at the file's band, over its whole trim,
in a tube that holds one arc of their section, and that arc is the one that
the import's fit runs beside. The built edge and the printed one then have to
cover each other end to end. An edge that is one whole loop, a drill's mouth in
one wall, is asked round the whole of both curves
(`build::tests::a_whole_loop_near_both_walls_is_their_edge`).

A print 5 ε or 50 ε off the section still refuses, against a plane, a cylinder
and a second spline wall
(`build::tests::a_curve_near_both_walls_is_their_edge_whatever_the_fit_beside_it`),
and a print beside another branch is not taken for it
(`build::tests::a_curve_beside_a_wall_names_its_own_branch`).

Between two round walls the same question is answered by `own_piece`
(PR 11709).

A section that the import builds in closed form is not asked so. The shallow
cylinder of 1.093e-6 m at ε 1e-6 is that, and still refuses: its wall is flat, and is read as a plane
(`a-flat-spline-walls-section-refuses-against-the-closed-form-it-is-read-as`).
