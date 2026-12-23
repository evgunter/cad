---
id: two-revalue-documents-part-at-a-period-mark-read-at-exactly-zero-on-the-gate
kind: issue
title: On the gate, two documents built at two parameter values take different decisions after a period mark reads exactly 0 in one and a rounding below in the other
status: review
opened: 2026-12-23
priority: P2
pr: 10118
branch: embedgate/revalue-period-mark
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
`revalue_corpus` compares each ask as a stream of its own, up to its
first parting, which must be a tie.

**What the comparison loses.** The walk picks its next cell off the
decision that turned, so past the first tie an ask is not compared, and
a constant that should have moved, first read there, goes uncounted. In
boss_union the second ask is read for 12 of its 12,106 decisions. Leaving
row F31's decisions out of the comparison would win nearly all of it
back; that is the other two rows' question, named in each.

**A second tie, in plate_param's asks of the plate with its hole.** With
the F31 decisions left out, the third ask still parts, where no decision
turns: `clearance::split_by` halves the larger of two cells, and the
hole's two half walls are one size in ℝ (0.7500000000000001 against 0.75
at `p0`, ..07 against ..09 at `p1`), so the last bit picks which is
halved. The choice is cost alone, as `split_by` says of its axis, and
both walks answer `Embedded`. The comparison does not reach it, since the
ask has parted at a period mark first; if the marks leave the record,
`ties` will refuse this parting until the pick is steadied or recorded.
