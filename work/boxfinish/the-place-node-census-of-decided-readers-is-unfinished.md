---
id: the-place-node-census-of-decided-readers-is-unfinished
kind: issue
title: No census says which decided margins read the geom::places evaluators' places, or what the cylinder census's unopened bodies read
status: open
opened: 2026-12-20
priority: P2
cost: M
refs: [the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number]
---

Found by `boxfinish/place-node` (2026-12-20). A place enters `Sym` as
`SymOp::Place` (`Real::from_place`), whose enclosure is its point at
the read door. A leaf's certificate transfers to a member's own build
only where the margin's real value does not depend on the place (a
member would choose another; Ev's choice (a) on PR 7852). The lane's
census covered the cylinder closed form on the slid axis point
(`anchor_step`): every decision invariant, the face flux not
(`work/nearpoint/a-cylinder-faces-flux-reads-its-slid-axis-point-as-a-point.md`,
fixed by PR 9570: the flux is now read about the face's own anchor).

## Not censused

- The bodies of `Margin::levered`, `Margin::metered`/`over_lever`,
  `ExtentBall::of_covered(..).lever()` and `Period::not_over` on that
  path: taken as reading carrier data only, not opened.
- The seven other place steps (`geom::places::at_place` behind
  `eval_at`, `deriv_at`, `ders1_at`, `jet_at`, `cover_over_at`,
  `speed_hi_between_at`, `project_at`; `dihedral_side::at_place`;
  `edge_nurbs` `Schedule::station`; `spline_incidence` `split_at`;
  `spline_trim` `split` and `refined`; `spline_wall::at_place`): which
  decided margins read through them, and whether any reads the place
  itself rather than a quantity the same at every place. None was
  decided through a place in the two-parameter plate; their callers
  are kernel-wide, so a static census is its own unit. A dynamic one
  (log, at the door, each decision whose graph reaches a place, with
  the step that minted it) over the Sym suites is the cheap first cut.
- The re-valuation instrument covers two steps by a row that objects
  to a literal place: `anchor_step`
  (`extent::anchor_rows::at_sym_a_reading_through_the_slid_point_does_not_revalue`)
  and `geom::places::at_place`
  (`surfaces_value_views::at_sym_the_view_borrows_and_each_evaluated_number_is_its_own_unknown`);
  `editor-core`'s `revalue_corpus` objects to neither. The other six
  steps have no such row.

## After PR 9653's review (2026-12-20)

Four steps went back to opaque (`from_computed`, class `found`):
`geom::places::at_place`, `edge_nurbs` `Schedule::station`,
`spline_trim::refined` and `spline_wall::at_place`, since they are
handed values found by iteration. The census of `geom::places`'
callers that decided it (a reader agent's, 20 production calls in
scope; `eval_in_span_at` among the evaluators): 6 found (`SplineWall::paths`'s
foot, `spline_face` `settle`'s root box middle, `spline_incidence`
`Net::read_from`'s Newton foot, `one_foot`'s iterates and found bracket
ends), 2 mixed (`cell_region::station_region`, `general_chart_image`'s
gap), 12 chosen. So the census above is now owed for the four place
steps that remain (`dihedral_side::at_place`, `extent::anchor_step`,
`Cell::split_at`, `Patch::split`) and for any step that later moves to
`from_place`. `dihedral_side::at_place`'s chart point is a kept cell's
centre (chosen); the decision there (`|S(uv) − p|` onto `p`) is a
witness that some point of the face lies within the band of `p` at
every member, which holds whichever cell a member's build keeps, but
the normal read at `uv` is that witness's, not each member's own.
Same class elsewhere:
`work/boxfinish/the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point.md`.
(boxfinish/place-node lane)
