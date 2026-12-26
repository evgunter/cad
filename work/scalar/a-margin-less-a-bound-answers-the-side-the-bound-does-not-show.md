---
id: a-margin-less-a-bound-answers-the-side-the-bound-does-not-show
kind: issue
title: A reading less an upper bound is decided on both sides, though a bound shows only one
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
pr: 11299
---

`Margin::less` (`crates/geom-core/src/predicate.rs`) subtracts one `f64`
bound from a reading. Where that bound is an upper one, a positive margin
is an answer and a negative one is not: the true quantity may be smaller
than its bound. The decision answers all three signs all the same.

Each caller outside tests that is left, by reading and not by running:

**The other side is asked too, so the pair is sound.**

- `props::settle::relation_step`: a relation holds where its worse end reads
  `Zero` or `Positive`, and fails where its better end reads `Negative`. That
  is no one sign over two ends: `Margin::less_between` would leave undecided
  one whose ends read `Zero` and `Positive`, which holds at both.
  `k_stats::decide_whether_negative` answers such a question over a `Reach`
  (`replace_face::within_eps_along`), and this one's change is a bare `f64`.
- `pair_section`'s `within_span`: less `along`, then plus it, but only to
  refuse. `clear_of`: less `along`, then plus it and twice the zero, at two
  meters, so it is no one quantity's two ends.

**Only the side that the bound shows is acted on.** The other sign falls to
a slower reading or an open answer, but it is on the record.

- `boolean::face_reading` (`RunBoxApart`): anything but positive is "not
  shown apart".
- `boolean::edge_join::short_of_a_turn` (`FarShortOfATurn`): anything but
  positive asks for the gap a turn on.
- `props::settle`: the probes that steer the walk, off the log.

**A definite sign is taken from a bound held in `T`**:

- `geom_brep::contact::bound_or_identity`: a contact form's bound from
  above.

**The subtracted number is a position or a chosen width**, and both sides
are answers.

- `boolean/ops/interior_cuts.rs` (`height_against_tube`): a height against
  each end of an extent, both ends asked.
- `pair_section` (`SiteFootWindow`) and `geom::curves::on_carrier`
  (`farther`): a heuristic's choice between sound candidates.

**No bound, though this row once said so**: `replace_face`'s gap at a spline
carrier's near end is the plane's offset measured at that end, on a lane that
runs at `f64` alone. Past ε it is an answer, and a marched section relies on
it: its end contributes no root there. Made undecided it would refuse bodies
that pass.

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
too, and answer a definite sign on both sides. Where every bound pulls the
number down, `Margin::lower_bound` answers past the band and leaves the
rest open. PR 11189 asks it at every site this row listed: `contact`'s
crossing and its reading at an end, `dihedral::classify_seam`,
`edge_wedge`'s `carry`, `vtxfac::faces_holding_pierce`, `bound_side::read`
and `sectors::cut_ray`. A charge's Zero still ties a bound at a lever that
is read.

`link::metric::settle_held` moves a length by its reading's slack. One with
a bound in it that the slack takes back from past the band has shown
nothing, and escalates as a charge in band does; it was a tie of the
slack's, which put the bound on a spline face where a better bound of the
same arm read it off. A length that was read keeps every answer: its sign
where the slack leaves it, and `Refusal::Slack` or `Refusal::Moved` where not.

**`vtxfac::faces_holding_pierce` did no wrong before**: the
lever of its charge is always read (`PierceLever::of`, never a spline chart's
certified arm), so no bound goes in and every sign is an answer. It asks
`Margin::lower_bound` all the same, since the charge's type (`Held`) admits a
bound and the site has to say what one would mean.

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

The lists above are left too, on plain margins.

## What an open answer costs

- **A bound that is the distance itself loses its answer.**
  `Margin::upper_bound` drops its far side whatever went into it, where
  `lower_bound` keeps every answer that no bound went into. Two coaxial
  cylinders part by exactly `carrier_eq::displacement_over`, and at 20ε the
  class says "not shown to stand on it" where it could say "off". The means
  exists: a distance measured at one place beside the bound
  (`k_stats::decide_measured`).
