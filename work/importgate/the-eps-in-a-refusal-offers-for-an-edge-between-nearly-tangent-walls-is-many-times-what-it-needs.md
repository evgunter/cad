---
id: the-eps-in-a-refusal-offers-for-an-edge-between-nearly-tangent-walls-is-many-times-what-it-needs
kind: issue
title: The ε_in a refusal offers for an edge between nearly tangent walls is many times what it needs
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 11709, and shown there.

## What

A refusal of an edge whose printed curve misses the built one offers the
ε_in at which the printed curve lies within the band of the *built curve*
(`agrees_at`, `crates/step-import/src/build.rs:2487`, by `lies_within`). An
edge is also read where its printed curve lies within the band of both
*walls* and names the built piece (`own_piece`, the same file). Where the
walls cross at a small angle the second needs far less: a curve that is d off
the walls may be d over the angle's sine off the built one.

Two rods of radius 0.5 and 0.4999 m, crossed and united, at a run's ε of
1e-9:

- the printed curves slid 1e-7 m near where the pieces pass nearest: refused,
  offering ε_in ≥ 1.2e-7 m. The file reads at 5e-9 m, 24 times less.
- the printed curves pushed 3e-8 m out of the walls, the file declaring an
  ε_in of 2e-7 m: refused on another question, whose sentence says to
  import with a much smaller ε_in.

## Why it matters

A person who takes the offer reads the whole file that much more coarsely,
and may be sent on to a refusal that asks for the opposite.

## What would close it

Offer the least ε_in at which either reading takes the edge: the distance of
the printed curve from its two walls, where its tube and the built piece's
certificate hold at that band, else what is offered today.
