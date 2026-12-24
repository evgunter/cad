---
id: no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question
kind: unit
title: no run gates a cell's certificate, and tier 3 keeps no run for the embedding question
status: closed
opened: 2026-12-06
closed: 2026-12-24
pr: 8537
priority: P0
cost: H
blocked_on: [the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band]
branch: embed/no-run-gate
---


## Ruling

Ev on PR 8452 (2026-12-06), then in `docs/DESIGN.md`
`[topology.tiers]`, whose words on it are now `crates/topo/README.md`'s,
"The embedding question": "A
certified pair of cells is proved to meet only on what the cells
share: no length gates that proof, and it answers for no part of a
boundary." The two things the lever stood in for are asked as
distances to the other face, by the unit this row waits on.

## What the unit does

Once the two asks are on main (they are what makes this sound: a
certificate with no gate and no asks would pass a sliver), the lever
comes out of the certificate path and tier 3 stops keeping runs for
the question:

- `parts` with `LeverAt::Run` stops gating `first_order`
  (`crates/topo/src/injective.rs`); `strip`'s lever at `extent_of`
  goes with it. `LeverAt::Arm` (ties, second order) is not this
  lever. **The second-order (sagitta) arm at tangent ends also levers
  at the run**: what replaces its reach is traced before it is cut;
  neither designer showed that the two distances cover it.
- Tier 3's kept far runs and what serves only them: `Locus`,
  `EdgeLocus`, `locus_span`, `BoundaryStations::run_from*`
  (`crates/geom-brep/src/extent.rs`), `Facts.edge_runs` /
  `vertex_runs`, the `spanned` raise. `wedge_reach.rs` is tier 3's own
  reading and stays; check its `spanned` before anything it reads is
  dropped. `Gauge` stays where another reader holds it (the cover's
  near reading, `embed/cover-gauge`).
- Every body whose verdict moves is listed. One that newly certifies
  is named with the reading that used to refuse it and a neighbour
  that must still refuse; no body main certifies may refuse.

## Rows this unit settles or makes moot, to be re-read at its measure-first

- `a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`
  (parked here): no run is kept ahead of the decision once tier 3
  keeps none.
- `five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep`
  (parked here): for each of its five sites, whether "no length gates
  that proof" removes the lever or the site is a different reading.
- `one-run-per-pair-is-levered-at-the-least-sine-in-a-cell`,
  `a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3`,
  `no-negative-body-row-reaches-a-run-read-twice-too-long`,
  `the-angle-between-two-faces-at-a-vertex-shared-alone-is-not-stated`:
  each names a property of the lever; say for each whether it closes
  with the lever or survives as a property of the asks.

**Review tier: dual, letter H** (it removes a gate from the verdict
path, and every verdict that moves has to be shown sound).

## A sentence this unit cannot build as written (2026-12-06, from the asks' lane)

`[topology.tiers]`'s second-order reading, "half the run squared times
their relative curvature", levers at "the run", and once tier 3 keeps
none the text defines no run beside "no length gates that proof". So
the unit's measure-first says what the second-order arm's reach IS
once the lever goes (a length of the cell, a distance the asks already
certify, or nothing), and if that is a choice with several answers it
is weighed by designers before anything is cut.

## Not to land before this is settled: a neighbour edge that returns into the band (2026-12-06)

An edge that leaves a shared vertex is not a boundary part by
`[topology.tiers]` (it meets what the two share), so the asks do not
read it. If it clears the band and then comes back to within the band
of the other face without touching, nothing names it: the walk's
certificate proves only that cells do not cross. Today main's lever
may refuse such a body by accident of its run; once the lever is out,
it would be certified. Measured on a synthetic piece (the probe's
M5d): the rest of such an edge past where it first clears the band,
asked as a part, refuses at about half a band. The text has no rule
for where a part that meets what is shared is cut, or for asking its
rest. That question goes to designers and Ev with the fringe; this
unit's build does not merge until it is answered.

## Carried from the near-run row: the far run's doors take a span nothing reads

The far run's public doors (`EdgeLocus::of`,
`BoundaryStations::run_from_edge`, `run_from_edge_by_covers`, and
`WedgeReach::run_from_edge` / `runs_from_edge`) take the shared edge's
span and do not read it. With tier 3 keeping no run for the question,
each of these doors either goes with its last caller or keeps a caller
outside the question; the unit's measure-first lists which, and a door
that stays loses the unread argument.

## Measure-first (2026-12-06, read-only) and how the build is cut

The lane read every site on main, near-run and wedge-clears.

- **Run-levered, all through `extent_of`:** `first_order`'s carrier arm and `apart` (`parts`), `second_order_edge` → `end_parted` → `curves_off`, the pencil's `curves_off`; the strip has no lever of its own.
- **Lengths that are not the run:** a tie's arm (`tied_parted`), and the five-more sites with the corner leans and `CORNER_VERTEX`'s gap × speed.
- **Measured:** with every run-levered `parts` true and `curves_off` the curvature's sign (tie arm untouched), 269 rows holding every pinned Departure, SecondOrder and Budget refusal found: no pinned verdict moves; receipts move on Embedded bodies only. So no row goes red if the lever goes without the asks, and the build adds one. The control tongue does not certify with the gate off: its finding moves to A,G at `Edge(S1–Ga)`, `Departure`, identical gate on; cause untraced, not the lever.
- **On the second-order arm's own test body** (the declared wedge-0 kiss) the reach decided nothing: every Parted read had a sagitta of 2·10⁷ bands, every Undecided read a curvature straddling zero.

