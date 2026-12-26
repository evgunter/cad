---
id: a-rough-profile-gives-its-pieces-without-judging-its-joints
kind: unit
title: The profile crate gives each piece's line or circle at rough numbers, without judging joints, trims or crossings
status: parked
opened: 2026-12-26
priority: P1
cost: M
blocked_on: [the-tip-is-five-shapes-and-the-walk-holds-nothing-else]
---

W2 in `crates/editor-core/README.md`: joints, trims and crossings are
judged at the end of the way only, and a rough drawing often fails them.
So a relation has to be measured on pieces that replay would refuse.

## What

A door of the `profile` crate, at every scalar, that walks the steps at
given numbers and gives each piece's line or circle, its ends and its
headings. It holds the choices that a measure rests on (the way an arc
turns, a fillet's candidate) as the caller gives them, and refuses by name
where one stops existing. `prefix_emission` is the nearest thing today,
and refuses as replay does.

It waits for REPEAT's walk, which is what it would read.

## Done when

The door agrees with replay wherever replay accepts, and answers for a
profile whose joints or trims fail.
