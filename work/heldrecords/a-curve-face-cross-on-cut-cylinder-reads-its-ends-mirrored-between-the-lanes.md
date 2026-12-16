---
id: a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes
kind: issue
title: A curve-face cross on cut_cylinder reads its ends mirrored between the f64 witness and the Interval replay, so the parity pin stays red
status: closed
opened: 2026-12-14
priority: P1
cost: M
closed: 2026-12-16
---

Filed by `heldrecords/one-foot-parity` (2026-12-14). It is the residue
of `the-one-foot-bracket-is-proved-at-the-replay-alone-so-cut-cylinders-vectors-part`
once the one foot's search is off the log (ledger row F55).

## What

`crates/editor-core/tests/witness_premises_rows.rs`
`a_point_replay_states_the_witnesss_vector_on_curved_documents` stays
pinned to stop on `["cup"]`, and this row holds it red on
`cut_cylinder`. The merge that moved it is #9203
(`scalar/one-foot-on-a-carrier`, merge `7e6ff5b634`).

With F55, every predicate count of `cut_cylinder`'s row 2 is equal
(4385 verdicts in each lane). The two vectors differ in one block of
four, indices 3180–3183:

| index | `f64` witness | `Interval` replay |
|---|---|---|
| 3180 | `curve_face_end_run_at` Negative | Positive |
| 3181 | `curve_face_end_run_at` Negative | Positive |
| 3182 | `curve_pair_span_end_side` Negative | Positive |
| 3183 | `curve_pair_span_end_side` Positive | Negative |

The six verdicts before it (`curve_pair_span_end_side` ×2,
`curve_face_pose_belly_graze`, `curve_face_pose_plane_parallel`,
`curve_pair_span_end_chord` ×2) and those after match. So it is one
`curve_face::cross` of an edge against a plane, whose end rule's runs
and sides read from the opposite side of the plane.

**Where.** Tier 3's check 7 → `topo::region::walk` → `read_path`
(`Path::Single`, `parallel = false`, forward and back) → `offer` →
`landings` → `curve_pair::on_surface::co_surface` → `curve_face::cross`
→ `place` → `carrier_distance::run_on` → `run_within`, on the face's
edge `(0, π)`, the query's chart `u ≈ 4.368`. The run read is
`(0, 4.368…)`, its middle `2.184…`, `|dist| = 0.4089…` in both lanes.

**What is equal across the lanes.** The plane is the ruling leg
through the query foot, normal `(0.9413, −0.3376, 0)` in both lanes to
about 1e-14; its two legs (forward, back) differ only in `u_ref = ±z`.
The query foot differs by about 1e-14: chart `uv` `(4.368004894237396,
1.9951250030080665)` at `f64` against `(4.368004894237382,
1.99512500300804)` at `Interval`, its point about 1e-13 apart in `z`.
Both are legitimate feet well inside the band. The input is the chart
point through `QueryFoot`, not the one foot's returned candidate.

**Not traced.** Instrumented, each lane makes the same sequence of
readings for this query: the same path order, forward order and signs
(− − − − + + + +). Three hypotheses remain:

1. an upstream difference in which query or edge the walk reads first,
   so the witness's block at 3180 is another query's or edge's read
   (the region walk's or the face's edge order);
2. the same cross read with its end rule mirrored (`cross`/`place`,
   which read `span.params()` and join roots to ends; the run prints
   reversed, `(4.368…, 0.0)`, in both lanes); or
3. a lane-dependent pick (PR 9322's review, untested):
   `geom/src/curves/on_carrier.rs` `held` picks between ends with
   `smaller(end.gap, best.gap)`, and `settle`'s `curve_foot_nearer` is
   a `choose` that ties on a straddle at `Interval` and decides at
   `f64`, so either could select a different foot or leg per lane.

A sign flip at equal `|dist|` against one plane says the point
evaluated lies on the other side of it, not a rounding.

**Narrowed by PR 9322's review (demonstrated).** At `78165e506`, the
first parent of #9203's merge `7e6ff5b634`, `cut_cylinder`'s row 2 is
4403 verdicts in each lane with none differing: the block arrives with
#9203. Quantizing the one foot's candidate to a `2^-40` grid in both
lanes, and also fixing its reach at `1e-11`, leaves the same four
verdicts: it is not the candidate or the reach (probed). #9203's diff is
the range to bisect within; it touches `topo/src/region.rs`,
`geom/src/curves/on_carrier.rs` (`held`, `settle`),
`topo/src/replace_face.rs` and `topo/src/validate.rs`.

**The obstacle.** The witness's `f64` log for this test also holds the
evaluations `corpus::documents()` memoizes (five repeated groups of the
same readings), which an `eprintln` in the readers cannot tell from the
one the witness vector is read from. The next trace keys the readers'
output to the verdict log's index (a `k_stats` hook in a test build) or
evaluates the one document alone with the memo off.

**Also held here (expected, not run):** `editor-core`
`the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`, which
PICKUP recorded red on main with the one foot's bracket as its first
difference (PR 9309). With F55 the bracket leaves the log, and its next
difference is this block.

## Owed

The cause (1 or 2), and its fix where it lies. Then the parity pin holds
on `["cup"]` again.

## 2026-12-15 — traced, bisected and fixed (`heldrecords/mirrored-cross`)

**Trace.** Each verdict of the four predicates was tagged with a sequence id
as it was recorded (a scratch hook in `k_stats`'s funnel, not kept), and
`cut_cylinder` was evaluated alone in each lane with no corpus memo. Index
3180 of row 2 is then one reading in each lane, by the same path: tier 3's
`RuledFaceRegion::contains` → `region::walk` → `read_path` → `offer` →
`landings` → `co_surface` → `curve_face::cross` → `place` →
`Span::place_root` → `end_rule` → `run_on`. It is **not** the cross the
section above names:

- **The cross.** The cut's tilted ellipse, its span `(-2.1204, 1.0212)` (half
  a turn), against the ruling leg's plane `x = 0` (normal `(-1, 0, 0)`).
- **The roots.** The pose's `PlaneConic` roots are the span's middle
  `-0.5496` and its antipode. The antipode is `-3.6912` at `f64` and
  `2.5920` (`-3.6912 + 2π`, an enclosure `8e-13` wide) at `Interval`.
- **The copy.** The root lies exactly half a turn from the middle.
  `Period::near` decides its mark at the rounding at `f64` (the gap reads
  an ulp under `π`, lower copy). At `Interval` the enclosure straddles the
  mark, so it takes the upper copy.
- **The runs.** The end rule reads each end's run from the root's copy.
  At `f64` that is the run below the start, `(-3.69, -2.12)` (its middle
  at `x = +0.354`, Negative), and the one through the span to the stop.
  At `Interval` it is the mirror pair: the run through the span from the
  start, `(-2.12, 2.59)` (its middle at `x = -0.354`, Positive), and the
  one past the stop.
- **The outcome.** Both lanes read `Past`, so the build is the same. Only
  the trail differs.

So it is hypothesis 3's kind, a lane-dependent pick. The pick is the root's
copy, not `held` or `settle`.

**Bisect.** It does not come from #9203.
- The memo-free trace at #9203's merge `7e6ff5b634`, with F55's three route
  predicates stripped, gives two equal vectors of 4409.
- At `59008adca`, the first parent of #9159 (`conic/anchor`, merge
  `93632ed84`), both vectors are 4409 and equal. The cross reads the span
  `(-π/2, π/2)` with roots `[π, 2.2e-16]`, where the `f64` mark reads
  exactly Zero and takes the upper copy, as `Interval` does.
