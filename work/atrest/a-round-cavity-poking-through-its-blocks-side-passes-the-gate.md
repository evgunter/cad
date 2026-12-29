---
id: a-round-cavity-poking-through-its-blocks-side-passes-the-gate
kind: issue
title: A cavity whose curved wall pokes out through its block's side imports as a valid body
status: parked
opened: 2026-12-24
priority: P1
cost: M
blocked_on: [the-at-rest-gate-certifies-embedding]
---

Found by the review of PR 10460 and checked again in its fix pass. It is not
of the elliptic cylinder: a round cavity does the same.

A 6 × 6 × 6 block with a cylindrical cavity of radius 1 and height 2 whose
axis stands 0.95 from the block's side pokes out by 0.05. It imports as a
finished body, with a volume that counts the part of the cavity outside the
block as removed. So does one that pokes out by 0.6. To reproduce, replace
every `, 2.0, ` in
`crates/step-import/tests/fixtures/elliptic-wall/void_tangent_round.stp` by
`, 2.05, ` and import it. At 2.0 it is refused, as pinched against the side,
and a square cavity that pokes out is refused.

`a-solids-own-pierce-blocking-its-pair-has-no-fixture-tier-3-passes` says that
any crossing between two shells of one solid trips check 10. It does not where
the crossing has no witness: check 10 reads the winding at a shell's own
places (`stands::witness_insides_everywhere`), and none that it reads here is across.
The cavity's end arcs do cross the side: with their ends at y = 2.05 they
reach y = 3.05, and the side is at y = 3.

**It waits on EMBEDGATE's gate.** The embedding question reads this
configuration, and no finish asks it yet. Within one solid that question is
the one search for a meeting that no tie states (Ev, PR 9621, `DESIGN.md`
`[topology.tiers]`), so check 10 is not taught to look for this. Once the
finish asks the question
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`), what is left here
is a row that holds the refusal.

## Done when

The body above is refused at the finish, round and elliptic, in a row of its
own.
