---
id: a-margin-less-a-bound-answers-the-side-the-bound-does-not-show
kind: issue
title: A reading less an upper bound is decided on both sides, though a bound shows only one
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`Margin::less` and `Margin::less_floored`
(`crates/geom-core/src/predicate.rs`) subtract one `f64` bound from a
reading. Where that bound is an upper one, a positive margin is an answer
and a negative one is not: the true quantity may be smaller than its
bound. The decision answers all three signs all the same. It is the fault
that `Margin::at_most` and its siblings no longer have for a bound by
itself.

Each caller outside tests, by reading and not by running:

**The other side is asked too, so the pair is sound.** Each asks the two
ends in turn and, where they disagree, adds a straddle by hand. They are
`Margin::less_between` written out, and would record one verdict there.

- `crates/geom-core/src/solved.rs:169`, `:174` (`decide_reaching`): less
  the reach, then plus it.
- `crates/topo/src/boolean/edge_join.rs:1200`, `:1204` (`past`): the same.
- `crates/topo/src/replace_face.rs:5056` (`within_eps_along`): the same.
- `crates/geom-brep/src/pair_section.rs:5136` (`within_span`): less
  `along`, then plus it, but only to refuse.
- `crates/geom-brep/src/pair_section.rs:5446`, `:5452` (`clear_of`): less
  `along`, then plus it and twice the zero, at two meters.
- `crates/topo/src/props/settle.rs:598`, `:605` (`relation_step`): holds at
  the worst end less the change, fails at the best end plus it.

**Only the side that the bound shows is acted on.** The other sign falls to
a slower reading or an open answer, but it is on the record.

- `crates/topo/src/boolean/face_reading.rs:1022` (`RunBoxApart`): anything
  but positive is "not shown apart".
- `crates/topo/src/boolean/edge_join.rs:1810` (`FarShortOfATurn`): anything
  but positive asks for the gap a turn on.
- `crates/topo/src/props/settle.rs:532`, `:614`, `:617`: off the log, and
  they steer the walk.

**A definite sign is taken from the side that the bound does not show.**

- `crates/topo/src/replace_face.rs:4907` (`bound_within_eps`): `ε − gap`
  with `gap` an upper bound, and a negative margin read as "past ε".
- `crates/topo/src/one_record.rs:726` (`CellOnRecord`): the residual plus
  a certificate's sup bound; a sum past the band is reported as a cell off
  its record.
- `crates/geom-core/src/solved.rs:201` (`decide_lengthened`): the length
  plus a reach. `Zero` holds for every candidate; `Positive` holds for the
  farthest only.

- `crates/geom-brep/src/contact.rs:1410` (`bound_or_identity`), with no
  subtraction: a contact form's bound from above, held in `T` and decided
  through `Margin::of`.

**The subtracted number is a position or a chosen width**, and both sides
are answers.

- `crates/topo/src/boolean/ops/interior_cuts.rs` (`height_against_tube`):
  a height against each end of an extent, both ends asked.
- `crates/geom-brep/src/pair_section.rs:5000` (`SiteFootWindow`) and
  `crates/geom/src/curves/on_carrier.rs:1842` (`farther`): a heuristic's
  choice between sound candidates.

**The scaled doors** (`levered_at`, `bound_levered`, `metered_bound`), by
reading: each caller claims the side that its arm or gap shows. An arm over
a box that decides both ways takes its two ends (`Margin::levered_between`),
and so does a spline chart's sup stretch (`Margin::metered_sup_between`, PR
11061).

**A sup stretch bounds a parameter's metres from above at one member too**,
so there a `Zero` is shown and a definite sign says only that the bound is
past the band. Two ends cure the box and not this. The sites that act on the
definite sign, by reading:

| Decision | Taken as |
|---|---|
| `IsoImageRead::Domain` (three sites), `Boundary` at an arc rim's knots | the image is off its chart or its pattern: a definite refusal |
| `IsoImageRead::Boundary` at a side (`side_of`) | not on the side: an interior column's lane, or an arc rim's refusal |
| `IsoRow::AtDomainEnd` | an interior parameter: a definite refusal |
| `PcurveJointRead::Continuity`, `FitGap` | a gap: a definite refusal |
| `PcurveJointRead::SideEnd` | the joint's end is off the collapsed side, so its gap is asked |
| `PcurveJointRead::PoleJoint`, `VStretch` | the net's channel moves a point, so its branches are asked |
| `IsoImageRead::AxisU`, `AxisV`, `SeamSense` | the image moves, and which way |

None is a false pass: each refuses, or asks a question more. `AxisU`,
`AxisV` and `SeamSense` divide by a rate that a nonzero product does show,
and an envelope formed at either sense is a bound.

## A margin made from `Held` numbers

`Margin::held` and `Margin::held_levered` take one bound of each quantity
too, and answer a definite sign on both sides. The sites, by reading. Each
takes the side that its bound does not show for an answer:

| Function | Shown | Not shown, and taken as |
|---|---|---|
| `dihedral::classify_seam`, arm gate | past the band | a definite rejection at the arm |
| `edge_wedge::WedgeWalk::carry` | past the band | a cut finer (open) until the cap; then `spent`, or a refusal at the span |
| `contact::factor_crosses`, `end_read_factor` | either sign past the band | Zero, as "does not cross" |
| `contact::crossing_sign` | as above | both signs decided against, quoted as a rejection |
| `bound_side::read` | clear of the charge | Zero, as a tie, which refuses as uncertified on a spline face; Negative, as a definite charge refusal |
| `vtxfac::faces_holding_pierce` | clear of the charge | `CurvedSectorSideUnsupported` |
| `sectors::cut_ray` | off the line | Zero or past it, as "along the line": **this one goes on**, and names the ray |

## A computed floor answers one side, 2026-12-25

The same fault stood in check 4's floors and levers, which are readings
less a bound held in `Held<T>`: `Positivity::positive_held` refused one
below zero as a definite miss. `Margin::lower_bound` decides them now
(`crates/geom-core/src/predicate/held.rs`): positive, or undecided. The
Lipschitz floors (`Reach`) are so for a net, a circle and a line, whose
bounds are formed at `T` (`Held::bound_read`), and the apex parts' floor
(`ApexFloor`) and a net's levers are.

**Left in `projected.rs`:** the sectors and levers of a closed form
(`piece_sector`, `closed_form_meters`),
floors over a piece's box at `T` that are entered as readings. One not
positive is `SectorRefused`, told at rest as an image that "runs into its
chart's singular set", which is more than such a floor shows, and at a mint
as `LaneGap::Pose`. Leaving it undecided moves what a mint answers, so it
needs its own look and is not taken here.

The lists above are left too, on plain margins. None of the three sites
that take a definite sign from the wrong side is a one-line move:

- `CellOnRecord`: the gap it adds the bound to is itself "at most"
  (`spline_gap`), so two ends of the limb alone would still show a miss
  that is not there. The whole sum is an upper bound, and its refusal names
  a cell and a reading (`ClassReading::Definite`) that has to become an
  open one.
- `bound_within_eps`: its negative sign picks
  `ReplaceFaceError::ReanchorPastCarrierEnd` over an escalation.
- `decide_lengthened`: its `Positive` is `CarrierRead::Gap`'s "off the
  carrier", and one door for the exact candidate and the reached one.

## Done when

No caller takes a definite answer from the side that its bound does not
show, and a caller that has both ends decides once over them.