- **`ClassReading::Bounded`'s lever can be the wrong one.** It offers to
  tighten ε below the gap between the faces. Two equal nets with one vertex
  slid along them have no gap.

## What is left, 2026-12-25

PR 11066 took the plain margins at the top of this row, and PR 11189 the
`Held` sites. Left are `bound_or_identity`, `projected.rs`'s sectors and
levers, and the sup stretch's table.

`Margin::held` answers both sides of a bound unless its caller asks
`lower_bound` or `upper_bound`: which way the bound goes is the caller's to
say, and a default cannot know it.

### Whether anyone can tell, site by site

- **`contact::bound_or_identity`: no.** Its two callers read a definite
  sign past the band as they read an open one. `touch`'s readers ask for
  `Zero` and go on to the crossing otherwise, and the piece is undecided
  where the crossing is; what differs is the cause it quotes. `on_plane`
  answers `unread` for both.
- **`IsoImageRead::Domain`, and `Boundary` at a side and at an arc rim's
  knots: no.** The refusal, `IsoUnsupported`, speaks of the parameter,
  which a definite sign does show off the domain's end or off the uniform
  knot, and it stands as a lane not built, not as a defect of the body.
- **`IsoRow::AtDomainEnd`: in the words.** `Interior` is said too of a
  parameter past the domain's end, and of a row within the band of the
  boundary row on a chart slow at that side.
- **`PcurveJointRead::Continuity` and `FitGap`: yes.** On the net of
  degree 2 by 1 whose `u` rows stand at `x = 0, 0.01, 1`, two images that
  meet at `u = 0` with a gap of `2e-8` in `u` are `4e-10` m apart at ε
  `1e-9`, and `decide_plain_joint` answers `Discontinuity`: at rest a
  defect of the body (`LoopDiscontinuity`), and a torn face to a Boolean.
  With the second row at `x = 0` a gap of `1e-6` is `1e-12` m, and answers
  the same.

- **`projected.rs`'s sectors: yes, at the default ε.** `refine` stops at
  `MAX_REFINE` halvings, a piece `2⁻²⁰` of its span, and reads the last
  piece's hull. A great-circle arc of 1.77 rad on the unit sphere that
  passes the pole on a diagonal of the frame, `1e-7` m clear of the axis
  at ε `1e-9`, is refused as `Pose { channel: Azimuth }`: its last piece
  is longer than its clearance, so the hull reaches the axis and the arc
  does not. The same at `2e-8`, and at ε `1e-12` from `2e-11` to `1e-8`;
  along a frame axis the same arcs have an image. The constant's doc, "a
  carrier the band clears of the singular set does not need" more, is
  false there, and a tighter ε does not help. In band of the pole
  (`3e-9` at ε `1e-9`) it answers the same `Pose`, where along the axis
  it escalates.
- **The levers: none built.** A ruling from the apex's band outward is
  read as a `Harmonic` image and certifies, so it never meets the walk of
  `line_off_cone_sup`. That walk has a cap of the same kind
  (`LEVER_DEPTH`), so its refusal is a cap's too.

### What was done with each

- `bound_or_identity`, `Domain` and `Boundary`: a sentence beside each.
- `Continuity` and `FitGap`: the joint's gap is the length in the model of
  the chart's straight step from the exit to the entry. The sup stretch
  bounds it from above, and the distance from the exit to an evaluated
  point of the step from below, in one decision
  (`decision::JointStep`, `k_stats::decide_measured`).
- `AtDomainEnd`: the same, over the chart's rows at the two parameters, and
  the refusal says "at neither end".
- The sectors: a row of their own,
  [the cap's](a-carrier-near-a-pole-spends-the-sector-refinement-and-reads-as-meeting-it.md).

## Done when

No caller takes a definite answer from the side that its bound does not
show, and a caller that has both ends decides once over them.

## Closed by PR 11299 (2026-12-26)

The last of the sites. A spline joint's gap and an iso row's coincidence are
decided once over a bound from above and a distance measured at places of the
chart, and one that neither shows is undecided. The sectors' cap has its own
row. Nothing that main accepted is refused: 12,781 decisions of the fast sets
of `sweep` and `topo` were asked both ways, and the 25 that moved are refusals
before and after.
