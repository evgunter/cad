---
id: three-holders-relog-a-kept-record-without-asking-whether-it-is-exact-here
kind: issue
title: Three holders relog a kept decision record without asking whether a replay is exact where they stand
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found in the second review of PR 10306. That PR put "may this kept
record stand for deriving it again here" in one place,
`k_stats::Replayable::here`, which `k_stats::replay_or_derive` asks for
certificates and for a selection's side at infinity. Three holders keep a
raw `Recorded` instead, taken through a bracket, and `relog` it with
nothing asked. One question has four homes.

`here` asks four things: the role the record was taken in against the
scope's, whether either stands inside an attempt of the reader door,
whether the derivation left K samples, and whether the thread keeps every
decision of the symbolic lane.

## The three, and what each leaves unasked

**No misrecord is known.** What follows is from reading, not from a run.

- **A finished leaf's record**: `finish::held_leaf::take`
  (`AtRestBody::relog_held`, `crates/topo/src/validate.rs`) at `f64` and
  `Probe`, and `finish::box_leaf::take` (`GateRun::record`,
  `crates/topo/src/finish.rs`) at the box scalars. The finish runs where
  the leaf is built, or where a `⊔`'s gate is first read, and every taker
  relogs it.
  - *Role*: not asked. Nearly all of a finish runs under `checking`, so
    its verdicts are checks wherever it is taken; a verdict it leaves
    outside one would keep the builder's role in a taker that checks.
  - *Attempt*: not asked. A taker inside an attempt would miss an unlogged
    check's escalation. No taker is known to stand in one.
  - *Samples*: not asked. At `Probe` the finish samples once, in the node
    that built the leaf, and each taker logs its verdicts with no sample.
    That may be what F34 (`docs/predicate-dimension-audit.md`) wants, since
    the finish did run once, but it is said nowhere.
  - *Decision lists*: not asked. At `Sym` a `⊔`'s gate is on the
    re-valuation recorder's list once, under its first reader, and on no
    later taker's.
- **A kept verdict's finish record** (`KeptVerdict::held`), relogged by
  `Assembled::graft_leaf` in `crates/topo/src/finish.rs` as the arrival is
  grafted. It is the same record as above, one hop on, so the same four
  stand open.
- **A profile's or a path's second pass** (`pre.decided`), relogged by
  `run_op` and `wire_profile` in `crates/editor-core/src/eval/wire.rs`
  where the `f64` lane stands at the nominal and skips that pass. Only
  `f64` skips it, so there is no sample and no symbolic decision to lose.
  The role and the attempt are not asked: both passes run in a node's op,
  in a choice and outside any attempt, and nothing holds that.

## What to do

Bring each to a `Replayable`, so that the question has one home and each
holder says what it does where the answer is "not here". The first two
cannot simply derive again: the taker would run a whole finish. So the
work is to decide, for each of the four, whether it can arise at a taker,
and to make it unrepresentable or refused where it can.
`replay_or_derive`'s doc marks this as *Not yet*.

**Done when** no production code relogs a raw `Recorded` in place of a
derivation, or each that does says at its site why the four cannot arise,
with a row that would go red if one did.

## Read 2026-12-26 (nothing run)

Are there more than three holders on main? A search for `relog(` in `crates/*/src` finds four more
callers that hold a raw `Recorded`, and all four relog it in the function that took it:
`door_one` (`crates/topo/src/census.rs`), `moved_and_asked` and the refusal arm of `held_leaf::held`
(`crates/topo/src/finish.rs`), and `placed_dual` (`crates/topo/src/over_base.rs`). Nothing is kept
for another place there, so role and attempt are the same by construction.
`Held::leave` (`crates/topo/src/kept_reading.rs`) and `read_or_derive`
(`crates/geom-brep/src/locus_certificate.rs`) relog what `Replayable::here` gave.
So the row's list of three stands. A type that keeps a `Recorded` past its function would have to
leave these four alone, or give them a bracket that puts its own record back.

## 2027-01-02: one holder is left

The box-scalar sweep-leaf switch is deleted, and the first two with it: a finished body holds no record for a taker,
`AtRestBody::relog_held`, `KeptVerdict::held` and `Assembled::graft_leaf` are gone. What is left is the third, a
profile's or a path's second pass (`pre.decided`, two sites in `crates/editor-core/src/eval/wire.rs`; searched for
`relog(` in `crates/*/src`). No misrecord is known there either.
