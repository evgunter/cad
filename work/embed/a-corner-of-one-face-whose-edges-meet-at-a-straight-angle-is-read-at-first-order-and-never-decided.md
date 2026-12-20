---
id: a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided
kind: issue
title: A corner of one face whose two edges meet at a straight angle (a smooth joint) is read at first order, where the rate is zero at the vertex, so no cell decides it and a valid filleted corner refuses
status: closed
opened: 2026-12-06
priority: P1
cost: M
refs: [a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell, five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep, a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation, a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving, a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run]
closed: 2026-12-20
---


## Finding

From the no-run-gate lane's signs measurement for PR 8533 (2026-12-06;
probe `embed/no-run-gate-signs-probe`, base `bbb8bad3b4`, gate profile,
`f64`, logging only).

**The body.** `crates/sweep/tests/band_turn_overrun_fillet_model.rs`,
`the_model_reads_the_box_corner_by_hand_and_every_witness`, the case
"the box corner leaning square", in both fillet orders: a valid
filleted box corner, refused. It is the body PR 8533's decision 1
cites as the harm of a cell's width.

**What refuses.** With the widths read as signs (the lane's switch
S1) the pair decision 1 names, plane `2v1` against the fillet's
cylinder `9v1`, certifies asked alone. The body still refuses on
plane `2v1` against face `12v1` across their shared circle `20v1`
(a crease of 5.2e-7 rad), with the widths in and with them read as
signs alike.

**Why.** At vertex `14v1`, face `12v1`'s boundary passes from circle
`20v1` into ellipse `8v3` with a continuous tangent: their unit
tangents away from the vertex have a dot product of −1.0000, so the
corner is a straight angle. Circle `20v1` is a chart line of `12v1`.
`leaves_line` (`crates/topo/src/injective.rs`) asks at first order
whether the ellipse leaves that line toward the face. At a smooth
joint that rate is zero at the vertex (read `[−5e-324, 5e-324]`), so
the first piece of the walk straddles zero at every halving: 112
unread walks, all at this corner. One order up is decided: the second
derivative of the rise is 0.1 in chart units at every width from 1e-1
to 1e-9 (an `f64` estimate; no enclosure of a chart curve's second
derivative exists today).

**What it is not.** Tier 3 keeps no tie at `14v1`
(`tied_vertex::tied`: sine decided zero, sense decided negative, so
opposed rays and no tie by definition), and no edge here is an
`EdgeClass::End`. So it is not one of the tangent contacts of two
faces that PR 8533's decision 2 reads; it is a reading of one face's
own corner.

## A sibling

`a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell`
(P3, design): a curve tangent to an axis's columns at a corner's
vertex is graphed over that axis in no cell, at any size. Both are a
first-order reading at a corner asked where the first order vanishes
at the vertex.

## Earlier sightings of the same class (added 2026-12-06, from the designers' reading)

This is the third sighting of a line running tangent into a curve at
a face's corner:

- `work/embed/a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation`
  (closed, PR 7320): on a plane's chart, answered by reading the two
  edges as one run through the vertex. Its section "Why not the
  second-order reading" records the two reasons that reading was set
  aside then: it exists only where the next edge bends to the face's
  side, and it needs a decision that the edge does not dip back
  across the continued line. PR 8533's decision 2 now supplies the
  second in kind (a depth, within ε).
- `work/embedcorner/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving`
  (PR 8036): the plane case's second half; its "What a fix needs"
  says of the cylinder "likely the same reading; not measured".
- `work/embedchart/a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`
  (open, P2): the run reading is not wired on a cylinder, a cone or a
  sphere (`reading_in`'s `Reflex::Unread`). The witness here sits in
  that hole.

## Measured (2026-12-06, `embed/corner-run-probe` @ `8544713ca0`)

**A correction to the finding above.** "A crease of 5.2e-7 rad" is
wrong. 5.2e-7 rad is the angular span of the arc `20v1`, which is
5.2e-8 m long. The faces along it (plane `2v1`, cylinder `12v1`) meet
at a right angle.

- `12v1` is a cylinder (r = 0.1, axis −y). On its chart `20v1` leaves
  `14v1` along +u and `8v3` along −u. The rise of `8v3` off the line is
  0.1·(1 − cos t): rate 0.1·sin t, second derivative 0.1·cos t.
- **The one-run reading does not present this corner**, even with the
  surface-kind table switched off (`CR_RUN`). `run_from_line` runs and
  `present_curved` refuses at every cell: the arc's far end `13v1` and
  the ruling `25v1` are within 5.2e-8 m of the vertex, so the run
  arm's clearing never passes. Verdicts are identical with the switch
  off and on.
- **Read one order up, the pair certifies** (`CR_M`: the piece at the
  vertex is let through where the least second derivative over it is
  positive). `2v1` × `12v1` alone is `Embedded` in both fillet orders,
  presented by the line reading; 21 splits where it took 88 to refuse.
  The rate at the vertex reads [−5e-324, 5e-324] at every width, the
  least second derivative 0.1, so the depth is 0 m.
- **Reach.** Under `CR_M`, 18 walks on 4 bodies are let through; the
  only verdict that moves is this body's. Three presentation pins that
  name the run as the reading now present by the line. Under `CR_RUN`,
  two pins that say a corner is NOT read
  (`a_curve_tangent_to_a_rim_at_the_corner_is_not_read_by_the_line`,
  `a_curve_that_rises_back_across_the_rim_is_not_read_by_the_line`)
  now present by the run; whether the run's region is sound there was
  not measured. No body pinned must-refuse turns `Embedded` under
  either switch.
- **The body still refuses**, at a third place:
  `two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`.

## Design

Decided (Ev, PR 8624, 2026-12-06). The corner is the second case of
one principle in `[topology.tiers]`: a side is read at its order of
contact. At this corner the first-order rate vanishes at the vertex, so
the side is read one order up: the second derivative's one sign over
the piece, and a depth within ε. Tier 3 keeps no fact. The unit is
`a-straight-angle-corner-of-one-face-is-read-one-order-up`.

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1).

**(1) The witness.** The box corner leaning square, both fillet orders,
plane `2v1` against the fillet's cylinder `12v1` alone through
`clearance::embedded` (depth 40, 65,536 pairs):
`sweep::all band_turn_overrun_fillet_model::the_box_corner_leaning_square_reads_its_straight_angle_corner_at_order_two`
asserts it `Embedded`, and passes at ε 1e-9 and 1e-12 (2.6 s). At 1e-6
the pair's assertion passes too, and the row then fails on its second
assertion: the whole body reads `Embedded` where the row pins
`Budget` on `6v1`/`9v1`. That half belongs to
`two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`,
not to this row: at 1e-6 the pin is red on main, reading better than it
pins. `the_model_reads_the_box_corner_by_hand_and_every_witness` passes
at 1e-9.

**(2) What moved.** `embed/corner-order-up` (PR 9110, closed
`a-straight-angle-corner-of-one-face-is-read-one-order-up` on
2026-12-14): the corner at `14v1` is read one order up.

**(3) Cause.** Nothing of this row's witness refuses at any ε measured.

**(4) Class (a)**, closed by what landed: the pin above.

## Closed (2026-12-20, EMBED orchestrator)

Closed on the re-measure above: on main the witness reads `Embedded` at every ε and scalar measured, by what landed. Any refusal still standing in the same body is another row's, named in that section.
