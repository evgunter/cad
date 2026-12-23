---
id: the-side-readers-ray-rides-the-body-it-reads-over-a-box
kind: unit
title: The side reader's ray rides the body it reads: over a box it is a family of rays, and every reading subtracts two stored copies of one moving quantity
status: closed
opened: 2026-11-24
priority: P1
cost: H
branch: boxfinish/fixed-ray
closed: 2026-12-05
pr: 7848
---


Weighed by two designers (2026-11-24; the record is on
`analysis/design-fork/the-aimed-faces-advance-is-zero-only-through-its-first-edges-incidence`,
the reports on `boxfinish/briefs` under
`probe/briefs/fork-side-reading/`), who agreed after one round. It
changes no ratified text, so it was ruled by the orchestrator and not
put to Ev. It carries three rows that stand before the switch's
deletion: `the-aimed-faces-advance-is-zero-only-through-its-first-edges-incidence`,
`a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide`,
`a-moving-face-whose-normal-has-no-zero-component-reads-its-side-only-over-a-narrow-box`.

## The defect

`topo`'s side reader builds each aimed ray from the body's own stored
values at the lane scalar (`side_reader::loop_aim`: a point of the
face's first edge, stepped into the face). Over a parameter box the
ray is therefore a family of rays that rides with the body, and every
reading measures one stored value against another that carries the
same moving quantity: the aim against the face's plane, against
another edge's line, against a vertex. An enclosure does not record
that the two are one number, so a reading that is one number at every
member comes out as wide as the box and the ray is set aside. The
three rows are that one subtraction at three sites; two more rows are
the same defect
(`the-ray-walks-curved-and-fallback-readings-subtract-an-aim-from-a-carriers-own-origin`,
`an-aimed-rays-own-direction-is-read-on-a-selected-frame`).

Nothing consumes the ray: it is scratch, and any ray from outside
reads the same side. DESIGN `[scalars]` makes a continuous value that
depends on none of the document's variables a choice, not a claim, and
`geom-core`'s DL5.2 says a place the code chose to evaluate at is
never a `T`. The reader builds the ray as if it were a claim.

## The final state

1. **The ray is a place.** Its aim and direction are plain numbers,
   chosen as today and read off the middle of their enclosures, in a
   type that cannot hold a boxed value. Per scalar: at `f64` the ray
   it is today, bit for bit; at `Interval` and `Sym<Interval>` one
   line for every member, each reading enclosing every member's
   reading of that line; at a dual, the base value's line.
2. **Each reading takes one stored thing against the line.** A plane's
   advance reads the plane against the exact line; its width is then
   the members' real difference.
3. **Whether the ray crosses a planar face is the turn of the face's
   loops seen along the ray**, about the ray's own point: no crossing
   point is formed, so each vertex's enclosure enters once.
4. **A crossing definitely behind the first counted one stops
   nothing** ("definitely behind" is past the first count by more than
   the band, since crossings in band of each other are summed).
   Separable from 1 to 3; its soundness wants its own rows.
5. What sets a ray aside is otherwise unchanged.

Every caller of the reader gets the same reader and the same
guarantee, with no certificate needed: check 7 and check 10 in the
finish, the standalone tier-3 doors, the role reads during
construction (the pieces sort, the census's role gate, shell
classification), and point containment's side for a ray that crosses
nothing.

**Not built here:** reading the side at one member of the box and
carrying it by the embedding certificate. Both designers hold it as a
sound second layer for check 7 alone, wanted only if a body's
embedding certifies over a box that no fixed ray reads. M14 (the probe
lane) measures whether any measured body is of that kind; building it
adds a sentence to DESIGN `[topology.tiers]` and so would go to Ev.

## Done when

- At `Sym<Interval>` the door's unit slab reads its side by rays at
  `1 ± 0.45` and the tilted bricks
  (`side_reader_boxed_brick_rows::tilted_cap_rows`) at widths the
  riding ray does not reach, every read the members' side at members
  across the box. The widths are measured, not set here: M14's hand
  collapse (below) is the floor, and each stop above it is held to a
  real cause.
- Each ray reads up to the width at which a member's crossings truly
  change and no further (a wall's ray aimed 0.19 under a top edge that
  moves 0.25 does not read for every member, correctly), with a row
  per body holding the stop to that cause.
- No side moves at `f64`: aims, rays, advances and edge gaps bit for
  bit, the turn's decisions the same over the suites and the tour, and
  HONEJOIN's tie census unmoved.
- The three rows' closing tests are restated as the designers gave
  them: the advance row's retires (the own crossing is truly as wide
  as the box); the wall row's becomes "the body reads at ± 0.25"; the
  tilted row's stands with its turn read along the ray.
