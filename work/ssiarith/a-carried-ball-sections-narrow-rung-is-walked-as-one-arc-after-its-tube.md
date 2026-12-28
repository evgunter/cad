---
id: a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube
kind: issue
title: A carried section's narrow rung is proved one arc by a second walk after the tube's: a ninth of ball ∪ rod once the two open regressions are out
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [7776, the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did]
---

Found by SECT lane `sect/ball-cylinder-reprofile`, 2026-12-23.

## Measured

ball ∪ rod (a unit ball and `cyl(0.1, 0, r 0.3, z −2..2)`), default ε,
`--release`, callgrind on the main thread, inclusive, in 10⁹ instructions:

| tree | one-arc walks | all of them | `narrow_rung` | whole op |
|---|---|---|---|---|
| `fa2c927896`, first parent of PR 7776's merge | 2 | 0.47 | absent | 25.3 |
| `78165e506` (12-14) | 4 | 2.23 | 1.74 | 29.5 |
| main `e2082bc52` with PRs 9957 and 9707 merged in | 4 | 6.16 | 3.96 | 36.6 |

So the narrow rung is 11 % of that operation, and 3 % of main today, where
the two regressions those PRs fix stand over it.

## What it is

Limb 3 proves each marched branch's tube one arc at the widest rung that
proves. The carry then asks `ssi::certify::narrow_rung`
(`crates/geom-brep/src/ssi/certify.rs:3194`, from `narrow_asked`,
`crates/geom-brep/src/pair_section.rs:3214`) for the narrowest rung that
does, and that is a second walk of the same branch. Here it is one probe
and one walk for each of the two branches, and it costs more than the
tube's own.

Two claims, two rungs, is Ev's decision on PR 7056, which PR 7776 built,
and the pad, the witness's reach and a loop's winding are read off the
narrow chain. This row is the second proof's cost only. The cost of one
box's reading is `the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did`'s,
and a cheaper reading makes this one cheaper too.

## 2026-12-23: re-banded P1

A blocker of `work/sect/a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build.md` (P1), which is parked on it: 11 % of the main thread's instructions
of ball ∪ rod once PRs 9957 and 9707 are in (that row's 2026-12-23
section). (SECT orchestrator)
