---
id: the-identity-clause-reads-two-zero-angle-sectors-along-one-ray-as-overlapping
kind: issue
title: bounds_overlap's identity clause reads two zero-angle sectors along one ray as overlapping, even nested and disjoint
status: closed
opened: 2026-12-07
closed: 2026-12-24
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

## Closed

`bounds_overlap` and its identity clause are gone. `sector_overlap` reads
each bound of one sector against the other's two edges, by where they stand,
so two slivers along one ray overlap where one's bound stands inside the
other and not where they are nested apart; one whose own two bounds run
together refuses (`Unread::OneBound`). Rows
`boolean::sectors::tests::two_slivers_along_one_ray_overlap_only_where_they_do`
and `a_corner_of_one_ray_neither_overlaps_nor_is_run_into`.
