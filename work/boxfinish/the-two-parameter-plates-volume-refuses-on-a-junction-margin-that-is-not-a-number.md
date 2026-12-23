---
id: the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number
kind: issue
title: The two-parameter plate certifies nothing with the switch's box arm off: its stops were a chosen ray, a select read term by term, and check 7's re-derivation over a box
status: closed
opened: 2026-11-24
closed: 2026-12-21
priority: P1
cost: M
branch: boxfinish/plate-past-the-junction
pr: 9719
---


Found by M12 (the probe lane, 2026-11-24; `probe/M12-REPORT.md` on
`boxfinish/probe-switch-off` at `0a6d17f556`), on main with PRs 7370
and 7480, the switch's box arm off.

`editor-core` `m10_3`'s
`the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`
is still red with the box arm off (31 replays, certified 0, refused
16, splits 15). At M10 all 30 volume refusals were
`props_meridian_on_surface`; PR 7370 re-posed that reading. Now:

- the root replay refuses as before on `ring_outer_locus_gap`
  (`[0, 1.0367]` on face 1v1, `[0, 0.9860]` on face 2v1);
- 21 replays: `VolumeUncomputable { face 7v1, ... "props_chart_junction_closed" }`
  with `MarginDiag(Invalid)`, at the inventory check: new, and the
  margin is not a number;
- 9 replays: `props_meridian_on_surface`, `[0, 32.302]`.

**Not measured:** what makes the junction's margin invalid (a quotient
whose divisor's enclosure holds zero is the suspect: `radius_gap`'s
precondition over a wide box), and why the ring's locus gap reads as
wide as the ring.

If the invalid margin is `radius_gap`'s, it is a later escape of PR
7370 and is fixed with
`the-radius-gap-reads-the-squares-rounding-at-far-scales`. It holds
the switch's deletion: the plate certifies nothing over two
parameters. (BOXFINISH orchestrator)

## Re-taken 2026-12-05 (M22b): the cause, and what reads it

- The refusal stands on main: 31 replays, certified 0; 21 refuse on
  `props_chart_junction_closed` with an invalid margin, 9 on
  `props_meridian_on_surface` with a valid wide one (`[0, 32.3]`). The
  normal-form reading changes nothing here.
- **What makes the margin invalid** (`m16::invalid_trace`, the deepest
  node that is no value while its children are, 33 of 33 asks): an
  `atan2` whose operand box holds the origin. *Corrected 2026-12-20
  (the designers, `analysis/design-fork/junction-margin-not-a-number`):
  no member's vector is zero. The junction is a rim closing on itself,
  so the turn's cross arm is zero at every member, but its dot arm is
  `r²` there (≥ 0.0081) and read `[−0.64, 0.87]`. The operand box holds
  the origin only by dependency loss: the rim's end and the slid axis
  point move together, which the interval subtraction cannot see.
  `[−7.3e-17, 3.7e-17]` was the cross arm alone.*
- **The expression reads it:** `props_chart_junction_closed` 33 of 33
  Zero by the normal form and by the first-order reading;
  `props_chart_loop_whole` 12 of 12 Zero; `props_chart_loop_turns` 10 of
  10 Positive.
- **With invalid margins read from the expression** (prototype arm A3):
  the plate certifies 0.125 of its box in 2 leaves (members 14 of 14
  equal), no junction refusal remains, and
  `the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`
  passes. What stops the rest: `positive_volume_exact` (15 replays),
  `props_meridian_on_surface` (9), `carrier_line_circle` (5).

So this row is an instance of the read door's question (`[ev]` PR 7852,
"validity" in its sentence) and closes with that unit, re-measured. A
turn taken between two directions that are the same direction at every
member is also a spelling question in its own right (why is an angle
asked of a zero vector); whoever builds the read door says whether the
junction should ask it.

## Measured with validity read from the expression (M22e2, 2026-12-05)

