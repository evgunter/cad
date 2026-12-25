---
id: the-census-cannot-record-a-curved-seat-between-two-solids
kind: issue
title: The at-rest census cannot record a curved seat between two solids: a shaft in a bore reads CensusUndecidable
status: open
opened: 2026-11-10
priority: P3
cost: H
refs: [curved-copies-filling-one-volume-read-as-undecidable]
---


Found by SEAL's lane on `work/scalar/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md` (2026-11-10), from a run probe.

Two solids seated along a cylinder: a shaft `cylinder_of_arcs_at(2, 0.4, (1, 1), …)` in a plate `bored_block_of_arcs(2, 2.0, 0.5, 0.4)` bored at r = 0.4. `record_at_rest` returns `CensusUndecidable` ("the kernel cannot yet tell whether curved faces of two parts touch") for every bore-wall/shaft-wall pair, and for the shaft wall against the plate's top and bottom. A planar peg in a square hole records four face–face records.

`curved-copies-filling-one-volume-read-as-undecidable` covers copies of one revolved body filling one volume. This row is two different solids at rest on one cylindrical carrier, opposed senses.

**When this lands,** SEAL's curved-seat row goes live: a cut by such a seat builds a silently wrong body until the held-apart gate reads curved area records. Settle that row's design first.

## 2026-11-25 — the Boolean's curved divisions refuse on this row (HELDRECORDS, `heldrecords/parting-division`)

A Boolean parting that divides a curved face so that the result falls
into two pieces touching only along the parting's two coincident edges
builds a correct body whose tier 3′ refuses `CensusUndecidable` ("the
kernel cannot yet tell whether curved faces of two parts touch",
`MayOverlap`) for each curved face pair of the two pieces in reach.
Measured on `heldrecords/split-on` at `80f11deb86`: a ball of radius
`√2` cut to `z ≥ 0`, less a tube of radius 0.7 about `z` from `z = −1`
to its rim on the sphere, turned 0.3 about `z`
(`crates/sweep/tests/a_tube_ending_on_a_ball.rs`, the probe "inside a
half ball, a=0.7", `B ∖ A`): two solids at the closed form
`4.032221612`, the cap above the tube's top disc touching the rest
along the rim. So `boolean/slit.rs` `part_riders` refuses that division
`EdgeInFace { gap: PartsTouch }`, citing this row. When the census reads
whether curved faces of two parts touch, `PartsTouch` retires, and so do
the tube-on-a-ball witnesses that wait on it
(`work/heldrecords/the-partings-curved-face-gate-refuses-a-division-its-reason-does-not-cover.md`).

## 2026-12-10 — a witness through the parting's `PartsTouch` (INSIDE `inside/region-arc-unsettled`)

Five inside poses of `ball ∖ tube` (a tube whose rims lie on the ball,
`crates/sweep/tests/a_tube_ending_on_a_ball.rs`) now reach the parting
and refuse `EdgeInFace { gap: PartsTouch }`, which cites this row: the
rims divide the sphere face between pieces that touch only along the
rims, a curve contact rather than a seat. The P1 part is split off as
`work/heldrecords/a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims.md`.

## 2026-12-14 — a curve-contact witness (HELDRECORDS, `heldrecords/ball-tube-rims`)

Measured on main `98ddaa265` (HELDRECORDS `heldrecords/ball-tube-rims`), with `crates/topo/src/boolean/slit.rs`'s `EdgeInFaceGap::PartsTouch` check switched off locally, not committed. The ball of radius `√2` less a `z`-axis tube inside it with one rim on the sphere (`crates/sweep/tests/a_tube_ending_on_a_ball.rs`, the inside poses: upright at `a = 1` and `0.7`, tilted at `a = 1`) builds two solids at the closed form (`8.706095181`, `9.956065530`). Tier 2 and the certificate pass, with one edge–edge record per rim arc. The pieces touch only along the rim. Tier 3′ refuses `CensusUndecidable { MayOverlap }` from `census::sweep_cross_solid_backstop`:
- arm 1 (`Undecided::CurvedWithinReach`) fires on the five curved face pairs of the two pieces in reach;
- arm 2 fires on the solid pair.

The records license no deferral: they name edges, not face pairs or placements. Parked here: `work/heldrecords/a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims.md` (P1).

## 2026-12-23 — what a person sees (a drive of assemblies, UX)

Driven in the viewer on main `42c927aa7`: an L-bracket with a round hole of
radius 4 mm and a pin of the same radius, mated on their axes. That is the
first assembly that most people make.

- The strip reads "at rest: 13 finding(s) the census could not look at" and
  "checks: 13 warnings, 2 cautions" with the pin slid part way. It is 22 with
  its end flush with the bracket's face, and 22 in a second document that
  holds two copies of the pair on a plate.
- The findings read "whether two of its bodies overlap is undecided —
  Recourse: move the geometry so the faces clearly touch or clearly part" and
  "There is no way through yet for a designed contact; otherwise move the
  parts until their bounding boxes no longer overlap". A pin in a hole can
  follow neither.
- A pin of radius 3.9 mm in the same hole reads "at rest: clear" (seen on
  main `0561d22df`).

So a sound pin joint carries more than a dozen warnings, and a real fault
would be one line among them. The row's band, P3, was set from a probe. This
is a reason to weigh it again; it is left as it is here.

## 2026-12-25 — a bolt mated to its hole (MSOLVE `msolve/flag-pivot-structural`)

A bolt of one revolve, pivot-mated by its under-head rim to a hole's mouth,
reports at rest `UnrecordedContact` for its corners and rims on the plate's,
and `CensusUndecidable` for the shaft's wall beside it, at one radius, two
typed alike and a clearance alike. So the head's seat, which the mate states
and a union of the two proves, is no row at rest.
