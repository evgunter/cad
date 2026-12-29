---
id: tier-3-keeps-no-run-for-the-embedding-question
kind: unit
title: the doors under a faces run lose the span they do not read, once check 4 reads its run
status: parked
opened: 2026-12-06
priority: P1
cost: M
parent: no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question
branch: embed/tier3-store-goes
blocked_on: [10099]
---


## What

Part two (B) of `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`,
cut out as its own unit (log, 2026-12-06 19:00Z). Ev's ruling on PR 8452
(`crates/topo/README.md`, "The embedding question"): no length gates a certified
pair's proof. Parts one (`embed/no-run-gate`) and (A)'s first step
(`embed/contact-depth` @ `ca3125e738`) take the last production reads
of a kept run out of the certificate: `extent_of` is `#[cfg(test)]`
there, and `Facts.edge_runs` / `vertex_runs` are marked dead outside
tests. This unit deletes what tier 3 kept for the question and what
serves only that.

## Scope

- The kept runs and their readers: `extent_of`, `Facts.edge_runs` /
  `vertex_runs`, the `spanned` raise (`Facts::raised`) in
  `crates/topo/src/injective.rs`; in `crates/geom-brep/src/extent.rs`
  `Locus`, `EdgeLocus`, `BoundaryStations::run_from*` and what only
  they call; the far run's public doors that take a span nothing reads
  (`EdgeLocus::of`, `BoundaryStations::run_from_edge`,
  `run_from_edge_by_covers`, `WedgeReach::run_from_edge` /
  `runs_from_edge`), each of which goes with its last caller or, if a
  caller outside the question keeps it, loses the unread argument.
- What stays is named with its reader: `wedge_reach.rs` is tier 3's
  own reading; `Gauge` and the covers' near reading are read by
  `embed/near-run` and `embed/cover-gauge`.
- No verdict moves. The measure is the proof: every population reads
  the same before and after, receipts included.

## Rows it settles or re-reads

`a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`,
`one-run-per-pair-is-levered-at-the-least-sine-in-a-cell`,
`a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3`,
`no-negative-body-row-reaches-a-run-read-twice-too-long`,
`a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run`,
`a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs`,
`a-spline-shared-edge-is-read-from-its-own-arc-so-a-run-along-it-counts`,
`the-near-run-reads-from-the-shared-edges-own-span-where-the-far-run-reads-its-whole-carrier`:
for each, whether it closes with the deletion, is moot, or survives as
a property of something that stays (and of what).

