---
id: the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric
kind: issue
title: The torus-wall-corner body rows still refuse Departure on a plane cap against its torus after the plane reads its spiric (PR 8050), at an exit no one has traced, and the lens now takes 74 s at opt-level 1
status: closed
opened: 2026-12-03
closed: 2026-12-24
priority: P3
cost: M
pr: 9422
---



## Finding

Found by `embedchart/torus-wall-corner` when it merged main after PRs
8046 and 8050. The body suite
`crates/sweep/tests/a_torus_wall_corner_waits_on_the_planes_side.rs`
was written to pin the plane's exit: before 8050 a plane face bounded by
a spiric had no chart image of it
(`curved-presentation-reads-plane-and-cylinder-images-only`, now
closed). 8050 reads a spiric's image on its cutting plane by its
enclosures alone (`Form::Row` in `injective.rs`, `Form::of`).

Measured on the branch after that merge (`bec8c1eb6f`, `sweep --test
all`, dev opt-level 1), both rows still pass: `Departure` in all ten
runs each, the refused pair holding a plane.

- **The pierced ring**: plane × torus in every run, as before; 66 s
  (was about 46 s on the same box).
- **The lens**: the first refused pair moved from plane × plane (the
  end square against its side) to **torus × plane** in every run; 74 s
  alone (was 2 to 3 s).

On the PR gate's runner (head `0b3a9a999e`, the `ci` profile's slow
set) the two run 73 s (the pierced ring) and 84 s (the lens), against
7.2 s and 1.0 s there before the merge.

So the plane side is now read and the refusal comes from somewhere not
traced: the torus's wedge two-wall corners
(`a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run`),
the square run
(`a-run-turning-square-at-its-vertex-is-signed-by-no-separator`), or a
`Form::Row` side that no separator signs. The suite's name and pins
("waits on the plane's side") describe the old exit.

**Owed**: trace each body's refusing pair to its site, re-pin the rows
at that named exit (and rename the suite), and decide whether the
lens's 74 s is the depth walk of an unsigned `Form::Row` side or
expected cost.

## 2026-12-05: the lens holds; the pierced ring's exit is the torus side

`embedchart/torus-wedge` reads the lens's torus corners (wedges of two
wall images) over `u` as one run. Measured on
`embedchart/torus-wedge-measure` (census door `TMP_GATE`, dev opt-level
1), before and after the fix:

- **The lens** refused `Departure` in all ten runs, torus × plane, the
  torus `Structural` at `present_walls`' wedge return. It is now
  `Embedded` in all ten, about 2 s each. Its row is re-pinned there
  (`the_lens_holds_in_every_pose`).
- **The pierced ring** is unchanged: `Departure`, plane × torus, in all
  ten runs. The refusing pair reaches the depth floor (`Depth { 40 }`)
  with the plane presented and the torus side `Local`; no reading of a
  wedge is reached (it has none). Which arm leaves the torus `Local`
  there is not traced.

The suite is renamed there too, to
`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs`.
Still owed here: the pierced ring's torus exit.


## Measured on the gate's landing census (2026-12-15): a third body, its exit traced

The EMBEDGATE landing census missed one test, which is red on
`embedgate/gate` and green on main `adb627477f`:
`sweep::all`
`a_coaxial_kiss_along_a_circle::a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form`
(`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs:1145`). That makes
it a **gate-landing blocker**: the fixture's cut builds on main
(`less`, `:772`), and the at-rest gate refuses it.

**Measured.** In CI's closure config (`--profile ci`, opt-level 1) the
refusal is identical, in about 3 s, on `embedgate/gate` `02521bcdfc`,
`0d02075ee8`, and PR 9405's head `ee53519844` (the cusp across a tie,
which does not move it). It is
`EmbeddingUncertified { Uncertified { 1v9, 3v1, Edge(7v7), Departure } }`.
That is Plane `1v9` against Torus `3v1` across their spiric edge `7v7`,
read as `Crease(Convex)`. Faces, edges and kinds come from a probe that
was measurement only, at the gate's refusal on `ee53519844`.

