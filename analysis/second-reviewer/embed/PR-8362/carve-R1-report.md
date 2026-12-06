
## # Carve-out check of PR 8633

# Carve-out check of PR 8633 `embed/harmonic-corner` at `e5f697931e`

**Verdict: NOT-MERGEABLE-AS-IS**, for one small thing: the hosted lint job is red on this head. Everything else checks out; with that fixed it is an APPROVE.

## MAJOR
**M1. A leftover doc block breaks clippy and still talks about runs and kinds** (code; DEMONSTRATED by the hosted `lint (fmt, clippy, gates)` job on `e5f697931e`; sure). `crates/sweep/tests/the_lift_reads_one_held_line.rs:166-176` is the old row's doc comment, cut off mid-sentence, then an empty line, then the new doc. Clippy: `error: empty line after doc comment` at `:176` (`-D clippy::empty-line-after-doc-comments`), "could not compile `sweep` (test "all")". The stale block also says "The runs break exactly where the kinds say a run does not go on", which is claim 2's one reference to what stayed behind. The PR body's "Local: … lint green" does not match the hosted job. At my last read `mesh budget meter` was green, and `test (kernel)`, `corrupt input` and `closure tests` were still running.

## MINOR
**m1. SELECT's row lost a coefficient in its correction** (doc; sure). Line ~23 now says a held free channel is one "whose `a` and `b` are each zero by structure". `coordinate_line` asks `a`, `b` and `l` of the constant channel.

## NOTE
- n1. The re-taken vertex measurement surfaces a move four orders above the headline: one vertex by 6.5e-11 (`mate5_cyl_eps_rung::a_far_peg_levers_its_tilt_from_its_own_origins`, `u` 1.2 → 1.1999999999345605). It is disclosed in the body, the unit's row, the charttail note and the two-definitions row, each with "nothing bounds it" at the site. No row pins that vertex, and `pcurve_entry`'s own doc does not say the joint can differ from the image's end by more than rounding. (likely)
- n2. `HeldRun`'s doc is main's again and false at a pole; the `held-runs-doc-…` row is re-opened and points at the centre's branch, which is the option B5 allowed. (sure)

## Claims
1. **Held.** `chart_region.rs` and `replace_face.rs` carry exactly the changed lines of `42a1aecdf4`'s diff (compared mechanically). The pole-slit row differs in one doc figure, "4 ulp" → "8 ulp" (B1). `lift.rs`, `props/`, `pcurves.rs`, `geom-core` and `geom-brep` have no diff from main. No `joints`, `LiftJoints`, `JointWhole`, `JointKind` or `surface` in code. Two things are new text rather than old hunks, both inside A3's cut: the topo meet row, rewritten onto `joint_point`/`exit_point` in `joint_point_rows.rs`, and the sweep file reduced to its one row.
2. **Falsified once** (M1's stale doc block). Otherwise held: the only other mentions of the joint record are the certificate's row (section C, as ordered) and the re-opened held-runs row, both pointing at `embed/joint-lift`.
3. **Held, re-taken.** Head: `PositiveArea` on both faces at 6 and 10 periods. Under a5 and a7: `TouchingBoundary` on the second face at both. The row asserts the twin's readings first. Mutants over 65 rows, all green with none:
   - a5 (`coordinate_line` answers `None` for every harmonic): red on the chart_region row, the pole-slit row, the topo meet row, the sweep meet row, and main's `a_harmonic_holds_a_coordinate_line_only_by_structure`.
   - a7 (`pcurve_entry`'s harmonic arm off): red on the chart_region row and the pole-slit row.
   - x4 (`joint_point` returns the entering value at a corner): red on both topo meet rows, the pole-slit row and the sweep meet row.
4. **Held except m1.** The vertex measurement states its probe, population and both extremes, and says why it has no guard. The `SKIPPED` arm is gone and a pose that does not build panics; the row is green here at 1e-12. Corrected as asked: two-definitions ~51, the unit's row, PCERT (now names `corner`, `joint_point`, `exit_point` and `pcurve_entry`), SCALAR's dual sentence. Sweep's reds are named in the body at three ε.
5. Nothing of my delta report that belongs to this part is open: the quiet skip, the stale sentences and the unnamed reds are closed; the centre's items are written into the certificate's row, all eight as I raised them.

## Executed against read
Executed: one gate-profile build of the head with three switched mutants (`origin/embed/joint-lift-review-a83f5a-corner`, `fb13dbf908`, `REVIEW_MUTANT=a5|a7|x4`); the 65-row filter under each; a pole-slit probe under each; the topo fast set on head (4757 green, plus the one row my filter drops); the two new topo rows alone (≤ 0.01 s); the sweep row at 1e-12 (0.50 s, slow set). Read only: the hosted lint log, the rows, the PR body, the split brief. Not run: a main build, the tour, the sweep suite's reds, the vertex probe itself.
Wall-clock: 14 minutes (21:16 to 21:30 UTC). Tokens: not shown by my harness.
