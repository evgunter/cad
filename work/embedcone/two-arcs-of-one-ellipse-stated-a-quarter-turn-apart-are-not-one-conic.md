---
id: two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic
kind: issue
title: one_stated_conic reads two arcs of one section ellipse as two conics where they are stated a half turn apart (every plane cap a cone's split mints, since the anchored ellipse) or a quarter turn apart with the semi-axes exchanged, so the cap refuses at its two-arc corner and no cut cone is embedded
status: closed
opened: 2026-11-23
priority: P1
cost: E
branch: embed/conic-symmetry
closed: 2026-12-15
---


## Finding

From `embed/cone-image` (2026-11-23).

`continues` (`crates/topo/src/injective.rs`) reads a corner of two arcs
as [`Reading::Conic`] only where `one_conic` reads their carriers as one
conic. At `f64` that is `one_stated_conic`: the two stored ellipses one
value, their frames one up to the signs of their axes. Two arcs of one
ellipse stated with `u_ref` a QUARTER turn apart and `semi_u`, `semi_v`
exchanged are the same ellipse and read as two.

A cone's split mints them so. The frustum of radii 0.7 and 0.31 over a
height of 0.9 about `y`, split by the plane through `(0, 0.86, 0)` whose
normal is `y` tilted 0.3 toward the azimuth 0.7, the side below
(`placed_cut(OFF_GRID, (0.86, 0.3, 0.7), false, AsBuilt)` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`): the cut's
plane cap holds two section arcs meeting at a vertex on a ruling, and
the trace prints, for that corner,
`corner=true alone=false continues=false one_conic=false`, the two
stated carriers

- `Ellipse { origin (0.0342, 0.8462, 0.0288), axis (−0.2260, −0.9553, −0.1904), u_ref (0.6442, 0, −0.7648), semi_u 0.33031, semi_v 0.34891 }`
- the same origin and axis, `u_ref` square to that one in the plane,
  `semi_u 0.34891, semi_v 0.33031`.

The cap is `Structural` at that corner (`beside_curve`'s unread corner,
690 exits at one vertex) and the body refuses
`Uncertified { a: 3v1, b: 8v1, shared: Edge(12v3), arm: Departure }` in
every placement (as built, turned, a hundred out, mirrored). The cone
side of the pair is presented (`Of(zero = Curve)`, `corner = true`), and
the two halves of the wall asked alone hold.

The same cut tilted toward a ruling (`psi = 0`) holds: there the split
states both arcs in one frame. A subtract-built cut (a frustum less a
half-space tilted about `x`, running out through the cap) prints the
same pair of frames at `psi = 0` and refuses the same way.

**Not checked:** whether any cylinder cut mints such a pair (the rod
less a tilted slab through its cap holds at both scalars).

## What a fix needs

`one_stated_conic` (and `one_conic`'s lifted arm, which already admits
`u_ref` "equal or opposed") reading an ellipse up to a quarter turn of
its frame with its semi-axes exchanged. `continues` reads the two arcs'
directions at the vertex off each arc's own parametrization, never
mapping one onto the other, so nothing downstream assumes one frame.

## Pin

`self_intersection_proves_injectivity::a_cap_cut_under_a_generic_tilt_refuses_on_its_cut_cap_alone`.

## 2026-11-23 — on the landing branch with main's anchored ellipse, EVERY cut cone refuses here (`embed/cone-image`)

Measured on `embed/cone-image` merged with `embed/wave3-land`
`8d34076a9e` (which holds main `50c8275810` and PR 7203's conic
accessors). `one_stated_conic`'s ellipse arm is now
`e.same_content(o)` and one `v`; before that merge it was
`one_stated_plane` on the two frames (each axis equal or opposed) and
equal semi-axes.

The split of the frustum of radii 1 and 0.5 over a height of 1 by the
plane through `(0, 0.5, 0)` tilted 0.25 toward `+x`
(`placed_cut(ON_GRID, (0.5, 0.25, 0.0), true, AsBuilt)`) states its two
section arcs

- `Ellipse { at: Frame { origin (−0.66509, 0.66982, 0), axis (0.24740, 0.96891, 0), u_ref (−0, 0, 1) }, held: Arc { phase: (0, −1) }, semi_u 0.75619, semi_v 0.78689 }`
- the same `at.origin`, axis and semi-axes, `u_ref (0, −0, −1)`, `phase (−0, 1)`.

Their derived `frame()`s have one origin `(0.09734, 0.47515, 0)`, one
axis, `u_ref` opposed: the same ellipse restated a half turn on.
`same_content` is `false`, so `continues` is `false`, the cut's cap is
`Structural` at the vertex where the arcs meet, and the body refuses
`Uncertified { a: 5v1, b: 8v3, shared: Edge(11v1), arm: Departure }`,
the half-cone `5v1` against the cap `8v3` across a section arc.

On the base before that merge (`ef332af96`) the same bodies were
`Embedded` at `f64` in every placement, and 12 of the 24 cone/cone
census tests passed with the gate asking. On the merged tree every cut
cone probed refuses on a plane cap (15 placements of five bodies, the
needle and the near-flat cone), with the two halves of the wall holding
when asked alone. The 12 census tests were not re-run through the gate
on the merged tree.

**The question this leaves** is what one stated conic is for two
anchored arcs of one section: by content they differ, by derived frame
they are one up to a half turn, and the derived centre is rounded. It
changes what `continues` certifies, so it is a ruling, not a repair.

## Pin

`self_intersection_proves_injectivity::a_cut_cones_wall_holds_in_every_placement_and_its_body_refuses_on_a_cap`
and `…::a_needle_and_a_near_flat_cone_cut_read_as_any_cone`
(`refuses_on_a_cap_and_its_wall_holds`).

## 2026-11-23: the unit (EMBED orchestrator)

**Unit `embed/conic-symmetry`. Letter S. Tier: single FULL** (a small change, but to what a certifying reading accepts as one curve). Cut from main, where `one_stated_conic` now is (PR 7491).

**The rule the unit builds, and why it is not a fork.** `crates/geom-core/README.md` (ratified; Ev on PR 7523): "A conic is the curve its stored numbers state … A conic's position is the point it stores plus two vectors times two functions of its parameter." Two statements are one stated conic exactly where their numbers state one curve, and that holds for more than identical content: the statement has exact symmetries. Negating an axis vector together with its phase component, or exchanging the two axis vectors with their semi-axes and phase components (with the sign that keeps the position), maps a statement to another statement of the same point set, and negation and exchange are exact in floating point. `same_content` plus `v` (PR 7491's ellipse arm) is narrower than that, and every plane cap a cone's split mints states its two arcs a half turn apart. What stays refused: two statements that differ by any rounding (an anchor 2⁻⁶⁰ away, a derived centre equal to the bit), which state two curves.

**Acceptance.** Each symmetry admitted has a unit row that states it and a negative beside it (the axis negated WITHOUT its phase component; the semi-axes exchanged without the vectors; the anchored pair 2⁻⁶⁰ apart from PR 7491's row still two); the first landing's ten mutants on `one_stated_conic` still die and each new admission has its own; the cut cones of `embed/cone-image` (PR 7605) read `Embedded` at f64 again once both are in one tree, measured by that lane or this one. Where the symmetry belongs (a method beside `same_content` in `geom`, ONEROUND's ground, or in `injective.rs`) is the lane's to propose in one paragraph before building.

## 2026-11-23: what landed, and what the quarter turn is (`embed/conic-symmetry`)

**Measured first, on main `a497926d1`, the stored statements printed bit
for bit.** A cut through the wall alone states its two section arcs on
one anchor, one axis and one pair of semi-axes, with `u_ref`, the stored
`v` and both phase components negated, every bit: an exact restatement a
half turn on (three cuts as built; two of them pinned in four
placements each). The cut out through the
top cap (this row's first finding) states them on one anchor and axis
with the semi-axes exchanged and `u_ref` of the second the stored `v` of
the first bit for bit, but the second's stored `v` is **one ulp off the
first's `−u_ref` in all three components**:
`(−0.6442176872376909, 2.7755575615628914e-17, 0.7648421872844884)`
against `u_ref (0.644217687237691, −2.775557561562892e-17, −0.7648421872844885)`.
The raising site is `Ellipse::quarter_turned_where`, which at `f64`
takes `Frame::quarter_turned_renormalized`; `chord_arc` reaches it by
seaming each arc near its own middle.

**So the "What a fix needs" above and the unit section's rule are
corrected here.** Negating an axis vector with its phase component is an
exact symmetry of the statement. Exchanging the two axes is not one that
any `f64` door states, and it is no identity of the formula `geom`
evaluates: the position reads `v_ref` as `axis × u_ref`, and
`axis × (axis × u_ref)` is `−u_ref` only where the stored axes are rigid
to the bit. The quarter-turn pair is two statements a rounding apart,
which by the unit's own rule state two curves. It is not admitted, and
its cause is filed on the minting side:
`work/conic/a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart.md`.
The title of this row names both cases; the half turn is closed by this
unit, and **this row stays open on the quarter turn**, waiting on that
row.

**What landed.** `geom::Ellipse::restatements`: the four statements an
ellipse's stored numbers reach by exact negation (itself; its seam a
half turn on; run back; both). `one_stated_conic` reads two stored
ellipses as one where one is a restatement of the other by
`same_content`, with the stored `v` beside. The circle arm is untouched:
`one_stated_plane`'s sign patterns of determinant +1 are the same four.
`one_conic`'s lifted arm admits the same three turns where every lifted
component is a point, and no quarter turn, so the two arms agree on the
symmetries.

**Measured, on main alone.** No verdict moves: the cone's image of a
section arc is not read on main, so every split cone refuses at both
scalars in every placement with the admission on or off (24 asks: three
cuts, four placements, two scalars;
`a_split_cone_refuses_on_a_pair_holding_its_wall`), on the two halves
across a ruling or a plane against a half. Six cylinder cuts hold at
`f64` either way (their arcs are held at the centre, a half turn apart).

**Measured, on `embed/cone-image` `a56c9702c` with this unit's commit
picked onto it** (a scratch tree, never pushed). At `f64`, seven cuts
through the wall alone, each as built, turned, a hundred out and
mirrored: `Embedded` in 28 of 28 asks, against 0 of 28 with the
admission off (each then refusing on the cut cap across a section arc).
The cap cut refuses on its cut cap in 4 of 4, with the admission on or
off. That branch's rows pinned refusing flip
(`a_cut_cones_wall_holds_in_every_placement_and_its_body_refuses_on_a_cap`,
`a_needle_and_a_near_flat_cone_cut_read_as_any_cone`); its cap-cut row
and its crossing row (a ball at the two-arc corner among its bodies,
reading `Crosses`) pass unchanged; the rest of its suite file is green
(90 of 92, the two flips). Through the at-rest gate
(`embed/cone-image-measure` `445bec31a` with the same commit), **12 of
the 24 cone/cone census tests pass**, the 12 that passed before main's
anchored ellipse, against 1 of 24 on that branch without this unit. At
`Interval` no verdict moves (28 of 28 refuse either way):
`a-cut-cones-cap-arcs-are-enclosures-at-interval-so-it-refuses-where-f64-holds`.

**No body row on main can go red on this admission** (the review of PR
7640, by mutants): with `one_stated_conic`'s ellipse arm made to admit
every pair of ellipses the whole suite file is green, and with no
stored arm only the tee row moves. On main that is unavoidable, since
no cut cone holds there. The unit rows pin the admission; the body
rows pin what the split states and that a crossing at the two-arc
corner is found, and say so. **The body-level pins of the admission,
positive and negative, are owed where a cut cone holds, and land with
PR 7605 (`embed/cone-image`)**: the mutant that must go red there is
the arm admitting every pair of ellipses.

**What decides half or quarter is corrected**: the arcs' middles, not
whether the cut meets a cap (a reviewer's scan: 864 of 864 wall-alone
cuts a half turn; of 66 two-arc cuts through a cap, 26 a quarter and 40
a half). The conic row carries it.

## Parked (24 Nov)

PR 7640 landed the half of this row that is a symmetry: `one_stated_conic`
admits an ellipse's exact restatements (its seam a half turn on, run
back, both), so every cut through a cone's wall alone states one conic at
its cap's two-arc corner. The other half is not a symmetry and stays
open here: a cap whose two arcs are seamed a quarter turn apart states
two ellipses a rounding apart (one ulp, at
`Ellipse::quarter_turned_where`), and those stay two. Its cause is on the
minting side, CONIC's row
`a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart`
(P1), and this row waits on it. Re-banded P0 to P1 with it: no verb on
main is gated on the quarter turn, and what was broken on normal
geometry (every wall cut) is fixed; it is P0 again the day the at-rest
gate asks the embedding question in a split. The admission's body pins
land with PR 7605 (cone-image), where a cut cone holds.

## 2026-11-27: on one band (PR 7414, re-measured in PR 7826)

A full revolve's wall is one band, so a cone's cut through the wall alone states its section as one closed ellipse and no pair reaches `one_stated_conic`: both wall cuts are embedded at `f64` and at `Interval` in all four placements. A cut out through a cap still states two arcs where the wall's wrap edge cuts its wall arc: of 288 such cuts, 111 state two arcs, 58 a quarter turn and 53 a half (`a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart`, which carries the scan). The scan figures above (864 wall-alone half turns, 26 and 40 of 66 cap cuts) predate one band. The owed body rows now stand where a cap cut's two arcs hold: a cut cone whose wall cut holds reads no admission.

## 2026-12-13: the blocker closed with PR 9138 (CONIC orchestrator)

`conic/quarter-turn` (PR 9138) closes
`work/conic/a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart.md`.
`chord_arc` now seams every arc of a section on one axis the ellipse
alone decides (`Ellipse::seamed_across`), so any two arcs of one
section are one statement or a half turn apart, both exact
`restatements()`. On its 1,152-split scan the two-arc cap cuts read
[one seam 25, half 86, quarter 0]. The quarter turn this row stayed
open on is no longer minted, and `one_stated_conic` admits nothing new.

What is left here is a measurement: whether the cap cut
(`a_cap_cut_under_a_generic_tilt_refuses_on_its_cut_cap_alone`, if
still present) and the cut cones now read `Embedded` where the cone's
image is read. If they do, this row closes; if one still refuses, the
cause is a different row's. Opened rather than re-parked, since nothing
else is known to gate it.

## 2026-12-15: measured on main `4de806883a` (`embedcone/quarter-turn-measured`)

**The pins this row names are gone from main.** The cone-image landing
(PR 7605, merged 2026-12-01) and its successors re-stated them: no
`…refuses_on_its_cut_cap_alone`, `…refuses_on_a_cap` or
`a_needle_and_a_near_flat_cone_cut_read_as_any_cone` row is left.
`CAP_CUT` is this row's generic-tilt cap cut,
`((0.7, 0.31, 0.9), (0.86, 0.3, 0.7), false)`, and
`a_split_cone_holds_through_its_wall_and_out_through_its_cap` pins it and
`CAP_CUT_TOWARD_A_RULING` `Embedded` at both scalars. The cone's image
of a section arc is read on main.

**Every pose, every scalar.** The two cap cuts, as built, turned, a
hundred out, mirrored, off the grid and non-dyadic, at `f64` and at
`Interval`: `Embedded` in 24 of 24 asks at the default ε and in 24 of 24
at 1e-6. At 1e-12 it is 23 of 24. The cap cut mirrored at `Interval` is
not built: its mirror's rows refuse an escalated `pcurve_envelope`
(`work/pcert/the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12.md`,
evidence added there). That is no embedding verdict. Over the 1,152-split scan
(`a_splits_section_is_one_ellipse_through_the_wall_and_one_or_two_arcs_through_a_cap`),
the 111 two-arc cap cuts (101 one statement, 10 two statements of one
locus, no half or quarter turn) read `Embedded` as built at both
scalars.

**No cut cone's verdict rests on `one_stated_conic`.** Two mutants were
switched in by environment on a scratch tree and never pushed, and each
was run over the whole `self_intersection_proves_injectivity` file
(165 rows) and the 111 two-arc cuts:

- `one_conic_read` answering `Some(false)` for every pair of ellipses, so
  no two ellipse arcs are ever one conic: 165 of 165 green, and 111 of 111
  `Embedded`. A cap cut's two shared arcs are read as one run (`runs_through`
  on the plane, `ruled_run` on the cone) when `continues` declines. So
  the positive body pin this row owed has no body to stand on: the
  admission is pinned by `injective`'s unit rows alone.
- `one_stated_conic` admitting every pair of ellipses: 111 of 111 still
  `Embedded`. Two rows go red, `a_nodes_corners_hold` (the `f64` ∩ on
  the grid refuses `Departure` at an edge) and
  `a_nodes_lens_is_parted_by_its_pencil` (a solid refuses `SecondOrder`
  at a node). Those are the body-level negatives. Their docs and the
  split rod's row now say so.

So the measurement this row was left owing is taken. The quarter turn is
not minted, the cap cut and the cut cones are `Embedded`, and the
admission's body negative stands on the node rows.
