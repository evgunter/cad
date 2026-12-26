---
id: unions-of-two-near-flush-prisms-build-and-the-census-leaves-them-undecided
kind: issue
title: a boolean of two prisms whose sides nearly meet builds, and the census leaves the result undecided
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by running it, in the unit
`census-pass-5-reads-two-lines-through-its-own-reader-beside-the-tables-line-line-arm`,
which does not cause it: the chain and the curve-pair table leave the same
bodies undecided.

**The grid.** Two bodies, a block `[-1, 1] × [-1, 0] × [0, 0.1]` and an L of
the same outline with a step at `x = 0.3`, each against a square prism `0.01`
or `0.1` wide standing on or in its side `y = 0`. The square's near edge
tilts by `0.3 ε` or `0.8 ε` over its width, starts on the side or within
`0.8 ε` of it, and the square's height range meets the block's five ways.
All three operations, in both orders: 11,520 runs at `f64`.

| Outcome | Runs |
| --- | --- |
| refused, typed | 10,924 |
| empty | 238 |
| built, census clean | 267 |
| built, census undecided | 91 |

No built body is reported faulty. The 91, by what the census could not read:

| Reading | Runs | A pose |
| --- | --- | --- |
| `CensusUndecidable` between two solids | 35 | the L, width `0.01`, rise `0.3 ε`, on the side at `x = 0.3`, heights `[0.1, 0.2]`, union |
| `CensusRead::PierceStraddle` | 32 | the block, width `0.01`, rise `0.3 ε`, on the side at `x = 0.5`, heights `[0.1, 0.2]`, union |
| `ContainRead::Vertex` | 24 | the block, width `0.01`, rise `0.8 ε`, on the side at `x = 0.8`, heights `[0.1, 0.2]`, union |

**What a user sees**: the operation succeeds and the result does not
validate, where either a clean body or a refusal of the operation is owed.
It is loud.

**Not looked at**: which reader each escalation comes from, and whether one
distance is behind all three.

**Done when** each class validates clean, or the operation refuses it, or
the row says why neither is owed.
