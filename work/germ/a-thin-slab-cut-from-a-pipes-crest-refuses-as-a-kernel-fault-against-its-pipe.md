---
id: a-thin-slab-cut-from-a-pipes-crest-refuses-as-a-kernel-fault-against-its-pipe
kind: issue
title: A thin slab cut from a pipe's crest refuses as a kernel fault when it meets its pipe again
status: open
opened: 2026-12-24
---


## What

Found by a review of PR 10675, and not of its making: the review met the same
refusals on main. A slab that dips into a pipe's crest is cut by the pipe into
a *plug* (inside) and a *foot* (outside). Each is a finished body. Met with the
same pipe again, some refuse `ClassificationInvariant`, which is the kind for a
kernel fault, on input that is only thin.

Counted at ε 1e-9 on `ee6348768a`: 612 operations, of which 288 answer with
the right volume, none with a wrong one, and 324 refuse. 24 of the refusals are
of this kind:

| refusals | what it says | where it is raised |
|---|---|---|
| 12 | a line whose ends straddle a plane face's plane was answered with no crossing strictly inside it and no window | `crates/topo/src/boolean/reduce.rs`, `SpanVerdict` |
| 8 | germ record without a clean In/Out transition after rewrite | `crates/topo/src/boolean/recl.rs`, `mark_germ` |
| 4 | odd number of surviving crossing records at a vertex pair | |

## The fixture

The pipe is the unit circle in the `yz` plane, extruded 4 along `x`, and turned
about `x` by 3.3 or π/2 to place its seam. The slab is the prism on
`(0.5, −0.4) … (2, 0.4)`, `z` from 1 to `1 + t`, turned about `(2, 0, 1)`: first
by `a₂` about `x`, then by `−a` about `y`. `plug = slab ∩ pipe`,
`foot = slab ∖ pipe`.

All 24 have `a₂ = 1e-3`, a slab leaned a milliradian across the pipe.

| `a` | `t` | piece, and how it is moved | says |
|---|---|---|---|
| 0.05 | 40ε | plug, unmoved and by `−0.7ε` along `x`: `∩`, `∪` | germ record |
| | | the same: `pipe ∖ plug` | odd number |
| | | foot, the same two: `∩`, `pipe ∖ foot` | germ record |
| | | the same: `∪` | odd number |
| 0.05 | 40ε | foot, by `±0.7ε` along `z`: `∪`, `pipe ∖ foot` | straddle |
| 0.05, 0.01 | 1e-4 | plug, by `±0.7ε` along `z`: `∪`, `pipe ∖ plug` | straddle |

The unmoved ones need no near-coincidence of a user's: the plug is what the
kernel itself has just cut. The probe is `shallow` in
`crates/sweep/tests/zz_wall_probe.rs` at `aa884555319`, on the branch
`scalar/review-wall-turn-p`.

## What is not known

The cause is not traced, nor whether the three are one. Rows that reach the
same refusals from elsewhere:

- `work/splitdoor/a-held-germ-can-land-on-a-record-the-lump-cancelled.md` had no
  body that reaches it. The 8 may be one;
- `work/germ/the-line-straddle-rule-is-written-twice-and-on-plane-restores-the-retired-shape.md`
  is of the rule that the 12 break.

## Owed

The answer, or a typed refusal that names the two features it could not tell
apart. Done when the fixture gives no `ClassificationInvariant`.
