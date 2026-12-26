---
id: an-edit-to-one-member-proves-a-unions-every-row-again
kind: issue
title: An edit to one body of a union proves again nearly every coincidence of the union, for almost as long as from nothing
status: open
opened: 2026-12-24
priority: P2
cost: H
---

## What a person sees

In a union of 12 blocks, each touching the next, a change of one block's depth keeps the coincidence
row pending for 18 s. From nothing the same document takes 20 s, so the answers that are kept spare
almost none of it (release build, 4 cores, one run). An edit to a body beside the union costs 4 to
10 ms.

## Why

A row is asked first whether what its two faces are read in proves it, and only then whether the node
that decided it does (`crates/editor-core/src/coincide/ask.rs`, the module docs). In this document 88 of
98 rows need the second question. It is asked on the cut of the union, which holds every member, so an
edit to any one of them makes it another cut, and all 88 are asked again.

**Keeping node values across runs does not cure it.** Each of the 88 is replayed at the union, and the
union has changed, so its own value has to be made again whatever is kept of its members.

## What would have to change

One of two things, and neither has been tried:

- the second question reads less than the whole union: the margin of one pair of members, on a cut of
  those two, where the union can say that the others had no part in it;
- the union's replay is made once for all of its rows and brought up to date for one member, instead
  of being made anew.

## A second case, which keeping node values does cure

A canceled question keeps nothing, so a row whose proof takes longer than the time between two edits is
never kept. In a scene of 25 rows that take 9.5 s from nothing, a door canceled every 0.53 s had not
finished in 400 tries (review B of PR 10773; main is the same). The nodes that the canceled replay had
finished are thrown away with it. Kept across runs, they would let each try go on where the last one
stopped.