Probe 2, `probe/M22e2-REPORT.md` on `boxfinish/probe-2` at
`29e54a7f00`; the widened plate, 256 leaves, the side reader's casts
off the record. Every `props_chart_junction_closed` ask is
`MarginDiag(Invalid)` (476, 1,012 and 639 across the runs): a margin
that is not a number, not one of the wrong width. Reading signs from
the expression (the first-order reading) removes `dihedral_sign` and
leaves the junction, `loop_turns` and `loop_whole` as Budget: the
three-parameter box stays at 25 % certified. Reading the invalid
margin from its expression as well closes all of them: no Budget leaf
anywhere, the three-parameter box whole at ±0.05 in 14 leaves (160)
and at ±0.1 in 116 (25 % in 256 today), pairs in 3 to 15 leaves (16
to 100); 1,275 `f64` member rebuilds at centres and corners all equal
the nominal's decisions. What then bisects is `positive_volume_exact`
(111) and `carrier_endpoint_start` (4). Not measured: which
sub-expression is invalid; whether it is face 7v1. (BOXFINISH
orchestrator)

## 2026-12-20: re-taken after the two doors

**MOVED.** The plate still certifies nothing over two parameters with
the switch's box arm off. The junction's margin is still not a number
in most replays, and the root now stops at the profile, not at the
ring's locus gap.

Re-taken as M12 took it, on main `3cee88e99a`, ε 1e-9. The switch's
box arm was turned off as the probe does: `impl AtRestPolicy for
Interval` and `for Sym<T>` take the `f64` arm's `Leaf`, `TAKE_FINISHES`,
`leaf_completed`, `leaf_assembled_completed`, `leaf_as_finished` and
`take`, so a leaf is finished at the door. Editor-core compiled with
nothing else changed. A print at `drive::classify_replay`'s deciding
node named each replay's first escalation. Both edits were local and
reverted, with no production code left.

`editor-core` `m10_3_driver_interval::the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`:

| | M12 (2026-11-24) | M22b (2026-12-05) | main now |
|---|---|---|---|
| receipt | 31 replays, certified 0, refused 16, splits 15 | the same | the same: certified 0, refused 16 (`Budget(Leaves { max_leaves: 16 })`), splits 15 |
| the root | `ring_outer_locus_gap` `[0, 1.04]` | the same | `carrier_line_circle` (node 13, the profile), `[−0.308, 0.0118]` |
| `props_chart_junction_closed`, `MarginDiag(Invalid)`, face `7v1`, check `Inventory` | 21 | 21 | 17 |
| `props_meridian_on_surface` | 9, `[0, 32.3]` | 9 | 9, e.g. `[0, 0.363]` on `x ∈ [−0.16, 0]` |
| `carrier_line_circle` | none | none | 5 (the root and four leaves) |

So the read door does not lift the junction: its margin is no number
(an `atan2` of a box holding the origin by dependency loss, M22b as
corrected above). *Corrected 2026-12-20: the door does read an invalid
value on its expression (`Domain::Checked`, `Sym::decide_sign` →
`read::read`); it declined here at two opaque nodes on every ask,
both minted by `anchor_step`, the slide's place (the designers).* The test is red with the box arm off. It was not re-run here with
the switch on.

The stop: `geom_brep::props::closure::require_junction_closed`
(closure.rs:94), `decide("props_chart_junction_closed", gap.hi, band)`,
over the whole box `x, y ∈ [−0.16, 0.16]` and every leaf down to a
quarter of it.

**The smallest unit that would close it:** read an invalid margin on
its expression (M22e2's arm A3, which certified the plate in 2 leaves
and passed this test), or have the junction not ask an angle of a zero
vector (M22b: the two directions are the same at every member; *no
member's vector is zero, and the winding reads the same turn, so this
second option would not close the row, the designers, 2026-12-20*). The
first is the read door's own open question ("validity" in ERROR-DESIGN
E12's sentence, `[ev]` PR 7852), so it needs a design fork. The second
needs none: it is the junction's spelling, a turn asked only where the
two directions differ. Then re-take: M22e2 says what bisects next
(`positive_volume_exact`, `carrier_endpoint_start`), and now
`carrier_line_circle` at the root.

