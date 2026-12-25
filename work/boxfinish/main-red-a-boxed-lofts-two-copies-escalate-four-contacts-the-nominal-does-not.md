---
id: main-red-a-boxed-lofts-two-copies-escalate-four-contacts-the-nominal-does-not
kind: issue
title: Main red: over its box a loft placed twice in one place escalates four contacts that its census at f64 does not
status: review
opened: 2026-12-24
priority: P0
cost: M
branch: boxfinish/a-boxed-lofts-copies-census-as-the-nominal
---


Found by SMOOTH's `smooth/arc-to-end` lane. Its diff touches no loft and
no census, and the failure is the same on main without it.

## Measured

On main `ddbcec5b843`, default ε:

```
RUST_MIN_STACK=8388608 cargo nextest run -p editor-core --test all --ignore-default-filter \
  -E 'test(a_boxed_lofts_copies_census_as_at_the_nominal)'
```

fails after 99 s at
`crates/editor-core/tests/a_boxed_lofts_copies_census_as_at_the_nominal.rs:77`,
"the same findings over the box". The runs of overlapping rails, asserted
just before it, agree. The kinds do not: 37 findings over the box, 33 at
`f64`. The four extra have `ValidationError` discriminant 74, which
counting the enum's variants in order makes `CensusEscalated`
(`crates/topo/src/validate.rs`). The other kinds agree in number.

The test is in the slow set (`.config/nextest.toml`), so no PR's gate
ran it. It landed with PR 9750
(`a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory`).
Not bisected.

**Tier: DUAL, letter M** (the BOXFINISH orchestrator): the walk is under every Boolean and every census
with a spline or spiric edge, and a wrong rule there loses a meeting in silence.

## Traced (2026-12-24)

- **The four contacts** are the rail at `(0, 1)` against the side of the lower section that ends at its
  foot: `(8, 3)` and `(20, 15)` in each copy, `(8, 15)` and `(20, 3)` across the two. The side's length is
  the variable. The four are one question: its open reading is `MeetRead::Window`.
- **The merge is PR 10137** (by a switch on one tree, not by building its parent). It reads a straight
  edge on the chord of its vertices, narrowed by its two planes, and this side has one plane and a spline
  wall. Reading it on its stored line again answers here, and only because the side is parallel to an
  axis: with the side aslant that leaves four contacts open too.
- **The cause is in the curve-pair walk.** The shared corner is found first, as an end. The walk then
  stops at pieces beside it. The side's far end reads there as wide as the box, so the pair's polish step
  is refused and the pair stands `1.02e-8` from the corner, just off the found meeting's ring, where no
  window clears it.

## Cured

A meeting already found answers for its own stretch (`curve_pair::walk`'s docs, "A found meeting answers
for its stretch"): where its window over two pieces is proved, every pair of them within the band is
joined to it within the band, so the pieces are settled and nothing beside it is polished.