**The exit, traced.** The probe printed `first_order`'s returns and
refusal sites:
- It is the **both-stuck refusal**. At depth 18, near
  `Near { edges: [(0, 4)], vertices: [8v1] }`, the plane's part and the
  torus's are each stuck at vertex `8v1`
  (`Stuck::Vertices([8v1])` on both). `stuck_together`
  (`crates/topo/src/injective.rs:19491`) holds, and `lens` reads no
  lens's node there, so the pair refuses `Departure` at once
  (`injective.rs:18244`). The refusal names the near edge `7v7`, not
  the vertex
  (`work/embed/the-both-stuck-refusal-names-the-pairs-first-near-edge-not-the-vertex-it-is-stuck-at`).
- On the way down, 47 of the pair's splits were `first_order`'s
  unpresented return, with the plane `Unpresented::Local(None)`.
  Another 4 were its last return.
- Where both faces present, the plane is a `Zero::Curve` whose form is
  `Row` of the spiric (major 2, minor 0.5, offset 0.3), read alone with
  no run. The torus is a `Zero::Curve` whose form is `Wall` (the same
  spiric's wall image). Each carrier signs the other's piece
  `unsigned`.
- So the plane is typed stuck by its row (`unsigned_by_row`,
  `injective.rs:18864`), and the torus is stuck at the same vertex.

This is the shape this row describes: a plane cap against its torus,
the plane read by its spiric's `Row`, refused `Departure`. Here the exit
is named: both stuck at a vertex the two share at the spiric's end, with
no lens there. Placed on this row by shape and by that exit.

## 2026-12-15: the plane's side read in closed form (`embedchart/spiric-exit`)

**Trace (the coaxial kiss's notch, on main + `embedgate/gate`).** At
`8v1` the torus `3v1` is `Structural`, and rightly: its corner there is
the spiric's wall (`7v7`) against the floor's parallel (`8v3`), reflex
on the torus's side (`leaves_graph`'s `Leaves::Reflex`; `line_onward`
refuses the run). So the one arm left is the torus's carrier signing
the plane, and the plane's side was the spiric's cap read as
`Form::Row`, which has no `ψ` (`Curved::psi`), so `unsigned_by_row`
typed it stuck. Owner: this track, the plane's reading of its spiric.

**Fix.** `Form::Cap` (`CapImage` in `injective.rs`): the cap row's
closed form `q + m·f(t) + a·sin t` in space, whose `ψ` against its
torus's carrier is formed drift by drift before `t` is read, so reads
rounding at any width; and against a linear separator. A row read in a
frame, or on a horn or spindle carrier, stays a `Row`. Pinned by
`a_spirics_cap_reads_zero_on_its_own_torus_alone` (and its crossing
negatives); four mutants red.

**Measured.**
- The notch: `1v9 × 3v1` now resolves (33 splits, 9 certificates). The
  fixture's cut then refuses `Budget { Pairs 65536 }` on `3v1 × 4v1`,
  the torus's two faces across their closed parallels, about 200 s:
  `3v1` is `Structural` at `present_chart_in`'s `Unplaced::NoSheet`
  there, 36.6k of the run's 36.9k `first_order` calls. That is EMBEDWALK's
  `a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced`, reached
  here as exhaustion rather than a refusal. Not re-homed.
- The pierced ring: `Embedded` in all 30 asks (five poses, two scalars,
  three ε rows) but `Interval` turned about the generic axis at 1e-12,
  which refuses `Departure` on plane × torus (`3v1 × 6v5` across
  `5v7`), not traced. Re-pinned as
  `the_pierced_ring_holds_against_its_caps_plane`.
- The tie bar's three refusing ops are `Embedded`: re-pinned as
  `germ_plane_torus_frame::the_tie_bars_every_op_is_embedded`.

Still owed here: the pierced ring's one 1e-12 `Interval` exit; the notch
waits on EMBEDWALK's row.

## Landed (2026-12-15): PR 9422 at c4d182b58a

`Form::Cap` merged after dual Opus review: the tie bar's ops and the
pierced ring's moved poses are Embedded and re-pinned; the gate witness
now waits on EMBEDWALK's
`a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced`, so this row
no longer blocks the gate (P0 → P3). What stays open here is the one
residue: the pierced ring turned about a generic axis at `Interval`,
ε 1e-12, refuses Departure on plane × torus (pinned by
`waits_on_the_plane`, untraced).

## Closed (2026-12-24, tracker clean-up): merged into `the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12`

Everything else that this row owed is done: the lens and the pierced ring are embedded and re-pinned, and the notch's exit was traced (PR 9422). The one residue is an untraced refusal of a torus against a plane at `Interval` and ε 1e-12, which that row now lists with its other witnesses of that shape.
