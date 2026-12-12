---
id: a-run-turning-square-at-its-vertex-is-signed-by-no-separator
kind: issue
title: A torus run that turns about a right angle at its vertex (a spiric wall and the parallel it meets reflex) is presented, and signed by no separator: graph_run's next edge does not advance along the shared spiric's tangent
status: closed
closed: 2026-12-06
pr: 8450
opened: 2026-12-02
priority: P1
cost: M
---


## Finding

Found by `embedchart/torus-wall-corner`. A torus face's reflex corner
of a spiric wall and a parallel is now presented as one run: the wall
up to the vertex `V` and the parallel on from it, a graph over `u`
(`present_corner`'s `Reading::Wall` fallback and `run_from_line`).
Its zero is the run, past `V` along the parallel (`RunOn`). Only the
graph separator signs such a zero (`sign_on`'s `Zero::Curve` arm),
under a graph run on along that edge (`graph_of`, `graph_run`).

**The graph refuses every one of them, at `graph_run`.** On the
measure branch (`embedchart/torus-wall-corner-measure`, `TMP_GATE` +
the presentation probe `TMP_CVP`/`TMP_CVS`, which presents the plane's
side, + `TMP_TWC`), `germ_torus_doors::a_chord_across_the_hole_is_pierced_not_passed`
reaches `graph_of` with the torus run 16 times. All 16 return `None`
at `graph_run`: the parallel's advance along `t`, the shared spiric's
tangent at the piece's middle, is not decided positive over its
reached piece. The spiric runs mostly along the tube's meridian
direction (its wall image is a graph over `v`). The parallel runs
along the ring. They meet nearly square in space, so the parallel
does not advance along `t` at all, and `γ` past `V` is no graph over
`s`. Every reflex witness of the row ends the same way under the
probe: `budget/d40-44 split:unparted Plane:Of(Curve) x Torus:Of(Curve(run))`
(the donuts 28; `a_nearest_tie…` 3, the two `lift_probes` rows 2
each, `a_ring_stored…` 14, `a_torus_wall_holding…` 8; the chord's one
refusal ends on the torus's column typing instead,
`a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local`).

**No separator present signs it.** The cap's plane (the carrier arm)
holds the spiric continued past `V`, and at a reflex corner that runs
into the torus face. The face crosses the plane there, so no carrier
separator parts it, and `sign_on` reads no run under a carrier anyway.
A plane through `V` (`planes_through`) holds neither the spiric nor
the parallel. What would sign it is a separator whose zero set follows
the run: a graph over a direction both edges advance along away from
the turn (the bisector of the two tangents at `V`, not `t`), or two
graphs joined at `V`. That is a separator design: whether `graph_of`
takes the direction it is a graph over from the run rather than from
the shared edge changes what the graph arm certifies.

Couples: EMBEDCORNER's `graph_of` work (PR 8036's `graph_run` change),
and `curved-presentation-reads-plane-and-cylinder-images-only` (shape
S), without which the plane is not presented and no pair reaches
`graph_of`.

## 2026-12-05: the fat corner bar's wedges end here too

`embedchart/torus-wedge` reads a torus corner of two wall images that
leave the vertex on one side of its `v` column (a wedge) over `u`, as
one run (`Reading::Wedge`, `curve_onward` on two wall images). On the
fat corner bar (`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`,
census door on `embedchart/torus-wedge-measure`, dev opt-level 1), 160 of
the 184 asks that refused at the wedge now hold. The other 24 present
the wedge run against a presented plane and refuse at the depth floor
with every piece pair unparted: `graph_of` returns `None` at
`graph_run` (stamped `graph_of:graph_run`). The other wall image, along
which the run goes on past `V`, does not advance along the shared
spiric's tangent there: two spirics of two square planes meet about
square on the torus, the shape above with a wall image in the
parallel's place.


## 2026-12-05: design pair dispatched (EMBEDCHART)

Two Opus designers (`briefs/design-square-run.md` on `embedchart/briefs`)
are weighing a separator for a run that turns square at V. The options:
(G), a graph over a direction both edges advance along (the bisector);
(J), two graphs joined at V; or another reading.

## Design (2026-12-05, square-run design pair, converged)

Measured on embedchart/design-square-run-A (switch TMP_UX), fat corner bar, 265 asks. Main is 185 embedded / 80.
- U (the curve zero clamp, row `a-curve-zero-on-its-own-edge-runs-an-ulp-past-the-vertex-so-the-graph-refuses-it`) alone moves nothing: 185 / 80.
- U plus `t` square to both faces' leaving directions: 191 / 74.
- U plus a candidate list of `t`s: the identical 6 asks, so the list adds no ask. Drop it.
- Tie bar `a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`: 7/3 becomes 10/0 (both designers measured this).

U's rule is that a side zero, or a curve zero with `past.is_none()`, is read within its edge's span at any width, and a `past`-read zero is never trimmed. The overrun is 1.3e-14 to 3.9e-14, so a tolerance will not do.

The fix for this row, landed after U:
1. `graph_of`, at a run, takes `t` square to both faces' leaving directions, oriented along the shared edge. Neither face's rate then depends on the slope. It falls back to the shared edge's tangent where that direction gives nothing, so existing certificates keep their direction.
2. A doc correction: `t` is a choice, not a premise, since every premise is re-checked for any `t`.

Both designers drop slope by abscissa: under square-to-both it only narrows |∇ψ|. The 12 asks left at `graph_run` (the sharp notch) go to `a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation`.

## Design revised (2026-12-05 evening: square-run designer A, face-box designers A and B, converged)

The U clamp above (a `past.is_none()` zero read within its edge span at any width) is **withdrawn as unsound**. A curve read alone through a corner is continued past V over R, and `sign_on` relies on ψ=0 along it. The implementer of PR 8348 argued this, its reviewer confirmed it, and designer A conceded. PR 8348 instead records a stop only where the column end is exactly V's reading. On its own that moves no fat-bar or tie-bar ask.

The premise square-to-both needs is a **corner-extreme stop**. On the column end on t's side, record a stop at V (`Graph::stops`, and the same in `present_wall`) when all of these hold:
- (a) V's other edge leaves exactly along the column's coordinate line (an iso pcurve off a plane; on a plane, 3D direction·column ref exactly 0), or is certified away from the strip.
- (b) The curve leaves V certified away from the strip.
- (c) The corner is convex: the curve's leaving direction is on the other edge's face side, certified.
- (d) Every other edge in reach of R, **as widened to V's reading** (not `piece.local`), reads certified off the strip.

Soundness: no boundary in R passes V's exact column value, so R's part past it lies wholly outside the face, at any width. This is the same certificate as `sides_are_the_faces`' convex corner. It needs no tolerance and adds no concession. A provenance-plus-few_ulps form was rejected: it bridges reflex corners (86 on the fat bar), where the strip holds face points.

Measured (embedchart/design-face-box-B @ 9aa889b0e, TMP_FB; and embedchart/design-square-run-A) on PR 8348 plus square-to-both plus the stop:
- Fat bar: 191/74.
- Tie bar: 10/0.
- Every verdict is identical to the tolerance probe's.
- The stop alone, without square-to-both: 185/80 and 7/3, i.e. no change.

Units, in order:
1. The corner-extreme stop in `graph_read` and `present_wall`, with (d) over the widened R. This also closes the same (d) gap in PR 8348's exact rule. It changes no verdict alone. Rows in both readers:
   - Stopped: an end past V's reading by 1 ulp and by 0.1, with (a)–(d) holding.
   - Not stopped: a reflex corner; the other edge leaving into the strip; a far edge reaching the strip; a plane line not exactly on the column.
   - Answers the face-box row `a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued` and the wall/line-corner stop row.
2. Square-to-both `t` (this row): `graph_of` at a run takes `t` square to both faces' leaving directions, falling back to today's. Add a doc note that `t` is a choice. Pin the fat bar's 6 asks and the tie bar's 3.

The 12 asks left at `graph_run` go to `a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation`.

## 2026-12-06: the far-side hull bridge, argued, built and dropped (PR 8450)

`embedchart/square-run-t` built, as a separable second part, a bridge
for the corner-extreme stop where the other edge `O` reads beyond the
curve's reading of the vertex `vc` on the far side (away from the
strip): the stop recorded with the strip check (d) read over the hull
of `vc` and `O`'s reading. It moved no ask (fat bar and tie bar
identical to part 1 alone; the tie bar's three need the strip side,
which the design excludes: with a probe bridging both sides the tie bar
is 10/0). It was reverted on the branch, by a revert commit.