- A family that turns inside out within its box is refused, not read.
(BOXFINISH orchestrator)

## M14 (the probe lane, 2026-11-24)

`probe/M14-REPORT.md` on `boxfinish/probe-side-reading` at
`9de1e63216`. The ray's aim and direction collapsed by hand to the
middle of their enclosures and nothing else changed, at
`Sym<Interval>`, widths ± 0.05, 0.1, 0.25, 0.45.

- **Sound:** no boxed reading in any run is the wrong side, per aim or
  per reader (100 `f64` members checked).
- **It reads further:** the slab's top cap 0.25 to 0.45, its walls
  0.05 to 0.1; a tilted brick's own answer from 0.05 to 0.1 (to 0.25
  on the gentler tilt with the turn read along the ray). Per aim it
  trades the edge-gap stop for an advance or a winding stop one or two
  widths later.
- **Reading the turn along the ray is not uniformly a gain by
  itself:** the lined brick's bottom cap drops from 0.45 to 0.25, and
  one wall of the steeper tilt loses a width. The collapse leaves the
  advance and the other readings as they are, so this is a floor and a
  warning, not the design's reach.
- **Plain `Interval` builds none of these bodies** at any width (the
  extrude and the fixture's strut refuse at an edge's endpoint
  certification, enclosure `[0, 2w]`), so no side reading is reached
  there. The "Done when" above no longer asks for it.
- **Tier 3′'s embedding census by itself** passes the axis-aligned
  bodies at every width where edges carry stated lines, and is
  undecided on a tilted cap from ± 0.05
  (`the-embedding-census-is-undecided-on-a-tilted-moving-cap`). So a
  tilted body's finish does not pass over a box whatever the side
  reader does, and the one-member layer has nothing to offer there.
- **The second layer's condition** (embedding certifies where no fixed
  ray reads) is met by one fixture at one width under the hand
  collapse (the brick with no edge lines at ± 0.25, stopped on an
  advance of `[-15.8, 3.46]`), which is the reading the unit's point 2
  re-poses. It is re-asked on the built unit, not decided on the
  collapse.
(BOXFINISH orchestrator)

## How the place is read (weighed 2026-11-28, four more rounds)

The final state above says the ray is a place "read off the middle of
the aim's enclosure", and both designers first said that changes no
ratified text. It does: the reader is generic over `T: Decide`, which
grants no read of a value's bracket; the read is `Bounds`, whose users
are a ledger with one entry per ratification. The unit's implementer
found this before building. After four rounds the two designers agree:

- **The place of a line is made by one constructor**, in `geom`'s place
  module beside the existing place evaluators and their pinned private
  step, **bounded on the bracket read alone**. It takes a point and a
  direction held at `T` and reads the middle of their enclosures. The
  only evaluator that takes it is the ray.
- **The side reader reaches it as a door its scalar supplies through
  the at-rest policy**, as the shell door is supplied today, the bound
  spelled on the door type's constructor. No bound climbs the reader's
  three call chains, and no method is added to any scalar.
