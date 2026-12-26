---
id: a-union-of-two-stacked-prisms-builds-in-one-order-and-refuses-the-pierce-in-the-other
kind: issue
title: a union of two prisms touching along a shallow edge refuses its own record of the touch, in both operand orders
status: parked
opened: 2026-12-24
priority: P2
cost: M
refs: [a-short-near-collinear-overlap-is-recorded-as-a-crossing-not-an-overlap, the-line-pair-chain-goes-once-one-record-pairs-read-the-plane-instance]
blocked_on: [the-census-reads-one-plane-records-pairs-through-the-plane-instance]
---

**The two solids.** `a` is the block `[-1, 1] × [-1, 0] × [0, 1]`. `b` is a
prism over a square of side 0.5, on `z ∈ [1, 2]`, so it stands on the plane
of the block's top. Its near side starts `0.3 ε / φ` short of the block's
corner `(1, 0)`, leaves the line `y = 0` at `φ = 3e-8` radians, and crosses
it at a twentieth of the overlap. The rest of `b` lies outside the block.

**What happens now** (main `3e6db6a1e38`, `f64`, ε = 1e-9). `union(a, b)`
and `union(b, a)` both refuse
`ResultInvalid { NotFinished { [StaleContactDeclaration { EdgeEdge }] } }`.
Both intersections are empty and both differences build, which is right.

**What happened when the row was filed** (`30268a687b8`). `union(b, a)`
built, two solids that touch along the overlap. `union(a, b)`,
`intersect(a, b)` and `subtract(a, b)` refused `CurvedPierceUnsupported`.

## Trace

**The pierce is mended, and the order that built was right.** The payload
was operand A, `a`'s top edge along `y = 0` against `b`'s near side,
`trim: None`. The arm was the planar lane's line arm (`boolean/reduce.rs`),
`SpanVerdict::Pierce` with ends that do not straddle the plane
(`LINE_PIERCE_UNSTRADDLED`), which goes to `plane_refused` and its
`frontier(None)`. The edge's end `(1, 0, 1)` is on the plane and owns the
root by its run. The reading of the run against the face's boundary
(`face_reading::on_the_run`) found `b`'s corner on it, answered that place as
a pierce, and the arm took any pierce there for a contradiction. PR 10816
gave it an arm of its own (`crossed == 0`): the edge is split at the corner.
No pose of the sweep below raises `CurvedPierceUnsupported` now, in either
order or in any op.

**The union now fails at its finish.** The result is right in both orders:
two solids of volume 2 and 0.25, and an edge–edge record of the run that
`a`'s top edge and `b`'s near side share. The record's confirm
(`census.rs`, `confirm_edge_edge`, `edges_meet`, `lines_meeting`) reads that
the two do not meet, so the record is stale.

- The glue put the two coplanar faces on one plane record, so the pair is
  read by the census's chain (`ee_meeting`) and not by the curve-pair table.
- `parallel_reading` levers the tilt at the shorter edge's whole length:
  `3e-8 · 0.5 = 1.5e-8`, past `Kε`, so not parallel. The overlap reading is
  not asked.
- `crossing_reading` finds an end within ε of the other's line, so no
  crossing.
- The table, asked of the same two edges, reads the run.

Both edges stand within ε of each other over the whole overlap, 10⁷ ε long
here, so the run is there and the record is true. The confirm is wrong. Until
PR 11045 the chain read a crossing at a point, which is not right either, and
which confirmed the record. PR 11045 made that "no crossing", which is right,
and nothing then reads the run. (The two merges were read, and not built
one by one.)

## How ordinary the poses are

A union refuses where two edges in one plane stand within ε of each other
over the whole of an overlap longer than `Kε`, and the shorter tilts past
`Kε` over its own length. So the overlap is under about `2ε/φ`:

| ε | φ | overlap |
|---|---|---|
| 1e-9 | 3e-8 | to 6 cm |
| 1e-9 | 1e-6 | to 2 mm |
| 1e-9 | 1e-2 | to 200 nm |
| 1e-6 | 1e-4 | to 2 cm |

No pair at a visible angle and a round offset refuses so. At `φ` 1e-2, 0.1
and 0.5 radians with overlaps of 1 cm, 10 cm and 25 cm, all three ops are
right in both orders at ε = 1e-9 and 1.37e-12. At 1e-6 some of them refuse
`Escalated`, in band, which is not this. What a user can meet is a side that is off a line by rounding:
coordinates written to eight decimals, over an overlap of centimetres.

**Band: P2.** The refusal is typed, no answer is wrong, and the poses are
narrow. It is not P3, since it refuses unions that built before PR 11045.

## The fix, and what is open

The choice is the open design question of
`a-short-near-collinear-overlap-is-recorded-as-a-crossing-not-an-overlap`
(CENSUSREAD): what the census reads of such a pair on one plane record. Two
roads:

1. **The chain reads the run.** Past the parallel screen, where no crossing
   is found, ask the overlap reading once more, with the *greatest* distance
   over the overlap for the gap. It is Zero exactly on a run.
2. **The pair goes to the plane instance**, as C5 and CPAIR's parked unit
   have it (`the-census-reads-one-plane-records-pairs-through-the-plane-instance`),
   and the chain goes. That unit waits on another.

The table cannot take the pair: two curves on one surface record are no curve
pair (C5).

Road 1 was built as a trial and taken out again, on branch
`topo/stacked-prisms-order` (the commit titled "Trial"). PR 10658 already
decided the same class for two records, by C5. Measured with the trial off
and on in one build: the pairs above and their neighbours (`φ` 3e-9 to 0.5
both sides of the line, five crossing places, five height ranges, six
overlaps), all three ops, both orders, each volume checked against the closed
form:

| ε | runs | unions refused as stale, off → on | right, off → on | right and lost | wrong volume |
|---|---|---|---|---|---|
| 1e-6 | 11,100 | 224 → 0 | 5,778 → 6,002 | 0 | 0 |
| 1e-9 | 14,100 | 492 → 0 | 5,119 → 5,611 | 0 | 0 |
| 1.37e-12 | 14,400 | 648 → 0 | 8,416 → 9,064 | 0 | 0 |

The other runs refuse `Escalated`, in band, the same with the trial and
without.

**What the trial costs.** Its census rows were run (597, of which 4 failed):

- **It leaves pairs undecided that the chain settles now.** Where one end of
  the overlap is within ε of the other line and the other is in the gap (0.4 ε
  and 4.9 ε, say), the chain reads no crossing and is done. The overlap reading
  asked after it has an end in the gap, so it escalates.
  `census::segment_fuzz::the_ends_places_decide_a_crossing_across_the_box`
  finds such draws. The sweep above met none that refused a Boolean.
  Whether such a pair is owed "no run" or a refusal is part of the question.
- **Three rows of `census::shallow_runs` pin that the chain reads no run**:
  `pass_5_reports_a_shallow_run_as_an_overlap`,
  `a_pair_on_one_plane_record_keeps_the_chain` and
  `every_reader_of_an_overlap_reads_the_shallow_run_on_two_records`.
- **A box less such a union refuses `Revert`**, as the same two solids with no
  tilt do.

**Done** when both orders of the union build at 1e-6, 1e-9 and 1e-12 with the
volumes 2 and 0.25, by whichever road the design row takes.

## Waits on the plane instance (2026-12-26)

The chain is not mended in the meantime. CPAIR has dispatched the plane
instance, and its census unit replaces this chain and reads such a pair as the
run that it is, which is how C5 already reads one across two records. The trial
above would reverse three pinned rows for a reader that is about to go. If
that unit stalls, open this row and land the trial.