**The argument made.** The strip past `vc` holds no boundary; with (d)
over the hull, the band between `vc` and `O` holds none either; so the
strip and the band are one boundary-free region on `O`'s non-face side,
outside the face; the zero is cut only within `vc` or in the strip.

**Review A's counter (accepted).**
- Once `O`'s reading is disjoint from `vc`, the curve's end and `O` are
  provably different points, and they are one vertex only through
  `on_vertex`'s ε concession (`SELF_INTERSECTION_CORNER_VERTEX`): the
  bridge rests on that concession after all. `stops_by` itself bounds
  nothing: `O` at `1e-9`, `1e-6` and `0.05` beyond the reading all stop
  (probe `review_a_probe_far_side_gap_is_unbounded_in_stops_by`,
  `embedchart/square-run-t-review-A` @ 6a3995596).
- The region argument fails too: the curve's own span runs through the
  band (the strip check skips the curve `ei` by index), so the band is
  not boundary-free.

**Review B's counter (independent, accepted)** (`embedchart/square-run-t-review-B` @ ae614c1c5):
- The band between `vc` and `O` is not empty: the curve's own span
  crosses it, and so do the connector between the two edges' ends and a
  sliver of the face.
- `O` need not lie in `R`: the probe `revb_torus_far_side_gap` stops at
  a gap of `1e-10` with `R`'s top at `1 + 5e-11`.
- What bounds the gap is upstream (`Local` at a gap of `1e-9` on the
  plane, `1e-8` on the torus, `on_vertex`'s band), which `corner_extreme`
  never checks and no row pins. A revival must name that bound at the
  claim and pin it with a row.

Parked: the orchestrator's condition was a bridge with no concession.
A sound form would have to bound the gap between the two readings by
structure, not by `on_vertex`, and account for the curve in the band. Its
hull is formed from two readings' endpoints: a revival forms it through
`hull` of readings `PastVertex::off_strip` or `places_line` asks, never
by an `Interval::from_bounds` rebuild of `vc`'s and `O`'s ends, which
hands the strip check a fresh certified enclosure (PR 8539).

## Closed (2026-12-06, PR 8450)

graph_of reads a run's graph over a t square to both leaving directions first, and retries with the carrier's t when that refuses (over_first). The fat corner bar moves 185/80 → 191/74 (six asks T ∖ P at B5′). The tie bar stays 7/3, and the tour walk is unchanged at 82/85. The far-side bridge (part 2) was reverted: both reviews found it rests on on_vertex's concession, and it is parked above. The turned, mirrored and moved poses are carried by the P2 row a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored.
