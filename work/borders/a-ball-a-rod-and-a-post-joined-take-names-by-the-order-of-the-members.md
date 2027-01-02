---
id: a-ball-a-rod-and-a-post-joined-take-names-by-the-order-of-the-members
kind: issue
title: A ball, a rod and a post as wide as the rod, joined, take names by the order of the members, and two orders of six refuse
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## What a user meets

A ball of radius 0.7 with its poles on z, a rod of radius 0.5 along z from -2 to 2, and a
post 1 × 1 and 4 long along x, all about the origin, joined. A saved name is found no more
after the members are reordered.

- With the rod's seams at 90° from x, all six orders build, and give more than one table of
  names.
- With them at 0 or 30°, four orders build, again with more than one table. The other two
  refuse at the step that takes the last member: "could not carry a contact record the
  Boolean found onto its result".
- With the post along y: at 30 and 90° as the last. At 0° four orders build, with more
  than one table, and two refuse their names: "no naming rule covers this construction".

The ball less the rod and the post names in one order of the two tools only, in every one of
these poses. The other refuses in those same words.

Main did the same before the fix of
`a-rod-and-a-post-that-touches-its-wall-refuse-as-two-tools-in-one-order`, but for two more
orders that refused.

P1: names must not follow the order of the members
(`crates/editor-core/src/names/README.md`, N2).

## Why

Not traced, and which names differ was not read.

## Done when

The six orders of the join, and the two of the cut, give one table in each pose, and all of
them build.
