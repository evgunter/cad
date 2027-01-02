---
id: an-open-conics-image-has-no-closed-form-so-no-carrier-signs-a-side-along-it
kind: issue
title: An open conic's image has no closed form, so no carrier signs a side along it, and valid halves of a cone cut by a hyperbola or a parabola refuse
status: closed
closed: 2026-12-29
opened: 2026-12-28
priority: P1
cost: H
refs: [10438, 12045, 12098]
---

## Finding

Where one face of a pair can't be presented near a shared edge, the other can still
be told apart from it by the first one's carrier, if that carrier's separator is
read as zero along the edge. A circle's, an ellipse's and a line's image is read so
in closed form (`Form::Harmonic`), and a section ellipse's on its cone by
`embedgate/section-ellipse-in-closed-form`. **A hyperbola's or a parabola's is not.**
It is stored as a rational curve of degree 2, and its image on the plane and on the
cone is a `Projected` row, a `Form::Row`: `Curved::psi` is `None` along it, so no
carrier signs a side there.

**The bodies** are halves of cones and frusta cut parallel to the axis or steeper
than a ruling, in `crates/sweep/tests/reach_cone_split.rs`. The embedding question
was asked of every half that file splits off, at 1e-9 and 1.37e-12, on a scratch
merge of main at `ac81a5ccb3`, the ellipse branch and PRs 10686 and 12045. Of 440
at 1e-9, 399 are `Embedded`, 33 refuse at `Departure`, 4 on the pair budget
(`a-cone-cut-near-its-axis-spends-its-pairs-beside-the-hyperbolas-turn`) and 4 as a
`Sliver`, rightly: `a_turned_pockets_corner_on_the_arc_parts_two_chords` holds a
half that touches itself along an edge. With the ellipse's form switched off every
verdict at 1e-9 is the same.

| Test | Halves refused at `Departure` | Depth |
|---|---|---|
| `a_half_splits_again_beside_its_arc` | 7 | 40 spent |
| `a_pocket_across_the_arc_leaves_two_chords` | 16 | none spent, two at 40 |
| `a_pockets_corner_on_the_arc_parts_two_chords` | 4 | none spent |
| `a_boss_flush_with_the_cut_splits` | 4 | none spent |
| `cuts_along_a_parabola_and_a_hyperbola_are_exact_on_both_nappes` (`phi` 1.5, `y` 0.2) | 2 | 40 spent |

**What was printed:** `a_half_splits_again…` alone. At its last cells, at a corner of
the hyperbola, one face's cell is not presented (`Unpresented::Local`), and the
other's is a curve side along the hyperbola's `Projected` row. That is this gap. The
other four are placed here by their shape: refused at the same kind of edge, with
one face's corner unread in the merge lane's print of `a_pockets_corner…`. A refusal
with no depth spent may be another cause.

**On the at-rest gate** the merge of main (`embedgate/merge-main-6`) refuses
`a_half_splits_again…` and `a_pockets_corner…`, which the gate had embedded before.
Main alone has not been asked. The scratch merge refuses them, and what it adds to
main only frees bodies.

## Asked again on main (2026-12-29)

On main at `8e8afd57a5`, which has PRs 10438 and 12045, with PRs 12098 and 10686, at
1e-9 and 1.37e-12: **29 of the 33 are embedded.** What frees them is PR 10438: tier 3's
fact that the edge lies on the other face's surface, and a corner read in columns along
its next edge.

**The four left are those of `a_pockets_corner_on_the_arc_parts_two_chords`**, on main as
on the merge into the gate, where the bitten wall itself refuses first
(`topo::subtract(&wall, &pocket)`, at an edge of three of its faces). The hyperbola
passes the pocket's corner in two arcs. The cut's face reads them as one run, the wall's
corner there is read by nothing, and the cone was not asked whether it holds both arcs.
Now it is asked (`surface_holds` in `crates/topo/src/injective.rs`), and all four are
embedded: `reach_cone_split::the_halves_of_a_pockets_corner_on_the_arc_are_embedded`.
The bitten wall, asked by itself there, is embedded too.

The four `Sliver`s are the turned pocket's, rightly: it touches itself along an edge.

So no body is known to wait for a closed form. What it would add is a value under a
separator that is no face's own surface.

## A way

By reading, and not tried. The face's image is the stored curve put on the face's
surface, so a separator along it is the separator along the curve, and a bound on
how far the two part. Both are of a rational curve of degree 2: a plane's separator
along it is a quadratic over the weight, and a cone's squared form a quartic over
its square, each bounded by its Bernstein coefficients, which are rounding where the
curve lies on the surface. That is the shape of the ellipse's `FocalTrig`: an exact
curve, and a miss added into the one sum that is held to ε. It needs no fact of the
edge, and no certificate bound from PR 10438.

## Close when

The halves above are embedded, or a row says why one is not.