## 2026-12-20: the place node kind lands, and the junction no longer stops the plate

`boxfinish/place-node` (PR 9653) enters a place (DL5.2) as a node of
its own, `SymOp::Place` through `Real::from_place`: its point at the
read door, the point reading and the value channel; an unknown of its
own to the identity test; no value to re-valuation. The designers'
answer (`analysis/design-fork/junction-margin-not-a-number`). Measured
on the lane's branch with the switch's box arm off as the re-take
above did (local edits, reverted), ε 1e-9. Turning the arm off also
takes dropping the `Interval` and `Sym<T>` impls' `leaf_census`
override, which is typed on the box arm's `Replay` leaf, beside the
items the re-take names:

| | main (the re-take, opaque place) | with the node kind |
|---|---|---|
| receipt | certified 0, refused 16, splits 15 | the same |
| `props_chart_junction_closed` (every ask) | 272 Zero, 21 invalid (the designers on `69edb32daf`), 17 of the replays stopping there first (the re-take) | 440 Zero, 0 invalid |
| `props_chart_loop_whole` | — | 90 of 90 Zero |
| `props_chart_loop_turns` | — | 90 of 90 Positive |
| first escalation of the 31 replays (`drive::classify_replay`) | junction 17, meridian 9, `carrier_line_circle` 5 | `positive_volume_exact` 17, `props_meridian_on_surface` 9 (`[0, 0.36]`, `[0, 0.063]`), `carrier_line_circle` 5 (the root and four leaves, e.g. `[−0.308, 0.0118]`); none invalid |

So the junction is lifted and the row's test stays red on three other
stops; this row now tracks those. The door decided 214 margins through
a place here, all minted by `anchor_step` (a different population
from the table's: the 440 are every junction ask, decided by any
means; 152 of them were decided by the door through a place): the
junction 152 Zero,
`loop_turns` 42, `props_face_extent` 20, each the same at every place
of the axis (the PR's census). The cylinder face's flux is not: it
reads the slid axis point as a point
(`work/nearpoint/a-cylinder-faces-flux-reads-its-slid-axis-point-as-a-point.md`),
and feeds `positive_volume_exact`, which the door did not decide
through a place here. `rounding_bound` reads the same point as a
point (`work/boxfinish/the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point.md`,
the same class), but runs only where no place is minted.

After the review (values found by iteration went back to opaque;
`anchor_step` stays a place), the row's test and the three-parameter
plate at ± 0.05 were re-taken on the new head: every count above is
the same (440 / 0, 90 / 90, first stops 17 / 9 / 5, 214 through a
place; 17 leaves). ± 0.1 was not re-taken.

**How these are re-taken, and why no test pins them.** They exist only
with the switch's box arm off, which is a local edit to `topo`'s
`AtRestPolicy` impls (above), not a configuration a test can select;
the counts are read by local prints at `k_stats::classify`,
`drive::classify_replay` and the read door. So no test can hold them
on main as it stands; they are re-taken by hand, as here, until the
switch's box arm is deleted, when the row's own test reads them.

M22e's three-parameter plate (radius, depth and hole `x` moving; box
arm off; 256 leaves): at ± 0.05 the box certifies whole
in 17 leaves (M22e2: 160 on main's control), and at ± 0.1 in 83 (M22e2:
25 % in 256 on the control; 14 and 116 with its read-invalid
prototype). No
junction or chart-loop ask is invalid: `props_chart_junction_closed`
552 and 2,600 Zero, `loop_whole` 138 and 650 Zero, `loop_turns` 138
and 650 Positive. So the place was the whole cause there too, and
nothing is left for READREACH's
`an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`
from this body. Every bisect's first escalation is
`positive_volume_exact` (16 and 78). Invalid asks that remain, none of
them a stop: `side_at_infinity_denom` 24 and 120,
`side_at_infinity_winding` 12 and 154. (boxfinish/place-node lane)

## 2026-12-21: the three stops, traced

