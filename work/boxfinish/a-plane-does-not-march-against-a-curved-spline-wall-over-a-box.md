---
id: a-plane-does-not-march-against-a-curved-spline-wall-over-a-box
kind: issue
title: A plane's section of a curved spline wall is marched at f64 alone, so over a box no cut across such a wall certifies
status: open
opened: 2026-12-25
priority: P2
cost: H
design: true
---


**What happens.** The section of a plane and a spline wall has no closed form, and `geom_brep`'s section
table marches it. The march runs at `f64` alone. At a box's scalar the section refuses
`SectionError::NoMarch { scalar: "symbolic" }`, so every leaf at every width refuses.

**Where it was seen.** A loft with one curved wall, cut upright or on a slant, and united with a block flush
under it (rows 1 and 4 of `a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which
has the harness). The flat walls of a loft are SECTARMS'
`a-lofts-flat-wall-is-stored-as-a-spline`, and need no march.

**The question** is what a box's certificate is of such an edge: what holds for every member of a curve
that each member would march for itself. Not weighed. P2 by the band's own example (error propagation),
and since the `f64` run of the same cuts leaves readings open
(`work/attempts/a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64.md`), so this alone certifies
none of them.

## What it needs (2026-12-27, main `86874631adc` with PR 11433)

Read and tried in throwaway trees; no code is proposed here.

**It is the first stop of four documents**, the curved loft cut level, upright and on a slant, and flush on a block. Nothing is open at `f64`.

**Who refuses first.** The section table, in one place: `spline_implicit::classified`, which reads the hull and the collapsed sides at
every scalar and then wants a march lane, and a box's scalar has none (`T::ssi_lane()`). For a split its caller is `wall_runs::classified`,
and for a union the germ's section (`GermSectionUnbuilt`).

**What a march over a box lacks.** A curve. The certificate's limbs are statements that could be made of every member: the arc stands in a
tube, the crossing is transversal there, the arc is one. But the carrier is a spline fitted to the marched points, and each member would
march and fit its own. So the question stays what the box stores.

**Where no march is needed.** A loft of degree 1 is straight between its sections, and a plane at one height along both of a wall's rows cuts
it in a row: a straight line for a straight-sided section, exact at every member. A level cut is one, and a flush face is a wall's own end row.
The other two are rational curves with weights that move with the variable, which no carrier holds yet (INLANE's
`an-enclosure-carrier-holds-point-weights-and-knots`).

**A trial of that row**, in the section table's own component of a closed form (`ClassCarrier::Span`, which the carry takes at any scalar):

- **Flush on a block:** the union builds over the box with nothing open. It still parts from the nominal. Where only the box takes the row,
  the records differ throughout; where both do, the 626 steps left are nearly all the feet of
  `a-wall-images-feet-are-counted-on-the-record-so-a-box-parts-from-its-nominal`. So it needs both.
- **Cut level:** the section is read, and the next stop is where the cut's vertex stands against the row, `[0, 1.0e-4]` m at a leaf of
  ±6.25e-5: the vertex holds a searched parameter, and the row the same height in closed form.

**What PR 11731 gives:** the wall's edge above and below a level cut certifies on its column. It gives nothing of the section.

## 2026-12-27: a carrier holds a weight that is an interval (LATHE, PR 11808)

So the rational row that a level cut or a flush face reads, above, has a carrier over a box now. Its knots are
still points. Two rows pin this refusal over a wall with an arc in it, and go red when it lifts
(`crates/sweep/tests/a_wall_over_wide_weights_is_read.rs`):
`a_cut_through_a_spline_wall_refuses_at_interval_for_no_weight_of_it`, and
`a_block_within_the_control_points_reach_is_left_to_the_march`, a block beside the wall that the wall's hull
reaches and the wall does not.
