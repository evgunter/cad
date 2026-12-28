---
id: the-tubes-bend-over-a-micron-refuses-its-volume-at-sym-since-pr-11092
kind: issue
title: A tube's bend over a micron of its major radius refuses its volume at Sym since PR 11092
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2026-12-27
---


## What

`sweep::all a_tube_over_a_box_leaves_no_reading_undecided::a_bend_decides_at_sym_at_a_micron`
(`crates/sweep/tests/a_tube_over_a_box_leaves_no_reading_undecided.rs:173`, slow set) is red at the
default ε on main `586a3724ca6` (run locally) and green at 1e-6 and the least ε (12-26 nightly):

    Sym<Interval>, major ± 1e-6: the finish refuses NotFinished { findings: [VolumeUncomputable { solid: SolidKey(1v1), source: Face { face: FaceKey(3v1), source: Escalated { cause: Indeterminate { margin: MarginDiag(Enclosure { lo: 0.0, hi: 1.1336107077858382e-6, .. }), .. band: Band { zero: 1e-9, escalate: 1e-8 } ..

Bisected locally between the 12-25 and 12-26 nightlies to SCALAR's PR 11092 (`bf58c776d29`, "check 6
reads every curved face's side"; green at `cdb2ead31d8` just before it). That PR asks a torus region
to be claimed exactly once, at check 6 and at the measurement's door. Over a box of a micron on the
major radius, the claim's margin runs from 0 to 1.1e-6, which the default band cannot decide.
Pinned red at the default ε at main's reading, on GREEN's
`main-red-seven-sweep-slow-rows-no-row-holds-at-9139cf098c`.

## Fix

Read whether the cover's margin over the box is the box's (a micron of major radius moves the claim
by that much, so the row should ask at a smaller box or say the refusal) or the reading's (the
region's claim is whole by construction, so it should not widen with the box). Unpin.

## Reproduce

    cargo test -p sweep --test all -- --exact \
      a_tube_over_a_box_leaves_no_reading_undecided::a_bend_decides_at_sym_at_a_micron

## Closed (GREEN, lane B, round 11)

Settled on main by READREACH's PR 9980 (`e88b622677d`, "One view of a moving value's ends": every bracket and validity read at `Sym` answers the read door). Bisected locally at ε = 1e-9 over the merges after `586a3724ca6`: still red at `33a3f5633c1` just before it, green at it and on main `8515c571224`. The pin that this row carried came out in the same green PR.
