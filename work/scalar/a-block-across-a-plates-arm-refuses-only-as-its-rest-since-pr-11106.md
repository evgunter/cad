---
id: a-block-across-a-plates-arm-refuses-only-as-its-rest-since-pr-11106
kind: issue
title: A block across a plate's arm refuses only as its base's rest since PR 11106: no wall is read against the plate's top
status: open
opened: 2026-12-26
priority: P2
cost: E
---


## What

`sweep::all cross_solid_apart::a_block_over_a_plates_top_still_refuses`
(`crates/sweep/tests/cross_solid_apart.rs:932`, slow set) wants a block across a plate's arm to
refuse against the plate's top on its base and on a wall, as `CensusUndecidable` (curved within
reach). On main `586a3724ca6` (run locally) and in the 12-26 nightly at all three ε, the body still
refuses, but only as one unrecorded contact of the top and the base:

    across the arm, the base: [UnrecordedContact { contact: ConformalPatch { finding: ContactFinding { pair: ContactPair { a: FaceKey(1v1), b: FaceKey(16v1), class: Rest } } }, witness: "their shared region", margin: Some(MarginDiag(Value(0.0, None, ZeroWord(0)))) }]

Bisected locally between the 12-25 and 12-26 nightlies to SCALAR's PR 11106 (`d137d907ba7`, "a rest
whose area does not read is recorded by a point inside both faces, or is a finding"; green at
`2f8f4d8d63b` just before it). That PR reads the base and the top as a rest over their shared area,
and arm 1 of the backstop no longer calls a seat undecided once the face-pair arm has decided it.
Taking the rest as the base's refusal would be a re-bless with that reason, but the walls, whose
edges cross the top's, are now read against it by nothing. So the row is pinned at every ε at main's
reading, on GREEN's `main-red-seven-sweep-slow-rows-no-row-holds-at-9139cf098c`.

## Fix

Say whether a wall that crosses the top's edges should still be read against the top once the base's
rest is the finding (PR 11106 says a joint stays a finding beside its seat until it is recorded).
Then re-bless the row to take the rest for the base, and either the wall's finding or a sentence on
why none is owed. Unpin.

## Reproduce

    cargo test -p sweep --test all -- --exact cross_solid_apart::a_block_over_a_plates_top_still_refuses
