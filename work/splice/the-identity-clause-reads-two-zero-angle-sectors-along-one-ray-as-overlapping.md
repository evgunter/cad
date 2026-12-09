---
id: the-identity-clause-reads-two-zero-angle-sectors-along-one-ray-as-overlapping
kind: issue
title: bounds_overlap's identity clause reads two zero-angle sectors along one ray as overlapping, even nested and disjoint
status: open
opened: 2026-12-07
priority: P3
cost: E
---

Filed by SPLICE (`splice/sense-free-coplanar-overlap`, PR 8706's fix pass), from the first reviewer's probe (c).

## What

`boolean/sectors.rs` `bounds_overlap`'s identity clause reads two coplanar sectors as one wedge where their bounds are pairwise parallel (`straight` or `crossed`, through `parallel_same_as`). For two zero-angle sectors along one ray `+t` (each with `start ∥ end ∥ +t`), every pairing is parallel, so the clause reads them overlapping. Two such slivers can be nested and disjoint at second order, one curve on each side of the other's two, and the clause still reads them as overlapping.

## Why it is not live

The reviewer found no path that reaches the clause in that shape today; the probe built the sectors by hand. Whether the star can hand two such sectors to the pair search was not traced.

## Owed

Either a guard the clause states (a zero-angle sector is no wedge), or a reading that tells the slivers apart where they can arise. Cheapest is the guard, with the probe as its row.
