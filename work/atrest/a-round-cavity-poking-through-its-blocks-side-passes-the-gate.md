---
id: a-round-cavity-poking-through-its-blocks-side-passes-the-gate
kind: issue
title: A cavity whose curved wall pokes out through its block's side imports as a valid body
status: open
opened: 2026-12-24
priority: P1
cost: M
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
places (`stands::witness_insides_everywhere`), and here every vertex and edge
of the cavity is inside the block, and only the middle of its wall is out.

The embedding question reads this configuration, and no finish asks it
(`work/embed/the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell.md`
says what it waits on).

## Done when

The body above is refused at the finish, round and elliptic, and the sentence
in the pierce row is corrected.
