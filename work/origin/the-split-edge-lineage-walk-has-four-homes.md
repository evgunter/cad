---
id: the-split-edge-lineage-walk-has-four-homes
kind: issue
title: The SplitEdge lineage walk is written four times, each with its own stop, bound and cycle refusal
status: closed
opened: 2026-09-30
closed: 2026-12-18
priority: P1
cost: M
refs: [a-split-half-loses-the-lineage-of-a-twice-crossed-edge, 5086]
pr: 9601
branch: origin/one-split-edge-walk
---


## What

Four loops chase an edge's `Provenance::SplitEdge` records parent to
parent:

- `topo::Body::split_root` (`crates/topo/src/provenance.rs`): one body,
  a caller's stop predicate, bounded by the edge count, refusing
  `SplitLineageCycle`;
- `editor-core` `names::borders` (the obstacle chase, ~`borders.rs:216`):
  one body, falling back to the boolean's `dead_split` rows for a key
  with no record, with its own bound and `Emission` refusal;
- `topo::boolean::discard` (~`discard.rs:99`): one body, collecting
  the whole chain, detecting a cycle by `chain.contains`;
- `editor-core` `names::emit_topo::chase_split_edge_to_table`: a
  split's two halves, reading each hop's record from whichever half
  holds the key.

Each loop is the same walk with a different place to look up a key's
record, a different point to stop at and a different refusal. When
the records do not all live in one body, each loop has to find that
out for itself. That is how the split's naming lane came to stop at a
key the other half held
(`a-cylinder-split-refuses-missing-upstream-once-its-pieces-rank`), and
`a-split-half-loses-the-lineage-of-a-twice-crossed-edge` is the same
gap in the readers still left.

## The fix

Add one walk in `topo` that takes a record-lookup closure and a stop
predicate, with one bound and one cycle refusal. `split_root` becomes
the case that looks up its own body, and the other three become calls
to it. Priced M: `discard.rs` wants the whole chain, not the root, so
the walk has to yield the chain or visit each hop.

## The copies the walks read beside the records (`fuse/split-hop-lineage-at-append`, 2026-10-14)

Three naming tables copy `SplitEdge` records out of a body before a
kill drops them:
- `SplitNaming::joined_lineage`, written by `SplitNaming::record_joins`
  (`crates/topo/src/splitting/finish.rs`);
- `BooleanNaming::killed_lineage`, written by `edge_join::join_stage`
  (`crates/topo/src/boolean/edge_join.rs`) and, for the edges the
  merge kills, by `boolean::ops::finish_output`;
- `DiscardRow::boundary_chains` (`crates/topo/src/boolean/discard.rs`).

The Split's `joined_lineage` and the Boolean's `killed_lineage` take
their records the same way (`edge_join::split_records`) and share one
writer, which asserts that an edge never gets two parents
(`edge_join::record_killed_lineage`).
None of the three is a list of mints, since each is written in kill order and a
join can kill a child before its parent; each is as acyclic as the
records it copies, and the argument is stated once, on
`Provenance::SplitEdge` (`crates/topo/src/provenance.rs`). So the
cycle refusals left in the readers belong to this row, and the one walk
it asks for should take the copies as another record lookup. As
filed (the next section says what they do now):

- `emit_topo::chase_edge_to_table` (~`emit_topo.rs:99`), which steps
  through the chains' hops and the boolean's `killed_lineage`
  (`KilledSplits`) and refuses
  `SplitLineageCycle` past its hop bound;
- `emit_topo::chase_split_lineage` (~`emit_topo.rs:191`), which steps
  through `joined_lineage` where a half holds no record, and refuses
  `SplitLineageCycle` past its edge-count bound;