**Review tier: single, FULL, on Fable 5.2.** A large deletion the
compiler mostly proves; the risk is a reader outside the question
losing something it read (tier 3's own wedge reading, the covers), a
door left with an argument nothing reads, and rows deleted that
pinned something still true. Not dual: no verdict path changes if the
measure holds, and a verdict that moves stops the unit.

Stacked on `embed/contact-depth`, which is stacked on
`embed/no-run-gate` and `embed/near-run`; it lands after them.

## The scope changes: check 4 keeps a reader (2026-12-22)

RESTFRONT's PR 9727 (Ev, yes) has tier 3's check 4 hold a crease over the narrower face's run, and `restfront/check4-meter` builds it. So part of the run machinery this unit lists for deletion (`BoundaryStations::run_from*`, the kept runs) gets a reader outside the embedding question. Before anything is deleted, read the scope above again against that unit's branch and `work/restfront/log.md`: what check 4 reads stays, named with its reader, and what only the question read goes. (EMBED orchestrator)

## Re-scoped against check 4 (2026-12-23)

Read off `embed/contact-depth` with main `e0bf0052da` merged in, against
`restfront/check4-meter` at `47fd83a50f` (PR 9727's meter, not on main).
Nothing is deleted yet. Once PR 8634 is in, no reading of the embedding
question takes a run.

**Stays, each with its reader.**
- `WedgeReach::runs_from_edge`, and under it `EdgeLocus`, its `Locus`,
  `BoundaryStations::of_boundary` and `run_from`. Check 4's meter reads
  it (`wedge_reach::EdgeReach::runs`). Until that branch lands its only
  caller is the store below.
- `WedgeReach`'s reach, below and above: every wedge reading's lever.
- `geom_brep::centre_line`: read by `extent/near_run.rs`, by `Locus`, and
  by check 4's `cover::section_above`.
- `section_run::Rim` (check 4's, new there): the run straight across an
  edge. It is not the `RimPieces` that PR 8634 removes.
- `NearRun` and `Gauge`: the asks' distances, no run of the lever's.

**Can go, once PR 8634 is in.**
- The store: `Tier3Facts`' `edge_runs` and `vertex_runs`,
  `keep_edge_run`, `keep_vertex_run`, `keep_fan_runs`, the public
  `edge_run` and `vertex_run`, and their two calls in `validate.rs`.
  Check 4 reads its runs from `EdgeReach`, not from the store, and then
  only hands them on to `keep_edge_run`.
- `run_from_vertex`, on `WedgeReach` and on `BoundaryStations`: read by
  the store alone.
- `run_from_edge_by_covers`, on both, with the two meters
  `edge_runs_beside_their_reference` and `edge_runs_beside_their_stations`:
  a reference for the stored runs. If a reference for check 4's run is
  wanted, they move to `runs_from_edge` instead.
- `oval_clearance`: read by `wedge_reach::spanned` alone outside its own
  rows, and PR 8634 removes `spanned`.
- `TiedVertex::arm`'s copy in the question's facts has one reader left,
  `injective::arc_pencil` (PR 9903), which holds a kept tie's parting along
  the walls' normal at it in place of tier 3's own fact of the two faces.
  The copy goes when that fact is built
  (`work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`); whether the
  public reader keeps a caller is to be read then.

**Changes shape.** `EdgeLocus::of` takes a span that it does not read, so
it loses the argument, and `runs_from_edge` with it. That edits a call on
RESTFRONT's branch, so it follows that branch.
`WedgeReach::run_from_edge` is left with one caller, the sweep test
`a_rigid_turn_keeps_a_slivers_volume`, which can read `runs_from_edge`.

**A seam to settle when the two meet.** `restfront/check4-meter` still
holds `wedge_reach`'s `spanned` and `RimPieces`, and module docs that say
the question reads a kept run. PR 8634 removes the first two. Whichever
lands second drops them.

**Order**: after PR 8634 and after `restfront/check4-meter`. The store can
go before check 4's branch; the doors under it cannot.

## The store is gone, and what is left (2026-12-24)

Read against `restfront/check4-meter` (PR 10099) at `694c792e12`.

**Went** (`embed/tier3-store-goes`): `Tier3Facts`' `edge_runs` and
`vertex_runs`, their keepers, `edge_run` and `vertex_run`, and the two
calls in `validate.rs`; `run_from_vertex` and `run_from_edge_by_covers` on
`WedgeReach` and on `BoundaryStations`; the two meters
`edge_runs_beside_their_reference` and `edge_runs_beside_their_stations`,
with `KeptRun`. What the meters held of a run that stays is held still: the
pieced reading against its covers in `geom_brep::extent`'s own rows, on a
reference that lives in the tests (`locus_fuzz::run_by_covers`), and a
seam's run from its whole carrier in the tour's
`the_spout_unions_seams_run_from_their_whole_carriers`, off
`WedgeReach::runs_from_edge`.

**`oval_clearance` stays**, against the list above. Check 4's meter has come
to read it since: `wedge_reach::oval_run` there, under
`EdgeReach::spanned_run`, for a face bounded by a closed curve that is no
circle.

**Left, and waiting for that branch to land:**
- `EdgeLocus::of` and `runs_from_edge` lose the span that they do not read.
- `WedgeReach::run_from_edge` goes. Its callers are
  `a_rigid_turn_keeps_a_slivers_volume` and the row
  `a_bricks_faces_run_their_widths_from_their_edges`, and both can read
  `runs_from_edge`.
- `TiedVertex::arm`'s copy in the question's facts, as above.

Until it lands, `runs_from_edge` and `oval_clearance` have no production
caller on main, and are kept for it.