- At `93632ed84` the four verdicts part.

The hunk is `geom-brep` `intersect.rs` `plane_cylinder_classified`. It mints
the tilted section `Curve3::ellipse_anchored_at`, held on its arc
(`held: Arc { phase }`), where it was centred (`held: Centre`). That moves
the edge's parameters off the symmetric values, so the `f64` tie no longer
reads exactly. The anchored form is right. It exposed the tie and did not
cause it.

**Fix** (on CPAIR/ONECOPY ground, `geom-brep` `curve_pair/span.rs`).
`Span::place_root` names its root through `Span::root_branch`. That is
`Span::branch`, plus one change: a root within the band of the middle's
antipode goes on the upper copy at every scalar. The decision is
`curve_pair_span_root_antipode`, logged, on the margin `P/2 − |t − mid|`,
which reads alike on either copy. Undecided also takes the upper copy, with
its record superseded. This is `Period::near`'s own tie rule, decided at the
band, not at the rounding. Row:
`geom-brep` `curve_pair::span_rows::a_root_at_the_middles_antipode_reads_one_pair_of_runs_at_both_lanes`.
It goes red with the fix reverted, on exactly the mirrored pair of runs.

With the fix, `cut_cylinder`'s row 2 is 4473 verdicts in each lane, all
equal. The 88 new verdicts are the antipode reading. The parity row holds on
its pin `["cup"]`.

**Siblings** (the sweep, PR body):
`work/onecopy/two-readers-still-form-a-run-from-a-roots-copy-at-the-spans-antipode.md`.

### 2026-12-15 — measured: the tie also decides an outcome (a design fork, reported)

Measured with hosted `probe.yml`, base `b9c2d658f` against head `fa9babffc`:
- Over `geom`, `topo` and `editor-core` at both ε, and `sweep` at default ε, with the slow set on: red→green are
  the parity row and `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`.
- Three `topo` `chord_join::torus_ring_rows` winding-count pins move, the
  winding recording the new reading (+9.5%).
- Two `sweep` rows go
  **built→refused**: `a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip`
  and `::a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`. Each `A ∪ B` now refuses
  `CurvedSectorSideUnsupported`.

There the span is a near-full turn, `(0, 2π − 6e-6)` at `0.1` m/rad. The
middle's antipode is the middle of a gap of about `6e-7` m. Both outward
runs lie on the surface, so the copy decides the end rule's answer:
- the lower copy (f64's pick by rounding today) reads `Joined(Start)`;
- the upper copy reads `Joined(Stop)`, which the section then refuses.

So at a genuine antipode tie the end rule's **outcome** rests on the copy.
It is not only its trail, which is all it is on `cut_cylinder`. What the end
rule owes such a root is not settled by C5's text as it reads today. Reported
to the orchestrator with the options; the PR holds the evidence.

## 2026-12-16 — closed by PR 9336 (`heldrecords/mirrored-cross`)

PR 9336 builds C5's end rule as amended by `[ev]` PR 9359. A root's run to
an end is the arc between them that passes no other end, so no answer or
logged verdict rests on which copy names the root. The root is read on the
turn from the span's start. Its sides decide its region:
- inside: the span's two parts;
- past one end of an open span: one run, to that end;
- in a closed span's gap: the gap's two halves, and joined to both it is
  each end's meeting;
- a whole turn leaves no gap.

An undecided side is answered only where its readings agree.
`RootPlace::Joined` carries each end's run, the one door `cross`,
`face_reading` and `witness_params` take extents from.

PR 9336's first fix, the band-decided upper copy, is withdrawn.
`cut_cylinder`'s two vectors are equal, and both parity pins are green at
both ε on hosted runs. The sibling ONECOPY row closes with it.