- `borders.rs`'s `Obstacles::up_lineage` (~`borders.rs:280`), which
  reads `split_from` (each body's records merged with the chains' hops
  and with each boolean's `killed_lineage`, in `Obstacles::record`)
  and refuses `bug("a piece edge's split lineage is cyclic")`.

Inherited from `join-desync-is-the-catch-all-for-cyclic-lineage-records`, beyond the readers: nothing checks the `SplitEdge` records where `Body::split_edge` writes them, and the three copies (`SplitNaming::joined_lineage`, `BooleanNaming::killed_lineage`, `DiscardRow::boundary_chains`) are `pub` fields a caller can write. The fix checks acyclicity where the records are written, or says at the write site why it cannot. It also decides whether the copies stay writable from outside the kernel. Until both hold, the readers' bounds rest on the writer-access argument rather than a check; the `editor-core` readers now panic on them (below), and `Body::split_root` and `discard.rs` still refuse typed.

## The editor-core readers share one walk now (`wire/one-chain-chase`, 2026-10-19)

`emit_topo::chase_edge_to_table`, `emit_topo::chase_split_lineage` and
`borders.rs`'s `Obstacles::up_lineage` now chase through one helper,
`names::chase::to_root`. It takes a step closure and a bound, and so
does `emit_topo::pair_original` over a split's null-pair rows. When a
walk outlasts its bound, the helper panics (D9 row 4) and does not
refuse typed. The emitters read only rows the kernel's own split or
boolean wrote, so in `editor-core` a cycle is a kernel bug. The panic
message names the rows and why they cannot cycle.

`Body::split_root`'s own `SplitLineageCycle` still passes through
`chase_edge_to_table` and `chase_b` as `NamingError::SplitLineage`.
That is `topo`'s published refusal and stays with this row. When the
`topo` walk this row asks for lands, `to_root`'s callers can take it
as their step.

## Closed

One walk, `topo::split_lineage_root(edge, parent, stop)`
(`crates/topo/src/provenance.rs`): `parent` is the record lookup,
`stop` is asked of every key the walk reaches (so a caller that wants
the chain collects it there), and Brent's cycle detection refuses
`SplitLineageCycle` on the first lap back to a key, whatever `parent`
reads. It needs no bound, so no reader rests on a bound any more.
`Body::split_parent` is the one read of an edge's `SplitEdge` parent.

The homes, now calls to it:
- `Body::split_root`: the walk over `split_parent`.
- `boolean::discard::discard_row`: `split_root` with a `stop` that
  pushes each hop, so `boundary_chains` is the walk's chain; refuses
  `BooleanError::SplitLineage` as before.
- editor-core `names::borders::Obstacles::up_lineage`: the walk over
  the body's records, falling back to `split_from`; panics on a cycle,
  as before. Its `stop` is a memo across walks, so it still asks it
  only of keys this walk has not passed: Brent may revisit a key before
  it refuses, and a memo would end the cycling walk there
  (`borders::tests::a_lineage_cycle_panics_under_a_stop_at_seen_keys`;
  `split_lineage_root`'s doc states the requirement).
- editor-core `names::emit_topo::chase_edge_until` (behind
  `chase_edge_to_table`): the walk over the body's records, falling
  back to the kills' hops (`KilledSplits`). A cycle through the hops
  used to panic, and a cycle through the records refused
  `NamingError::SplitLineage`; both are now the one walk's refusal,
  `NamingError::SplitLineage`, since they were the same refusal
  (a cyclic lineage, a kernel bug carrying the edge).
- editor-core `names::emit_topo::chase_split_lineage` (behind
  `chase_split_edge_to_table`): the walk over the halves' records,
  falling back to `joined_lineage`; panics on a cycle, as before.
- `names::chase::to_root` is deleted.

Beyond the four, the same walk was written in `topo` three more times
and is now a call to it: `boolean::slit::split_reaches` (panics, as
before); `boolean::material`'s tool-edge chase (it answered no tool edge,
silently, once its hop-count bound ran out; it now refuses
`BooleanError::SplitLineage` on a cycle and has no bound)
and its read-back's `Cell::Edge` hop chase (an unbounded `while let`
that would hang on a cycle; it now panics with the invariant).

The write site: `Body::split_edge` writes the record naming `edge`,
which was minted before the key it is written on, so the records point
only to older keys (stated there and on `Provenance::SplitEdge`). The
copies (`SplitNaming::joined_lineage`, `BooleanNaming::killed_lineage`
and `carved_lineage`, `DiscardRow::boundary_chains`) stay `pub`: a
caller that writes a cycle into one now meets an exact refusal or a
panic naming the invariant, not a walk cut short by a bound.

Tests: `provenance::lineage_walk_rows` (every chain length to 70 hops
past several of Brent's laps, with `stop` seeing each key once in
order; every cycle length 1–40 after every tail length 0–40);
`stl` `boolean_discards::an_edge_the_carve_kills_records_its_parent`
now walks the result's records and the carve's copy through the walk.

Sweep: `SplitEdge {` and `split_root(` over `crates`, `demos` and
`tools`. Hits: `split.rs`'s write site and its unit test (records, not
walks); `borders.rs`'s record read into `split_from` (now
`split_parent`); `emit_topo.rs`'s `divided_edges` filter and the split
vertex's record read (one-hop reads, not walks); every `split_root`
caller (`chord_join`, `instance`, `splitting::join`, `boolean::reduce`,
`boolean::join`, `boolean::sectors`, `props`, `emit_topo`'s
`fused_seam` and `chase_b`) is already a call to the walk. What that
pattern cannot match is a walk over a copy keyed some other way, so a
second pass read every reader of `joined_lineage`, `killed_lineage`,
`carved_lineage`, `boundary_chains` and `split_records`' maps
(`slit::split_descent`, `CutRoots::pieces`, `record_killed_lineage`,
`KilledSplits`) and the hop-chasing loop shapes (`while let Some(&_) =
_.get(&_)`, `for _ in 0..=`): the walks found are the ones above; the
other loops (`repetition.rs`, `least_root.rs`, `blend/open/contact.rs`,
`chord_join`'s half-edge run) walk other relations.

What stays open elsewhere: the single-body readers that stop at a key
the other half or a kill holds are
`work/cleavetail/a-split-half-loses-the-lineage-of-a-twice-crossed-edge.md`
and `work/origin/body-split-root-stops-at-a-parent-an-output-stage-killed.md`;
each can now pass its fallback lookup to `split_lineage_root`.