Re-taken on `boxfinish/plate-past-the-junction` (main `8e57f74293`
with PR 9653 merged), ε 1e-9, the switch's box arm off as the place
node lane took it (`Interval` and `Sym<T>` take the `f64` arm's
`Leaf`, `TAKE_FINISHES`, `leaf_completed`, `leaf_assembled_completed`,
`leaf_as_finished` and `take`, and drop `leaf_census`). Prints at
`drive::classify_replay`, `topo::props::rederive_faces`,
`geom_brep::props::curved::{cylinder_face, cylinder_boundary}` and
`Sym::decide_sign` named each stop and its parts. Every edit was local
and is reverted. Box coordinates are offsets from the nominal
(`hole_r` 0.25, `depth` 0.5).

| | main (the place node) | this branch |
|---|---|---|
| receipt | certified 0, refused 16, splits 15 | the same |
| first escalation of the 31 replays | `positive_volume_exact` 17, `props_meridian_on_surface` 9, `carrier_line_circle` 5 | `positive_volume_exact` 31 |
| invalid asks left undecided (none a stop) | `side_at_infinity_denom` 62, `side_at_infinity_winding` 32 (and 56 undecided on a valid margin) | 54 and 28 (and 56) |
| invalid asks the door decided | `contact_crossing` 832, `contact_touch` 576, junction 160, `loop_turns` 60, `loop_whole` 52, winding 2 | 728, 512, 228, 80, 72, 3 |

