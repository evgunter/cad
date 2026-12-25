---
id: the-picks-made-inside-an-unlogged-scope-are-not-checked-for-a-member-that-took-the-other
kind: issue
title: The picks made inside a k_stats::unlogged scope are not checked for a member that took the other candidate
status: closed
opened: 2026-12-24
closed: 2026-12-25
pr: 11128
branch: boxfinish/a-pick-off-the-record-holds-for-every-member
priority: P1
cost: M
---

## What

`geom_core::k_stats::Pick` states what a pick off the record has to hold:
whatever is handed on is true of every member of the box, whichever
candidate that member takes, and a conclusion about all the candidates is
never drawn from the one kept. Every call of `respell` and `steer` is
checked against it, one by one. A pick that a reader makes inside a
`k_stats::unlogged` scope is the same thing by another door, and none is.

The scopes that choose, by ledger row: `Period::near`'s mark walk,
`Azimuth::near`'s cut side and `box_atan2` (F31); a direction's axis (F43);
a foot's search (F55); the point that a ring is placed by (F59,
`pcurves_rings.rs` `reference_point`); the directions two faces are parted
along (F61, `separating.rs`); which corner is at a singular point (F53,
`chart_singularity.rs` `corner_at`); what steers a volume's walk (F63); an
arrival's own pairs (F69); a clear candidate (F71); and `topo::draft`'s two
(F75); and the point two are read about (F73, `props/mod.rs`
`first_by_coordinates`). `pcurve_cache.rs` (F47), `clearance.rs`
(F41) and `props.rs` (F48) hold readings off the log, and which of them
choose is to be read too; so does `held.rs` (F38), a debug assertion.

The list is every line of `crates/*/src/**/*.rs`, comments and test modules
left out, that calls `unlogged(` or `unlogged_but_escalations(`. It does not
see a scope opened through another function, nor `detached(` with its recording
dropped, which is the same thing and names no row.

## What is owed

The table that the picks have: each scope's pick, its kind, and the reason,
with a member that differs wherever there is one. The scopes then say their
kind as the doors do, so that `flagged_census` can hold the ledger to it.

## What was done

Each scope was read for a member that takes the other candidate, and its
ledger row states its kind: a spelling, a search, an answer or an aside.
`flagged_census` holds a row that a scope cites to exactly one. A recording
that is dropped goes by `k_stats::Sealed::dropped_under`, which names a row
as well, so the scopes that this list could not see are on it.

Two do not hold yet, and their rows say so: two feet that a box ties (F55,
F32's unit), and the point that a torus loop off its torus is read about (F73,
`work/nearpoint/a-torus-face-off-its-surface-reads-each-loop-without-a-strip.md`).