- **The `Bounds` ledger gains one entry** for the reader's aim, stating
  that it is necessary (the ray must be one line for every member, and
  only values at `T` say where the face is), that it decides nothing (a
  place has no accessor; every branch is a named predicate on what is
  evaluated there), and the admission test: what is decided at the
  place is the same at every place it could have been (any line from
  outside a region reads the same side; where a selection bounds no
  region, the first ray's side, as `[ev]` PR 6592 ruled).
- **`geom-core`'s README, DL5.2, gains one sentence** saying a place may
  be read off a value this way.
- **The #990 ruling is unchanged**: its "one projection" is how a
  derived quantity leaves a door outside the seams; a place is made
  inside a ledgered seam and leaves no door.

**Rejected:** a `place()` projection on every deciding scalar (it is a
bracket reader on every scalar, callable from every crate, and needs
#990's text amended); `Decide + Bounds` on the reader (the bound climbs
to every public door); the driver handing down its `f64` build (a
finish could then not be asked without a driver).

**A dual.** No ray of duals can be built from a place (the private
step is bounded on a tangent-free scalar, and DL5.2 says a place is
never a `T`). Until a whole body can be read on its values, the reader
at a dual keeps today's ray; at `Dual<f64>` that ray is already one
line. A value view of a body is its own row, not this unit's.

**Also from the rounds:** the turn read along the ray is not shipped as
a uniform rule until the lined brick's bottom cap is explained; the
reach numbers are re-taken with the real private step at `Sym` (which
mints unknowns, so no identity is proved through the ray).
(BOXFINISH orchestrator)


## Re-weighed with the form reading, as one question (2026-12-05): the door is withdrawn

Ev asked on PR 7835 whether the fixed place was a fix for one case of
a general issue. Three fresh designers weighed it with PR 7852 as one
question
(`work/boxfinish/an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches.md`)
and agreed after one round:

- **The place door of this weighing is not built.** A line computed
  from the body is a built value, legitimate under DESIGN `[scalars]`,
  and it keeps its relation to the face at every member. The
  measurement read as showing the ray had to be fixed (the tilted
  cut losing certified mass) was the leaf's record holding the
  reader's route: with the casts off the record the cut certifies
  whole on the riding ray.
- **Whether one line for every member still buys reach** is measured
  four ways (M22c: the riding ray; with the form reading; with a
  first-order reading; one fixed line). If it does, the reader uses
  the mechanism already on main and no second one.
- **`Real::chosen_point` is on main** (PR 7659, PR 8270): a point of a
  value's enclosure returned as a value of the same scalar, on every
  scalar, with no gate. It is in substance the projection this
  weighing rejected and the direction Ev held back on PR 7155. It is
  put to Ev on PR 7835: ratified with a README sentence and a gated
  list of callers, or taken out.
(BOXFINISH orchestrator)

## Closed (2026-12-05): not built; the general reading reaches further

Draft PR 7848 built the fixed ray (`geom::LinePlace` behind
`topo::AimDoor`) and is closed unmerged; its branch
`boxfinish/fixed-ray` stays. The measurement that decided it (M22a.2
and M22c arm 4, two lanes, `work/boxfinish/log.md` 2026-12-05):

- A first-order enclosure of the same asks, computed from the
  expressions the symbolic box scalar already carries, moves the side
  reader's widest half-width on the fixtures from 0.2 to 0.45 (brick)
  and 0.05 to 0.3 and 0.15 (the two tilts) with the ray as on main, and
  to 0.45 on every body once invalid margins are answered too. The
  fixed ray reached caps to 0.45 and walls to 0.2.
- No wrong side in 100 members × 9 widths × 5 bodies; 903 `f64`
  rebuilds of certified leaves equal the witness's.
- With the fixed ray, what was left standing on the lined brick was one
  winding margin on a face the line never crosses, the same
  invalid-margin reading the general arm answers.

So the ray's width over a box is an instance of the wide-support
question (`an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches`),
answered at the read and not at the ray. `[ev]` PR 7835's door is not
built for it; what is left of that PR is `Real::chosen_point`, already
on main. The rows that waited on this one wait on the read door.

## `Real::chosen_point`, measured and re-weighed (2026-12-06)

Measured (M25, `boxfinish/probe-2`, `probe/M25-REPORT.md`): main with
`geom_brep::surface_anchored_at` reading its point as it is.

- Default tolerance: only PR 7659's own row fails.
- ε 1e-12: the tipped rod of `sweep`'s `parallel_cylinder_join` stops
  finishing in both operand orders (`props_cylinder_circle_off_axis`
  at 1.3074e-12), and `editor-core`'s far-off carrier row reads
  1.5357e-12, outside its pin. The width is PR 7349's enclosure of a
  lifted line direction, levered along the face's seam lines.
- Over a box: the three-parameter plate drives identically; its volume
  with depth varying ±0.02 reads [0.873, 2.931] on main and is unread
  without the point.
- The anchored surface is a local of the measure
  (`topo::props::face_anchored`, its only non-test caller); nothing
  stores it.

The three designers, after three rounds on these numbers
(`probe/briefs/fork-wide-support/round-10.md`, `round-11.md`,
`round-12-sign.md` on `boxfinish/briefs`): `chosen_point` comes out of
every scalar, and the one operation that slides a surface's stored
point reads its number inside itself. Nothing carries the number out,
and at a scalar that carries a tangent no place is read. No type holds
the condition: the slid origin's coordinates can be read back, so the
sentence, the one call site and its `Bounds` ledger entry hold it. The
second state they put to Ev and advise against is nothing in its
place.
(BOXFINISH orchestrator)
