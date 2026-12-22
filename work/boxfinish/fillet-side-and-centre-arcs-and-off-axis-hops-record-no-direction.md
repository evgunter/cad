---
id: fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction
kind: issue
title: Fillet, side and Center arcs and off-axis hops record no direction, so they still reach the doors as a quotient with width
status: closed
opened: 2026-11-14
closed: 2026-12-20
priority: P1
cost: M
refs: [6963, a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners]
pr: 9656
---



Found by PR 6963's review (the profile half of the recorded
directions), and disclosed in that PR's body with no file behind it.
Line numbers are at that PR's frozen head `8835b1bb`.

**What is wrong.** A validated segment records the unit directions its
construction made, and PR 6963 fills them for the circle, the split
circle, the rectangle, directed legs, bulge, via and tangent arcs,
`arc_onto`, and hops along an axis. These verbs record nothing, so
validation mints the direction as a quotient of two points, which over
a parameter box has a width the geometry may not have:

- **Fillet arcs** (`crates/profile/src/path.rs:4387` `fillet_arc`,
  `:4450` `fillet_arc_carrier`). A fillet between two lines has its
  radials in hand: they are the two lines' unit normals, which the
  construction holds exactly where the lines' directors are exact.
- **Side arcs and `Center` arcs** (`path.rs:3811` `side_arc`, `:3836`
  `center_arc`). The centre is authored, so the radial is
  `(v − c)/‖v − c‖`.
- **`line_to` hops off an axis, and legs to an authored point**
  (`path.rs:5247` `chord_director`, `:4293` `emit_straight_leg_at`).
  The direction is the chord's unit.

**Two different things are in that list.**
- Where the construction holds the direction (a line-line fillet), it
  is dropped, which is this row's defect and is fixed by recording it.
- Where the direction really is a quotient of authored points (a hop
  between two boxed points, a `Center` arc), it turns over the box.
  The quotient's enclosure is then honest, but its length does not
  read as 1, which is the turning-frame question on ONEHOME:
  `work/onehome/check-1-reads-a-turning-frames-length-off-its-bracket.md`.
  Recording cannot fix that half.

**Not measured:** which shipped documents reach a door with such a
direction over a macroscopic box. The reviewer infers the tour's
rocker does (it is fillets and side arcs throughout,
`demos/tour/src/rocker.rs`); whether the rocker is in a driven
document is not checked. The doors' unit
(`the-sweep-doors-read-the-profiles-recorded-directions`) measures it
through its closing tests; if the tour's certified stop is held by
this, this row is P0 and blocks the switch's deletion.

**The test that says it is closed.** A filleted rectangle with a boxed
side and a boxed fillet radius, extruded at `Sym<Interval>` over a
macroscopic box, stores each fillet wall's `u_ref` with no width; and
`ProfileLoop::directions` is `Some` on a line-line fillet.

**Parked on the doors' unit (2026-11-15).** The test that closes this
row extrudes at `Sym<Interval>` and reads a wall's `u_ref`, which needs
a door that reads recorded directions; and that unit moves the
directions into `SegmentKind`'s arms, so a recording added before it
would be moved once more. Its measurement also says whether this row is
P0. What PR 6963's repair found applies here: a direction is recorded
as a constant only where the construction holds it as an identity of
the parameters, never where it is zero or axis-aligned at one
valuation.

**Re-parked (2026-11-23).** The doors' unit closed as a type move (PR
7384): no door reads a recorded direction yet, so the test that closes
this row still has no reader. It waits on the row that makes a door
read the record,
`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`.

## Opened: the doors read the record (2026-12-13, BOXFINISH line-pair)

`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`
closed: a line records its director and its signed length together
(`profile::Stride`) and every sweep door reads them, so this row's test
has its reader. Two measurements from that lane bear on it.