**`carrier_line_circle` (5): a true straddle of a chosen ray, now not
asked.** The profile's containment cast ray 0 (0.5 rad) from the
square's corner `(0, 0)` against the hole's two arcs. That ray's line
passes the centre `(1, 1)` at `cos 0.5 − sin 0.5 = 0.39816`, so its
margin `r − 0.39816` truly changes sign at `r = 0.39816` inside every
box holding it: read `[−0.308, 0.0118]` at the root, the truth's own
range. A graze is retried on the next ray, but the escalation stays on
the node's log and the drive bisects on it; no leaf holding that
radius could ever settle. The containment does not turn: the corner
stands at least `√2 − 0.41` outside the hole's circle at every member.
Fixed (PROFILE's ground, claimed on its log): a loop whose arcs decide
one carrier (`carrier_circles_identity`) is read as its disc
(`circle_side`); every other loop keeps ray parity.

**`props_meridian_on_surface` (9): a select's decision read term by
term.** Each stop's box has `r ∈ [0.09, ·]`. The seam's margin is
identically zero and the identity test proves it wherever
`radial_sag`'s `select_le_zero(q₀·q₁, …)` takes its arm; the decision
read encloses `q₀·q₁`, whose form is `1/16 + x/2 + x²`, monomial by
monomial: `[−0.0175, 0.0881]` over `x ∈ [−0.16, 0]` against the true
`(1/4 + x)² ∈ [0.0081, 0.0625]`. At `x ∈ [−0.08, ·]` the term-wise read
is already positive, which is why only the `0.09` boxes stopped. The
value channel is wider still and does not decide this: the radial
offset's axial part `d − d·1` reads `[−0.32, 0.32]` (truth 0), which is
what inflates the reported margin to `[0, 0.36]`. Fixed (SYM's ground,
claimed on its log): a decision that straddles term by term and is a
perfect square (`poly_sqrt`) is read as its root's enclosure squared.

**`positive_volume_exact` (now 31): check 7's interval re-derivation,
which is no straddle.** The volume is `d·(4 − πr²)`, at least 1.18
over the whole box. At the leaf `r ∈ [0.17, 0.25]`, `d ∈ [0.34, 0.42]`
(truth `[1.293, 1.642]`) it reads `[−1.80, 4.72]`. `rederive_faces`
re-reads each face in plain `Interval` about the shell's corner
`c = (0, 0, d)`, whose `z` is itself `[0.34, 0.42]`, so a vertex and
the corner it is read about move together and the subtraction cannot
see it. The flux widths, summing to 19.56 (the volume's 6.52 times
three):

| face | read | truth |
|---|---|---|
| cap with the hole (1v1) | `[−3.36, 3.36]` | `d·(4 − πr²)`, positive |
| other cap (2v1) | `[0.34, 2.61]` | |
| sides through the corner's `x` or `y` (3v3, 6v1) | `±0.49` each | 0 |
| far sides (4v1, 5v1) | `[−0.04, 3.08]` each (area `[0.52, 1.0]`) | `4d ∈ [1.36, 1.68]` (area `2d`) |
| half cylinders (7v1, 8v1) | width 1.18 each | |

**The cylinder flux's place term is not what widens it.** In the half
cylinders, `(origin − 0)·va` reads `[−0.236, 0.600]`. Nearly all of
that is `va`'s radial part (read `[−0.22, 0.59]`, truth `2Rd ∈ [0.116,
0.21]`), and the chart area reads `[−3.96, 1.57]` against `−πd`. The
place term `δ·(â·va)`, with the slid `o_z ∈ [−0.27, −0.11]` and `va_z`
read `±0.053`, is `±0.014` a face. That is 0.06 of the 19.56, 0.3 %
(`work/nearpoint/a-cylinder-faces-flux-reads-its-slid-axis-point-as-a-point.md`
has the measurement).

**What would lift it, and why it is not taken here.** The walk's own
sum at `Sym<Interval>` is a certified value with its expression. Read
through the funnel at the scalar (`read_sign`, so the read door) before
the re-derivation, it decides `Outer` over the whole root box (its
value channel reads `[−17.3, 21.2]`). With the two fixes above the
drive then certifies the plate whole: certified 1, refused 0, splits 0.
That was a local prototype, reverted. Two viable answers, and the house
rules do not pick one:

- read check 7's sign at an exact witness from the walk's own sum
  through the door, and fall back to the re-derivation where the door
  leaves it open;
- or keep the re-derivation as the only certifying read and make it
  dependency-aware (each face about a corner it moves with, or re-read
  at the symbolic scalar and enclosed through the form).

The first changes what certifies check 7 for every body finished at a
box scalar. That is the orchestrator's (or Ev's) call, so this row
stops here.

**The row's test, once the volume reads.** With every stop lifted the
box certifies whole, and the test's `splits >= 1` ("a box wider than
the certification width should not certify whole") is then the wrong
assertion: the hole never meets the square over this box, so nothing in
it turns. It is re-cut with the volume's unit.

## Closed (2026-12-21, PR 9719)

The third stop was decided as a design fork without Ev, by two designers in agreement
(`analysis/design-fork/check-7-volume-over-a-box`). At an enclosing scalar, check 7 reads the
role walk's own sum through the scalar's sign read, which at `Sym<Interval>` is the read door.
The interval re-derivation certifies only at scalars that round. Built in PR 9719 beside the two
fixes above.

Re-taken with the switch's box arm off, ε 1e-9, as the 2026-12-21 section took it:

| | main (the place node) | PR 9719 |
|---|---|---|
| receipt | certified 0, refused 16, splits 15 | certified 1, refused 0, splits 0 |
| first escalations | `positive_volume_exact` 17, `props_meridian_on_surface` 9, `carrier_line_circle` 5 | none |
| invalid asks left undecided | `side_at_infinity_denom` 62, `side_at_infinity_winding` 32 | none on the one replay's path to a stop |

With the switch on the plate certifies whole too. Its whole-certifying half-width is now about
0.244, where it was 0.148.

The test, renamed
`the_two_parameter_drive_certifies_the_plate_whole_and_accounts_for_all_of_it`, asserts that the
box certifies whole. `a_band_parameter_certifies_normally_and_prices_nothing` moved to ±0.245 so
that it still splits.

What the change costs elsewhere: the tilted cut's leaves now part where the pair walk's parting
was latent behind the undecided volume check. That is ATTEMPTS'
`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`,
whose 2026-12-21 note lists the six rows. (boxfinish/plate-past-the-junction lane)
