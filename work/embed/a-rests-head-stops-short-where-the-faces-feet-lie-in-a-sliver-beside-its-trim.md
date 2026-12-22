---
id: a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim
kind: issue
title: A rest's head stops short where the other face's feet lie in a thin sliver beside its trim, so a valid edge's rest starts inside the band
status: open
opened: 2026-12-20
priority: P1
---

Found by `embed/rest-of-an-edge`'s trial wiring of the rest ask. This
row blocks the wiring: see
`the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`.

**The shape.** The taper's control
(`crates/topo/src/near_run_bodies/rows.rs:417`, `the_taper(clear(), …)`;
`clear()` at `:310`), face S against face P.
- S's edge 5v1 leaves `P0` toward `(1, 1e-3, 5e-8)`. Seen from above,
  it runs 0.001 rad from P's boundary edge `P0P1`. It rises off P at
  5e-8 per unit.
- Its distance to P stays within the head's level
  (`K·ε + ε` = 1.1e-8) out to about 0.22 along it.
- The head reading (`within_band_from`,
  `crates/topo/src/clearance/part_distance.rs:1075`) stops at 0.00287
  with `stop: Cuts`: it spends all of `RUN_CUTS` (4096). The rest
  therefore starts 1.4e-10 above P and refuses `InBand`.
- S's other edge, 2v1, which rises at 5e-5 per unit, reaches its true
  leave (2.2e-4) at the cutter's floor.

**Where it stops.** Beyond 1.1e-5 along the edge, the only reading in
`piece_within` (`:1134`) that decides a long piece is the plane-cell
arm (`:1183`). It asks the cell region whether the box spanning the
two ends' feet is `Inside` P.
- Those feet lie between 0.001·t₀ and 0.001·t₁ off P's edge `P0P1`.
  The box is long (t₁ − t₀ along the edge) and thin.
- Step 1 of the cell region decides a box by a round ball about its
  centre that holds it (`Ball::holding`,
  `crates/topo/src/cell_region.rs:322`). The ball must clear each stop
  (`stop_clear`, `:609`; `clear_of_boundary`, `:627`).
- The ball's reach is about half the box's length, and its clearance of
  `P0P1` is the box's offset, about 0.001·t. So only a piece shorter
  than about 0.002·t is decided.
- Marching from 1.1e-5 in pieces of about a thousandth of their place:
  - reaching 0.0029 takes about ln(0.0029/1.1e-5)/0.001 ≈ 5.6e3 pieces,
    which is the budget, as measured;
  - reaching the true leave at 0.22 would take about 1e4.
- No other reading helps:
  - the boundary-edge arm decides only to 1.1e-5, where 0.001·t passes
    the level;
  - a station or the Lipschitz arm decides pieces at most about two
    levels long.

**What a reach through the sliver would have to certify.** A convex
set of points decided on P that holds both feet of a long piece. Two
candidates:
- **The box itself, decided by its corners against a straight stop.**
  A convex set lies on one side of a line exactly when its extreme
  points do, so the box clears `P0P1` by its nearer corners'
  clearance, taken at the stop's certified error. That decides the
  thin box no ball can. It is a change to how the cell region decides
  a cell beside a straight stop, not to what it decides.
- **A corner sector.** This is the triangle between P's vertex, its
  two straight edges and the feet, decided in the face by no other
  boundary part within its reach and one interior point placed inside.
  The deleted prototype's closest point was found in `f64` with an
  uncertified 1e-14 slack. It would need its distance read in
  intervals.

**The EMBEDCORNER witnesses under the trial wiring**, with the gate
instrument at opt-level 1:

| Witness | Main | Trial wiring |
|---|---|---|
| at rest | 352 Embedded | 300 Embedded + 52 `Sliver` |
| turned | 352 Embedded | 300 Embedded + 52 `Sliver` |
| ruling | 434 Embedded + 20 Departure | 318 Embedded + 136 `Sliver` |

