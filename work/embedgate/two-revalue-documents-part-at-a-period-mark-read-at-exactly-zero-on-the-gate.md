---
id: two-revalue-documents-part-at-a-period-mark-read-at-exactly-zero-on-the-gate
kind: issue
title: On the gate, two documents built at two parameter values take different decisions after a period mark reads exactly 0 in one and a rounding below in the other
status: closed
opened: 2026-12-23
priority: P2
pr: 10118
branch: embedgate/revalue-period-mark
closed: 2026-12-24
---

## Finding

Found by the landing census on `embedgate/gate` `300744510a`, default ε,
f64. Both tests pass at the default ε on main's nightlies of 20 and 21
December:

- `editor-core::all revalue_corpus::revalue_boss_union`
- `editor-core::all revalue_corpus::revalue_plate_param`

Each builds its document at `p0` and at `p1`, all variables moved, and
compares the decisions taken. On main each compares in step, the move in
which every variable grows by the same share. On the gate neither move
keeps the two builds together: "the builds at p0 and p1 took different
decisions under both moves" (`crates/editor-core/tests/revalue_corpus.rs:196`).

**What parts them, under the apart move** (read off the two
`…_apart_to_its_parting` tests, which stop there and print it):

| document | decision | predicate | margin at `p0` | margin at `p1` | next decision at `p0` | in step on main |
|---|---:|---|---:|---:|---|---:|
| `boss_union` | 2169 of 24,708 | `period_near_mark` | −8.881784197001252e-16 | 0 | `period_near_mark` | 2,626 |
| `plate_param` | 5196 of 22,411 | `period_near_mark` | 0 | −8.881784197001252e-16 | `curve_carrier_gap` | 3,345 |

The mark is `crates/geom-core/src/period.rs:538`. One side is exactly 0
and the other one rounding below it, so the two answers have different
signs and the builds take different paths after it. The in-step move
parts too, but the test does not say where.

`work/onecopy/main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482.md`
is the same predicate read at 0 against a rounding, on main, at
ε 1e-6 and 1e-12. There the builds flip and stay in step; here they
part, at the default ε.

## Diagnosis

Read on `embedgate/gate` `cb999c93395`, and again on
`embedgate/merge-main-2` `4f42b28a516` (instruments:
`probes/revalue-period-mark/`).

**P2: the parting is inside the at-rest question's walk**, in both
documents, at `p0` and `p1`, under both moves. The stack runs `finish`,
`AtRestBody::embedded`, `clearance::embedded_at_rest`,
`part_distance::read_to_face`, `ConicArc::hit`, `Azimuth::near`,
`Period::near_turns`. With the question's decisions left out, the in-step
builds agree on every choice and every check, the bodies have the same
keys and structure, and every ask answers `Embedded` at both.

**The mark reads as its contract says.** The point asked about is half a
turn from the middle of the arc it is asked against (the joint of a rim's
other two arcs, the far side of a half circle), so the margin is 0 in ℝ
and the last bit picks its sign. `Period::near` names one point by either
copy (`docs/predicate-dimension-audit.md` row F31).

**Why it parted a build.** The question ran outside
`scope::checking`, so its decisions were recorded as choices that steered
the build, though every answer but `Embedded` only refuses the body.

## The fix

The question is asked as a check at each of its callers, and
`revalue_corpus` compares each ask as a stream of its own, up to where the
two walks may part, which must be a tie. boss_union's asks are read whole,
with the copy picks (row F31) left out of that stream alone. What the other
two documents' comparison leaves unread, and why, is
`work/embedgate/revalue-reads-most-of-the-embedding-question-only-to-its-first-tie.md`.

## Closed on the gate's third merge of main

On `263d7d9cbb`, default ε, neither document parts at a period mark, and the
checks paired before each apart row's parting are the counts that PR 10118
pinned: 2,714 of `boss_union`, 4,309 of `plate_param`. `boss_union`'s two rows
pass. `plate_param`'s two are red for another reason, a cell halved across
either of two equal widths, which is
`work/embedgate/revalue-reads-most-of-the-embedding-question-only-to-its-first-tie.md`.
