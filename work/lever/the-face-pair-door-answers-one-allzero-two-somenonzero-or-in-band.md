---
id: the-face-pair-door-answers-one-allzero-two-somenonzero-or-in-band
kind: unit
title: The face-pair door answers One(AllZero), Two(SomeNonzero) or in band
status: review
opened: 2026-12-18
priority: P1
cost: H
parent: a-definite-sign-over-a-face-is-levered-past-its-displacement-arm
branch: oneround/face-pair-door
pr: 9767
---


Cut by the definite-sign re-scoping of 2026-12-18 (`oneround/dsu-rescope` @ `9eaf9633ce`, `scoping/definite-sign-2026-12-18.md` §3.1), which folds in the old U1a's remainder, the tilt door row `a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers` and the carrier ladder's half of `Holds`/`Differs`. Against `oneround/ev-definite-sign` (PR 7948's text).

**What is built.**
- **The tilt door** (`geom_brep::claim`), per the open row
  `a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers`: a
  `Tilt` minted only by a door that reads two carriers; the datum read by
  the door at the site the extent derives (a carrier's apex or centre, else
  `ExtentBall::foot_on` the middle of the window along the axis); the
  bound `|datum| + tilt · far` over the cover, with two bounds that do not
  meet refused loudly; a claim proved by it stands over a part only on the
  cover. The ladder's data (`plane_eq::plane_ladder`, `cylinder_datum`,
  `cone_data`, `sphere_data`) are what it reads; the ladder keeps
  `coincident_over_extent`'s sum bound as one more bound from above.
- **The extent** of both faces is a `Reach::Region` (each face's cover with
  its vertices and edge points, `Reach::of_face_region`, one
  `known-point:` reason per call). Build the one helper both live units
  need in `crates/topo/src/face_reach.rs`: `face_region(body, face, band)`.
  U2a builds the same; the second to land deletes its copy.
- **The door** (`boolean::carrier_pair::verdict::read`): `PairVerdict` becomes
  `One(SameCarrier)` with an `AllZero` of each face against the other's
  carrier in `SameCarrier`; `Two(SomeNonzero)` from the Some door at a
  known point of either face (the torus witness,
  `carrier_pair::torus_pair_witnessed`, folds in and keeps the point and
  its side, dropping `.abs()`); `TwoKinds`; and in band otherwise, refused.
  `PairVerdict::Apart` goes.
- **The carrier ladder's words**: `CarrierVerdict::{One, Apart, TwoKinds}`
  → `Holds`/`Differs(Decided)`/`TwoKinds`, every kind's `Differs` holding
  its upper bound (today `RingApart` only).
- **The readers**, each re-read for what it acts on: `glue.rs` (the two
  `carrier_pair_decided` arms), `contact_verify.rs` (`RestRow::TwoCarriers`),
  `census.rs` (the planar-pair loop, `one_carrier`, confirm, the
  `carrier_pair_relation` calls), `census/in_plane.rs`, `reduce.rs`
  (`parents_distinct_from`), `holdings.rs` (`on_carrier`),
  `merge_faces.rs`, `boolean/mod.rs` (the three rim doors),
  `one_record.rs`, `editor-core/src/coincide/replay.rs`.
- Measure the carrier clone the parent row asks about (claims at scale);
  share it (`Arc`) if it shows.

**What it must show.**
- Claim to falsify: **no `Two` without a known point past the band.** Per-pair
  tallies by outcome, merge base against head, at ε 1e-9, 1e-12 and 1e-6 on
  `topo`, `sweep`, `editor-core`, `step-import`, with the committed meter
  (`analysis/oneround/claim-types/`: `apply_meter.py`, `run.sh`,
  `tally.py`, `pertest.py`). Every pair that moves, counted and classed.
- Turns: `topo/tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`
  `a_tool_within_the_band_of_a_strip_over_both_faces_reads_apart_at_the_door`
  (strip 100×1 and tool 80×0.6 turned 0.5ε per unit: `One`, and union and
  subtract answer, both orders).
- **May newly refuse** (report to Ev before landing, PR 7140): two plane
  faces whose tilt reads past the band at the ball's lever while no vertex
  or edge point stands past it. Smallest by reading: two unit cubes
  stacked, the upper turned by θ about the line through the shared face's
  centre, with θ·0.5 inside the band and θ·(ball lever) past it; the same
  for two coaxial-but-tilted cylinder faces of length 1. Outcome at each ε
  owed, base and head.
- Mutants, each red: the datum read at the ball's centre rather than the
  derived site; one face's points only; the tilt rung's definite sign
  restored as `Two`; `.abs()` kept on the torus witness (side lost); the
  tilt bound decided with its two ends swapped; a `Two` holding a point of
  neither face (fence).

**Not this unit.** Corners, sectors, the link; the identity ladder's
`Holds`/`Differs` (old U8's other half); section classes; `PairExtent`'s
`across` field from PR 9565 (merge it, don't reshape it).

**Tier:** dual review (H: it adds the second claim door, makes the first claims in bulk, and moves the glue decision every boolean reads).

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