Their rest edges read at 6.8e-9 and 9.8e-9, inside the band, and none
reads `Crosses`. They were not traced edge by edge. That they are this
mechanism is presumed from the shape: their fillet line–arc junctions
run their edges close beside a plane face's trim. The lens wall
(`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`)
reads `InBand` 4.9e-10, also presumed to be this mechanism.

**Decided (2026-12-20, two designers, converged in two rounds; a means
under PR 9619's ruling, not a fork for Ev).** Record:
`analysis/design-fork/embed-rest-head-sliver`. The brief's presumption
about EMBEDCORNER was wrong in detail: measured on the at-rest junction
witness (`B ∖ A`, 8 of 60 rests `InBand`), those edges lie in the end
plane both faces end on, so their feet lie on the other face's
*boundary edge* (a line piece against the fillet's arc edge, and the
arc against the plane's straight edge, d = s²/2r), not in a sliver of
its interior. Both shapes and the taper are one gap: `piece_within`'s
arms are instances of one reading that is complete only at a vertex.

The design:
1. **The refusal first.** A rest read in the band after a head that
   stopped on `Cuts`, or on `Floor` short of a point decided past the
   level from below, refuses as a budget naming the edge and how far
   its head reached, never `Sliver`. `Split::Rest` and the census's
   `RestLine` carry each head's stop. `Sliver` is returned only after a
   head that finished.
2. **One placement of a connected set of a face's carrier, in
   `cell_region`.** Step 1 clears each stop by a lower bound on the
   set's distance to it, past the stop's certified error; step 2 places
   one station as today. The set's cover supplies the bound: a chart
   cell by its ball (a tighter cover by its corners against a straight
   stop is a later tightening); an edge piece's feet by the feet's own
   distance to the stop where the feet are a curve in hand (today: a
   straight piece over a plane, whose feet are a segment read by the
   same edge-against-edge distance `NearRun` reads), and by
   `dist(piece, stop) − height` elsewhere. The looser bound alone
   leaves a hand-over gap beside a stop cleared at the band once the
   rise-to-offset ratio passes about 0.1 (against about 0.46), so the
   tighter cover is part of the design, not an option. Outcomes:
   Inside, Outside, Undecided.
3. **The head reads three strata of the other face's closure**: its
   surface, each boundary edge's curve, each vertex. A piece is within
   the level of a stratum where its feet on that stratum's carrier are
   decided on the stratum (a vertex trivially; an edge's foot
   parameters within its span past the end vertices' error; the
   surface Inside its trim by item 2) and the enclosure of its distance
   to the carrier is within the level. "Both ends suffice" by convexity
   is how that enclosure is made exact for a straight piece against a
   line or plane, a means inside the arm. The station arm, the plane
   chart-box arm and `foot_on`'s guessed point go; the Lipschitz arm
   stays last. A carrier with no closed-form foot keeps the Lipschitz
   arm and, with item 1, refuses honestly on budget.
4. **The sibling** (`a-rest-parted-from-the-other-face-only-through-its-trim-…`)
   reads the same placement from below: Outside gives the boundary
   distance (exact within the carrier's reach). Not a second predicate.
   Open here (PR 9713's review): on a plane face with a straight part,
   `by_placement` still runs after `by_projection` leaves it undecided,
   and what it decides there that the projection does not is this
   row's question. A piece off the carrier is placed only at a reach of
   at least its height: `cell_region::Near`'s premise, checked from
   above.

Expected: the taper's head passes the stop's error in about 17 cuts and
reaches its leave at 0.22 in log cuts; both junction shapes reach their
tangent leave (about 6.6e-5) in log cuts. Unprobed: the lens wall, the
ruling witness's 136, the turned pose's `B ∖ A`, and the taper with P's
chart turned 45° (expected to stop near 1.1e-5 today, independent of
the stop's true clearance).


## Baseline on the placement head (2026-12-20, `embed/rest-trim-bound` @ 48f75dc8b6)

Measured for the strata lane, at opt-level 1.
- **Setup.** The rest ask was wired locally, uncommitted: c4894d83d8's
  `ask` on this head, printing each rest refusal with its heads.
- **The census readings** are `clearance::rest_census`, with each
  head's stop added locally.
- **"Head"** is the reach from the shared end: the chord, or the
  parameter where marked.

**(a) The lens wall**
(`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`).
Its four rests per pose are closed edges, each read from both ends at
its one vertex.
- The crescent's circle `5v1`, against the cap (`3v1`), from the wall
  and from the section:

| Scalar, pose | Heads stop | Rest |
|---|---|---|
| f64 as built | `Cuts`, chord 5.06e-5 | `InBand` 4.90e-10 |
| f64 turned, mirrored | `Cuts` | `AtBand (1.2e-10, 1.24e-8)` |
| f64 a hundred units out | `Floor` | `AtBand (0, 1.1e-8)` |
| Interval as built | `Cuts` | `InBand` 4.90e-10 |
| Interval a hundred units out | `Floor` | `AtBand` |

- The section's edge `2v3`, against the other plane (`5v1`):

| Scalar, pose | Heads stop | Rest |
|---|---|---|
| f64, as built and mirrored | `Floor` at 2.1e-8 | `InBand` 1.41e-9 |
| f64 turned | `Floor` | `AtBand (0, 1.1e-8)` |
| f64 a hundred units out | `Floor` | `InBand` 8.06e-9 |
| Interval as built | `Cuts` at 9.5e-5 | `InBand` 4.90e-10 |
| Interval a hundred units out | `Floor` | `AtBand` |

- The Interval turned and mirrored drums build no sliver.
- The wired lens row refuses at both scalars as built:
  `Sliver 4.9e-10` on `5v1`, both heads stopped on `Cuts`.

**(b) The ruling witness** (`sweep` `a_box_along_an_inflection_ruling`,
with the gate instrument). The gate reads 318 Embedded + 136 `Sliver`,
as under the trial wiring.
- Every rest refusal printed is a `Sliver` after a head that stopped on
  `Cuts`: 328 from a curve's start and 264 from its end.
- None followed a `Floor` stop, and none a head that finished.
- The printed refusals outnumber the gate's verdicts because the ask
  runs on more pairs than the one the gate reports.
- Examples:
  - a quarter arc (span `0..π/2`) whose head reached parameter 2.5e-4,
    its rest at 9.32e-9;
  - a 0.3 line whose head reached 0.29994, 6.2e-5 short of its end, its
    rest at 9.87e-9.
- The test took 2771 s, against 3019 s on the trial wiring before the
  placement.

**(c) `B ∖ A` of the junction box**, at rest and turned: every z span,
both sides, 14 bodies per pose.
- 60, 84 or 108 rests per body; 8, 6 or 4 not clear.
- Every one stops its head on `Cuts`: Cylinder→Plane and Plane→Plane at
  chord 5.06e-5 (rest `InBand` 6.77e-9), Plane→Cylinder at 6.12e-5
  (rest `InBand` 9.77e-9).
- Turned is identical to at rest. This is against the tangent leave of
  about 6.6e-5 that the decision expects to reach.

**(d) The taper with P's chart turned 45°** (P re-charted, its edges
re-described). Edge `5v1`'s head stops on `Cuts` at 5.8e-4, against
2.87e-3 as built and a true leave near 0.22. Its rest reads `InBand`
2.9e-11 (1.4e-10 as built). S's other edge `2v1` still reaches its
leave at the floor (2.2e-4). This is not the "near 1.1e-5" the
decision expected.

**(e) The pyramid at `s = 1e-4`, ε = 1e-12, at `Interval`.** Its two
undecided rests have heads that finished at the floor. They are not a stop with no error and not row D's. The projection
onto the `Interval` plane is about 5e-12 wide there, about their
margin. See
`a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head`.
