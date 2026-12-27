---
id: a-clearance-over-a-pick-is-confirmed-on-the-whole-copy
kind: issue
title: A clearance over a picked piece is confirmed on the whole copy's body, and two picks of one copy are taken for one body
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
branch: clear/a-pick-is-its-own-seat
refs: [a-clearance-reports-sides-name-no-piece-of-a-copy]
pr: 11644
---


A clearance claim's seat may read a pick, one piece of a placed copy.
`wire_clearance` (`crates/editor-core/src/eval/wire.rs`) reads the right
piece for the interval sweep, but addresses it as `(at, 0)`, the copy's
node and its body 0, with no pick path. Two readers of that address then
take the wrong body:

- **`Witnessing::bodies`**, the `f64` rebuild that confirms a pair,
  answers the whole copy's body. The pair's faces are keys into the
  piece's body, so they name other faces there.
- **`ClearanceSeat::same_body`** (`crates/editor-core/src/measure.rs`)
  compares the address alone, so two picks of one copy are one body: the
  sweep is a self-clearance, and the seats' material is not asked.

**Seen at `Interval`** (2026-12-26), on `two_bolts` in
`crates/editor-core/tests/a_pick_of_a_pick_reaches_the_copy_it_reads.rs`:
one copy holds a bolt 1 tall twice, `p1` at 0 and `p2` at 2 along z.

- `clearance(p2, lid) ≥ 3`, the lid's underside at 5: the truth is 2, so
  violated. It refuses `witness_unverified`, "the f64 rebuild measures
  4.5", which is the lid's top (5.5) from the **lower** bolt's top (1).
  A selection of `p2`'s top refuses alike. `p1` in its place answers
  rightly.
- `clearance(p1, p2) ≥ 0.5`, 1 apart: panics in a debug build at
  `Sweep::run` (`crates/topo/src/clearance.rs`), "two sides of one body
  are read through no motion".

**Not verified**: what a release build answers for two picks of one copy,
and whether a pair on the wrong body can confirm a false verdict.

**Wanted.** The seat's address carries the pick's path, the rebuild reads
the piece it reaches as the lane does (`pick_of`), and two seats are one
body only where the paths agree too. The report's sides then have the
piece to name as well.

## Closed

A clearance seat's address carries the pick's path. `wire_clearance`
(`crates/editor-core/src/eval/wire.rs`) reads it off the seat's body read
(`Doc::pick_path`) into `measure::ClearanceSeat::pick`. The `f64`
rebuild (`Witnessing::bodies`) reads the piece that path reaches, through
`piece_reached`, the walk `pick_of` now shares, so the lane and the
rebuild read one piece. `ClearanceSeat::same_body` asks that the paths
agree too, so two picks of one copy are two bodies and two reads of one
pick are one. `pick_of` no longer returns the ordinal `u32::MAX -
ordinal`, which nothing read.

The report's public sides (`Witness::sides` and its siblings, read by
pncad's `bodies`) still name a piece as `(copy, 0)`. Naming the piece
there changes public types in one of several ways, so it is filed as
`a-clearance-reports-sides-name-no-piece-of-a-copy` (`design: true`)
with the census and the options.

**Pinned** by `crates/editor-core/tests/a_pick_is_its_own_clearance_seat.rs`
on `two_bolts` and a buried pair, green at ε default, 1e-6 and 1e-12, red
before the fix:

- `a_pick_is_confirmed_on_the_piece_it_reads`: `p2` (whole, and its top
  face against the lid's underside) `≥ 3` is violated by a pair under 3
  apart (2.5: the bolt's top against the lid's far cap), where it refused `witness_unverified` at 4.5; `p1 ≥ 3` holds,
  and its top `≥ 5` is violated by a pair under 5 apart.
- `two_picks_of_one_copy_are_two_bodies`: `p1–p2 ≥ 0.5` holds and `≥ 1.5`
  is violated by a pair about 1 apart, where a debug build panicked in
  `Sweep::run`; at `f64` the claim refuses `needs_certifying_lane`;
  `p1–s` (the source reading `p1`) is a self-clearance with the lid's
  own verdict.
- `a_pick_buried_in_another_pick_violates`: a small block's pick in a
  large block's pick of one copy violates `≥ 0.1` by a buried point.

**What was not verified** in the filing:

- *A release build, two picks of one copy, before the fix.* Run as a dev
  build with only the assertion in `Sweep::run` turned off (the rest of
  the build's debug assertions on): `p1–p2 ≥ 0.5` held, rightly, since
  no face pair is within reach; `≥ 1.5` was violated, rightly, but by a
  witness pair 1.2e-16 apart, since the two pieces' faces carry the
  same keys and were read as one body's shared topology at 0; and the
  buried pick **held**, a false verdict: a self-clearance's material is
  not asked. A debug build panics only where the two pieces stand under
  a relative motion (the assertion's condition); two pieces in one frame
  would take the same readings silently (read off the condition, not
  run).
- *Could a pair on the wrong body confirm a false verdict?* A lower
  bound's violation is confirmed by the rebuild's `f64` distance alone
  (`clearance::closest_pair`, `Ask::Below`), with nothing compared to the
  lane's enclosure, so a pair read on the wrong body confirms wherever
  the faces it reads there are nearer than the bound. The lane asks only
  about a pair its enclosures did not hold clear of the bound, so the
  true separation is then at or near the bound and the verdict is
  rarely wrong; the witness's points and distance are. On `two_bolts` it
  refused instead (4.5 against `≥ 3`). An upper bound's `Within` is
  confirmed on the lane's enclosure (`over.separation`), so only its
  reported points come from the wrong body. No false verdict through
  the rebuild was constructed.

**Sweep** (readers of a seat's `(at, index)` address that a pick's
projected view stood behind; `same_body`, `.at ==`, `body: 0,`,
`reference_body` callers, `clearance::Selection` constructions in
`crates/editor-core/src`):

- `Witnessing::bodies`: fixed (above).
- `ClearanceSeat::same_body`: fixed (above).
- `Witnessing::read` / `RebuildRead::sides`: keyed by the copy's content
  key, which covers its pieces; unchanged.
- `Witness::sides`, `SideChangeWitness::sides`, `ClearanceRefusal::Engine::sides`,
  their words and pncad's `bodies`: filed, the design row above.
- `measure_between` (`eval/wire.rs`): reads `(at, ent)` only in the
  seat's projected view during the run, with no rebuild and no same-body
  test; correct.
- `checks::at_rest`'s `Saying::read`: resolves a pick's name in the whole
  copy's table and reads the whole copy's body (`reference_body_in`),
  consistently; not this shape.
- `clearance::Selection` (`clearance_at_dials`, `self_intersection`):
  addresses node outputs only and cannot name a piece; its `same_body`
  is right for what it addresses.
- `drive::assertion_at`: replays the node through `wire_clearance`, so
  the fix covers it.
- The other `body: 0,` hits (`names/`, `checks/at_rest.rs`,
  `eval/site.rs`, `coincide.rs`, `mate/corner.rs`) are entity refs into
  a table's own body, not a seat's address of a placed copy.

**Not pinned** (review of PR 11644): the half of `same_body` that keeps two
reads of one pick one body. A mutation that makes a pick never one body
with anything leaves all three rows green, since two coincident bodies also
answer `Violated` with a pair at 0, and only the witness's coordinates
differ. No observable that separates the two was found.