- **`sym_9`'s receipt.** The rounded pad's leaf
  (`editor-core` `sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt`)
  proves 1490 where main proved 1510 (`numeric` 1843 → 1863, `retried`
  11 → 2). The twenty are the pad's line carriers, now the exact axis
  and the signed other component, against its line×line fillet arcs,
  whose radials are still their chords' quotients: with the line
  carrier spelled from one chord read instead (quotient and norm), the
  leaf proves 1510 again, and with either half of the carrier alone
  respelled it proves fewer (1430, 1412). A fillet arc whose radials
  are its legs' recorded directors turned (the fillet-radials lane)
  is what this row's arcs owe.
- **A hop a fillet trims** (`path::line_to_point`, `line_to_start` on
  the `pending` branch) records the stride its trimmed chord mints
  (`t2 → p`), not the hop's director: the hop's director and the
  trimmed length would be two reads. A trimmed hop whose construction
  holds the direction (the corner, the setback along the hop's
  director) can record `(director, length − setback)` as one value;
  measured on `sym_9`, recording the hop's director there moved
  nothing.

## The line×line fillet records its radials (boxfinish/fillet-radials)

That branch closes this row's first bullet: a line×line fillet whose
construction proves its endpoint facts records its radials, its legs'
directors turned a quarter away from the centre (`path.rs`
`resolve_taken`), and an endpoint-free `Sweep`/`ArcLen` leg records its
tangents turned (`family.rs` `arc_to_kernel`). An arc's facts are now
`Facts<T>`, whose `Registered` arm carries the radials.

Still here, each `Facts::RegisteredRadialMinted` (endpoint facts
registered, radials minted at validation):

- **Side arcs of fused verbs** (`family.rs`, the two arc-arrival
  `side_arc` sites; `path.rs`, the fillet's arc run with
  `run.head_on_circle`). The start is the fillet's tangent point on the
  side's circle, `c + spoke·(R/‖spoke‖)`, built inline in
  `sugar::Leg::tangent_point`; the unit `spoke/‖spoke‖` (signed by the
  offset radius) is the radial the end was built from, and no value
  keeps it past that function. Recording it means carrying it through
  `ArcFilletCandidate`, `ArcFilletTrims` and each emission site. The
  anchor end is the authored point on a mode-built circle, with its own
  spelling per mode.