**Cut in two (sequencing, mine).** Part one, building now on `embed/no-run-gate` stacked on `embed/near-run`: the first-order lever out of `first_order` and `apart`, with body rows that must still refuse by the asks and the mutants that show it. Part two, after a ruling: what the second-order reading and the pencil read, and then the deletion of tier 3's kept runs (about 2.5 to 3 thousand lines, 700 of source). The second-order reach, the tie's arm and the five-more widths are one fork with three designers (`analysis/design-fork/what-the-certificate-may-multiply-by-a-length-once-no-run-is-kept`). Not chosen: holding the whole unit for that ruling (the first-order removal is settled by PR 8452 and is where the must-refuse rows are owed).

Review tier: dual, letter H (the certificate's proof obligation changes; a missed case certifies a crossing).

## P0 since 2026-12-23: the at-rest gate waits on it

EMBEDGATE measured that five of the six slow tests its landing census could not finish need this unit (`a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run`, the tables). A blocker takes the band of what waits on it, so this row and the rest ask that it waits on are P0. The order stays: without the rest ask, an edge that comes back into the band would be certified. A lane brings PRs 8537 and 8634 up to main meanwhile, so that they land soon after it.

## 2026-12-23: brought up to main, and what it lets the gate ask

PRs 8537 and 8634 hold main `e0bf0052da`. The gate's bodies with a face
bounded by one closed spline edge read `Embedded` with both in, as
`a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run` tables.
Its ball against a cone face gave no answer there. With the rest ask and
main `06a35bbd0a` merged in, all eight such bodies read `Embedded`.

## 2026-12-23: the bodies that newly certify, what refused them, and the neighbour that still refuses

What "What the unit does", third bullet, asks for. "The length" is each
face's sine off the separator, the two summed, times the lesser of the
two faces' runs, held past the band.

| valid body | on main `e0bf0052da` | with 8537 and 8634 | a neighbour that still refuses |
|---|---|---|---|
| **the lid**, a plane body shallow at both ends of a shared edge, clear by 2.2 bands (`near_run_bodies` `no_lever::the_lid`, five bands open) | `Budget(Pairs)` on `S`, `P` at 65,536 pairs, `f64` and `Interval`: the length is 0.87 of a band at both ends of the edge, and no split moves it | `Embedded`, every pose, both scalars | the same lid two bands open: its near corner is 0.87 of a band off, and tier 3's check 9 names it in the two outer walls' loops (main `54d6d501f9a`; the part ask named it before) |
| the control tongue (`tongue_rows`) | the length at `A`, `F` and at `B`, `G`: `OpensWithinBand`, which names it early, and `Budget(Pairs)` on `A`, `F` at `f64` | `Embedded` | the tongue half a band over `A`: the part ask names it (`a_part_within_the_band_of_the_other_face_refuses_by_name`) |
| the cone cut `10⁻⁶` past a graze (`sweep`, `f64`) | `Budget(Pairs)` on the cone and the plane | `Embedded`, every pose | none pinned |
| the 100° sector of the rod of radius `10⁻⁶`, a hundred units out (`sweep`) | `Budget(Pairs)` on a cap and the wall | `Embedded`, both scalars | none pinned |

| a cone frustum whose top disc has a radius of 1.6 bands, turned (`rev-tip w=1.6` of the review's probe on `embed/rest-ask-review-ebeaf1`; main `54d6d501f9a`) | `Budget(Pairs)` on the cone and the disc: the sines sum to 0.7 and more, and the run is `6e-17` m, a rounding | `Embedded`, as main reads it as built, where the run is the disc's radius | the same frustum cut to a wedge of 2 rad, as built: `Uncertified { Departure }`, on main as well; a narrower whole disc is refused at the profile door |
| two bosses, or two holes, their rims tangent at a vertex and both leaning along the tangent (`sweep`, `two_rods_leaning_along_the_rims_tangent_are_embedded`) | `Uncertified`: the lean along the tie's ray, times the tie's arm, is past the band | `Embedded` | the bosses whose walls cross from the vertex (`two_bosses_crossing_from_a_common_vertex_are_not_embedded`) |

Both the lid and the control tongue go red with the length back at both
arms, with main's own receipts: the lid's pair, and the tongue's `A`, `F`
at `f64` (2,045 splits and 9 cells certified of a budget of 2,048, on
main and under the mutant alike). They differ at one arm: the length at
the carrier arm alone refuses the lid, and the tongue is refused by it at
both or not at all. What the two `sweep` rows read on main
is the unit's author's measurement. With the length back at both arms
neither had answered in 19 minutes, where the two take 21 s together
without it on the same unoptimised binary: a long walk, and no verdict
read.