- **Arc-carrier fillets** (`arc_fillet.rs`, the crossing branch,
  `centre_held` `ByConstruction`): the tangent point on a circular
  side is the same projection. The tangent point on a STRAIGHT side
  (the mixed line×arc fillet, `path.rs`
  `resolve_arc_pending_ray_arrival`, and `arc_fillet::resolve` with
  one `SideCarrier::Ray`) is not: it is `centre − n̂(d̂)·σr`
  (`Leg::tangent_point`'s straight arm), so its radial is the held
  director turned, with no root. It is minted all the same, because a
  radial is recorded per arc, not per end: `Facts::Registered` takes
  the pair, `ConstructedSegment::Arc`'s radials are a pair, and
  `geom_core::Arc2::register_radials` ties the two (the turned start
  radial is registered equal to the end). Recording one end changes
  that fact set, so it is held by
  `one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none`.

## The class, one line per construction (2026-12-13, PR 9119)

Every construction that stores an arc, swept for `BuiltArc::new`,
`BuiltArc::lowered`, `Facts::` and the arc emitters across
`profile/src`, and `ConstructedSegment::Arc {` writers in `profile/src`
and `sweep/src`. What each stores on `boxfinish/fillet-radials`:

- **Chord lowering** (`BuiltArc::lowered`: bulge legs, `Via` arcs,
  `lib.rs` `lower_arc`): records, `Arc2::from_chord_radials`.
- **Circle and split circle** (`path.rs` `circle_loop`): records, the
  radial at each on-carrier point.
- **Tangent arc** (`path.rs` `tangent_arc`; `tangent_arc_to`, `arc_onto`
  reversed): records, the departure and its reflection across the
  chord turned (`radial_from_tangent`).
- **Line×line fillet** (`path.rs` `resolve_taken`): records, each leg's
  held director turned; its tangent points are the corner moved along
  those directors.
- **Endpoint-free legs** `Sweep`, `ArcLen` (`family.rs`
  `arc_to_kernel`): records, the departure and the end tangent turned.
- **Side arcs of fused verbs** (`family.rs` the two arc-arrival
  `side_arc` sites; `path.rs` the fillet's arc run): minted
  (`RegisteredRadialMinted`); the start is a projection
  `c + spoke·(R/‖spoke‖)` whose unit no value keeps (above).
- **Arc-carrier fillets, both sides circular** (`arc_fillet.rs`, the
  crossing branch): minted, the same projection at each end.
- **Mixed line×arc fillets** (`resolve_arc_pending_ray_arrival`,
  `arc_fillet::resolve` with one `SideCarrier::Ray`): minted; the
  straight side's end holds its radial and records none, because
  radials are a pair (`one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none`).
- **Arc-carrier fillet at a close** (`family.rs`, the seam
  `trims.fillet().decided()`): cannot record, `Decided`; it ends on a
  vertex other than its own `t2`.
- **`Center` arcs** (`path.rs` `center_arc`): cannot record, `Decided`;
  the end is on the circle only to `path_arc_center_equidistant`.
- **Decided fillets and exact fits** (`fillet_held` `ByDecision`):
  cannot record, `Decided`.
- **A table read back** (`program.rs`, `Segment::Arc` into
  `ConstructedSegment::Arc { radials: None }`): carries none; minted at
  validation by construction of the type.
- **`sweep`'s `revolve::tube` half turn**: records its caller's radial
  and its negation.

## 2026-12-20: re-taken after the two doors

**STANDS** for what it still holds (the side arcs of fused verbs, the
arc-carrier fillets, the mixed fillet's straight end, `Center` arcs);
its line×line half closed with PR 9119 on 2026-12-13, before either
door. Neither door changes what a construction records.

The closing test was taken on main `3cee88e99a`, ε 1e-9
(`sweep` `remeasure_after_the_doors::remeasure_filleted_rectangle_wall_u_ref`,
`#[ignore]`d, added by this re-take). The fixture is a rectangle
`[0, w] × [0, 1]`, every corner filleted at `r` by the path verbs.
`w = 2 ± h` and `r = 0.25 ± h/5`. It is validated guided by the `f64`
record, as a drive does, and extruded by `1` at `Sym<Interval>`:

| `h` | result |
|---|---|
| 0 | builds; every wall's `u_ref` and normal `4.4e-16` wide (the four fillet cylinders' `u_ref` along the axes) |
| 1e-6 | the door refuses: `DescriptionUncertified` on edge `9v1`, `TangentHull` `[−4.0e-7, 4.0e-7]` |
| 0.01, 0.05, 0.1 | validation refuses: `LineSpan` between segments 0 and 1, `[−0.0016, …]` at 0.01 |

So the row's test cannot be taken over a macroscopic box: the profile's
own validation stops first, at a line's span against its fillet. That
stop is not this row's (a recorded radial does not change a line's
span); it is filed nowhere yet, and it is not measured whether it is
the fixture or the verb. The other half of the test,
`ProfileLoop::directions` being `Some` on a line×line fillet, holds
since PR 9119 (`profile`
`recorded_directions::each_verb_records_what_it_holds_on_the_loop`).

**The smallest unit that would close it:** record the side arcs'
radials (the unit `spoke/‖spoke‖` that `sugar::Leg::tangent_point`
builds and drops), carried through `ArcFilletCandidate`,
`ArcFilletTrims` and each emission site, as the row's second section
lays out; the mixed fillet's straight end waits on
`one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none`.
Its closing test needs a fixture that validates over a macroscopic box
first. No design fork in the recording; whether the radials stay a
pair (the mixed end) is that row's fork.

## 2026-12-20: the fixture over a box, and where each half stops (boxfinish/side-arcs-record-radials)

Measured on main `69edb32daf`, ε 1e-9, `Sym<Interval>`, shipped rules,
each parameter carrying its bracket as a drive mints it
(`Sym::param_over`).

- **The re-take's `line_span` stop was its fixture's.** Its sides are
  set by `angle(π/2)`, which at `f64` is not an axis, so each line's
  length and its fillet centre's foot along it are two spellings
  through a root, and the shared end reads ±8.1e-4 at `h = 0.01` with
  only `w` boxed. Drawn along exact axes (`toward`), the same rectangle
  validates guided at `h = 0.01` and `0.1`, `w` and `r` boxed together
  (`profile`
  `a_filleted_rectangle_along_its_axes_validates_over_a_box`). With
  `Sym::param` in place of `param_over` it refuses `line_span`
  [−0.086, 0.082] at `0.01`.
- **The closing test then stops at the extrude door**, which does not
  read a recorded direction: `DescriptionUncertified` on edge `9v1`,
  `TangentHull` ±4.1e-3 at `h = 0.01`, a fillet's tangent seam with its
  plane wall. Filed on SELECT's slate,
  `a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door`.
  The test is written (`sweep`
  `a_boxed_filleted_rectangle_keeps_its_fillet_axes`) and `#[ignore]`d
  on that stop, so the row cannot close yet.
- **The side arcs were not recorded: no fixture validates them over a
  macroscopic box.** An `arc_fillet` side and its fillet arc are an
  adjacent tangent arc×arc pair, and validation reads their shared
  vertex through the carriers (`carrier_circles_external`, then
  `arc_span`), whose margin widens as the box squared: refused from a
  box of `1e-5` on the circle's point, `1e-4` on its centre or the
  fillet radius, ±4.6e-4 at `1e-2`. Neither margin reads a radial, so
  recording one would not move the stop, and with nothing that
  validates there is no reading of what the recording changes. The
  table and the class are on
  `a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box`,
  whose pair reading from the loop's structure would also close it.
  The recording is still the row's second section. One question
  stands before it: the unit `spoke/‖spoke‖` is a quotient through a
  root, and `Facts::Registered` holds radials taken with "no root, no
  mint" (`lib.rs`). The vertex is built from that unit, so
  `centre + R·unit` is the vertex in the construction's own algebra,
  not a minted quotient read back. Whether that is enough to register
  it is the question
  `one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none`
  raises for its minted half, and it applies to these ends as well.
- **`Center` arcs and off-axis hops** hold no direction their
  construction keeps (the class table above), so there is nothing to
  record.

## 2026-12-20: narrowed and parked (BOXFINISH orchestrator)

PR 9646 landed the line×line half's fixture and closing test (the
test `#[ignore]`d on the extrude door's seam). The side-arc recording
is split to `a-fillet-side-arc-records-its-radials-once-a-tangent-arc-pair-validates-over-a-box` (P2, parked on `a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box`), since nothing validates a
side arc over a box to measure a recording against. This row now
waits on `a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door` alone: when the door certifies the fillet's tangent
seam, turn `a_boxed_filleted_rectangle_keeps_its_fillet_axes` on and
close. The seam row is raised to P1 for that reason (a blocker takes
the band of what waits on it, `work/README.md`).

## Closed (2026-12-20, PR 9656)

The extrude door certifies a boxed fillet's tangent seam
(`a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door`),
so `sweep` `a_boxed_filleted_rectangle_keeps_its_fillet_axes` is
un-ignored. It builds at `h = 0.01` and `0.1`, and every fillet wall's
`u_ref` has no width. The side-arc recording stays on
`a-fillet-side-arc-records-its-radials-once-a-tangent-arc-pair-validates-over-a-box`.
