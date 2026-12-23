# Delta read of PR 9825's fix pass

Frozen head `5242103978`, read against `9752c4817d`, the head of
`report.md`. The commits read are `b906976722` and `40e83e3c57`. The two
merges of main were checked only where they touch the PR's files: they change
`revalue_corpus.rs`'s boss pins (a renamed predicate) and nothing else there.
The PR thread holds no comments.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. The level walk is sound and does what it was written to do. Three
stated facts are false: one in the function's doc, one in a re-pin and one in
a filed item. None of them makes an answer wrong. The first report's M1, m1,
m3 and m4 are closed, and so is m2 for the reading itself.

## Findings

### MINOR

**d1. A run in the gap quotes a different diagnosis from each end.**
DEMONSTRATED. Confidence: sure. `carrier_distance.rs:507-508` says a run
"reads alike from either end", and `:519-520` says the diagnosis quoted is the
gap middle "nearest the run's middle". Neither holds for the diagnosis.

- **Ties.** Two pieces the same distance either side of the middle tie, and
  the earlier one wins (`off_centre < o`). Turn the carrier round and the
  other one is earlier.
- **Position.** `off_centre` is worked out from a piece's index among the
  pieces still open on its level, not from where it lies in the run. By
  inspection, once a level has lost pieces the one picked need not be the
  nearest at all.

The variant (`On`, `Off`, `Uncertified`) matched from both ends in every run.
Among runs that quote a gap diagnosis from both ends, the quoted margin
differs by more than 0.01ε in:

| ε | differ | of | share |
|---|---|---|---|
| 1e-6 | 20,659 | 139,996 | 15% |
| 1e-9 | 16,247 | 143,176 | 11% |
| 1e-12 | 16,212 | 142,362 | 11% |

In the row under "Row to lift" the sign flips too: −6.128ε one way, +6.119ε
the other. This changes what a refusal reports, not whether it refuses. No row
sees it: making ties go to the later piece, or ignoring position altogether,
leaves all 26 rows of the three end-rule modules green.

**d2. This PR did not take 2 decisions off `cut_cylinder`.** DEMONSTRATED.
Confidence: sure. The row's doc (`revalue_corpus.rs`,
`revalue_cut_cylinder`) says that "the end rule reading a run's span end first
(PR 9825) took 2 `curve_face_end_run_at` off", and the body builds
2571 + 296 + 216 + 12 − 2 = 3093 on it. I built this head with main's
`carrier_distance.rs` (from the merge base `6fbcbd9eca`) in place of the PR's
and ran the row's own census:

```
REVALUE_DOC=cut_cylinder REVALUE_SEEN=1 revalue_census
PR's function:    compared 3093, "curve_face_end_run_at": 4
main's function:  compared 3093, "curve_face_end_run_at": 4
```

Reading the ends in ascending order inside the PR's function also gives 3093.
The same switch does move `boss_union` (8687 to 8693), so it takes effect.
The pin is right, and the sum balances only because of a cause that is not
there; the 2 went elsewhere. I did not look for where. The body's account of
the earlier 3081 leans on the same 2.

**d3. Two statements in the PR 9446 item are wrong; its conclusion holds.**
DEMONSTRATED. Confidence: sure. I ran all of the row's cells with its
assertions removed.

- "Every body the row builds (147 of 150 cells)": the row has 528 cells. It
  builds 147 at 1e-6, 147 at 1e-9 and 150 at 1e-12.
- "The poses that went by order at 0.3 and at 1·√escalate now build in all six
  cells": true at 1e-9 and 1e-12. At 1e-6, at 0.3·√escalate, "the rim's vertex
  beyond B's cap" refuses `B ∩ A`, and "the partner's seam" refuses `B ∩ A`
  and `A ∖ B`. In both poses `A ∩ B` builds, so each still answers by operand
  order there.

"Not a wrong answer" stands: all 444 bodies built pass a validity gate and
have the closed-form volume. The untyped fault is confirmed at 1e-6, on "both
caps, 1 zero off", in all three B-first cells.

### NOTE

**d4. The level walk can lose an `Off` the depth walk found, but I found no
real curve that does it.** DEMONSTRATED on a made-up distance function.
Confidence: sure for the reader, likely for the doors. With 63 pieces the walk
reads no finer than 1/64 of the run. A distance of 5ε everywhere, rising past
Kε only near 1/128, reads `Off` depth first (7 pieces) and `Uncertified` by
levels. So claim 1 is false for the function as a function of any distance. On
conics against cylinders, spheres and tori there was no case in 2,739,360
runs, and one is unlikely: the distance along such a curve is too smooth to
rise from the zero to past Kε and return within 1/64 of a run. It would
refuse, not answer wrongly.

**d5. Nothing pins the no-distance arm, and production cannot reach it.** A
mutant that settles a piece whose middle has no distance, which would let a
run read `On` past the hole, passes all 26 rows. `distance` returns `None`
only by surface kind, and `run_reading` answers `Unread` for those first; a
point on a cylinder's axis reads −r with a NaN normal, not `None`. The arm is
right as written. Confidence: sure for the mutant, likely for the reach (the
`run_within` callers that pass their own distance were only read).

**d6. The hosted gate is green on this head because nothing ran.** CI run
51256700257 reports `gate ok: success` with every kernel, app, lint and slow
job skipped, because the PR is a draft. It should not be cited as a pass.
Confidence: sure.

**d7. A few refusals now name the budget where they named a margin.** 35 of
about 1.04 million runs at 1e-12 went from `Uncertified` with a diagnosis to
`Uncertified` with none, the gap middle lying deeper than the levels reach.
About 3,000 to 3,600 per ε went the other way. Harmless. Confidence: sure.

## Claims

1. **Falsified as stated, stands for real conics (executed).** `On`: the two
   walks certify exactly the same runs. A certified run reads its whole tree in
   either order, so both need the tree to fit in 64 pieces; no difference in
   the runs above or in 60,000 made-up distance fields. `Off`: see d4.
2. **Falsified for the diagnosis (d1), stands for the variant (executed).**
3. **Stands (executed and by argument).** One `Budget` is made per run and
   passed to every level. A level is read only when the budget holds it and no
   visit halves, so `Exhausted` cannot come back whatever the scalar. Runs of
   zero length, with NaN or infinite ends, and with a NaN distance reached no
   panic. `Interval` was run too.
4. **Stands (executed).** A run with such a middle can now read `Off` where it
   refused, and spends up to 63 pieces instead of stopping. It never reads
   `On`: the noted middle's piece never settles. In production it changes
   nothing (d5).
5. **Stands (read only).** The continuity argument is right: distance is
   continuous along the carrier and a root starts within the zero, so any run
   that reaches a point past Kε passes through the gap. The old sentence could
   only have meant runs with no such point. One gap between text and code is
   older than this PR and disclosed: an uncertified run with an *end* in the
   gap is folded to "not joined" and does not escalate as the sentence says.
6. **Falsified for `cut_cylinder` (d2); the others stand (executed).** The s2
   tail is green with its data-independence asserts intact, and "two ulps" is
   right.
7. **Falsified in detail for the PR 9446 item (d3), conclusion stands
   (executed).** The PR 9017 item now says what I measured. The PR 8333 and
   9529 items changed only in priority and cost; I did not test those. I count
   four filed or edited items, not five.
8. **Stands, with one repeat.** S2, S4, S5, S6 and S7 are done. d1 is a new
   instance of what m2 was: a sentence about direction that is wider than what
   the code does.

## Row to lift

For `slack_end_rows.rs`. Compiled and run on this head, where it is RED: left
margin −6.127862661742256e-9, right 6.118641815433534e-9. It compares
diagnoses exactly, so a fix may leave a rounding-level difference and need a
tolerance.

```rust
/// **A run in the gap quotes one diagnosis from either end.** A near
/// cross section of the unit wall, ε 1e-9, its reading uncertified: the
/// widest level that has a gap middle has one on each side of the run's
/// middle, 6.13ε inside and 6.12ε outside.
#[test]
fn a_run_in_the_gap_quotes_one_diagnosis_from_either_end() {
    use super::carrier_distance::{RunReading, run_reading};
    let band = band();
    let surface = wall(1.0);
    let ellipse = |turn: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(1.488_116_873_845_812e-10, 6.128_277_801_004_453e-9, 0.0),
                Vec3::new(-2.941_062_142_185_431_4e-5, 0.0, 0.999_999_999_567_507_7) * turn,
                Vec3::new(
                    0.962_656_913_760_090_5,
                    -0.270_724_335_050_082_53,
                    2.831_233_806_197_354_6e-5,
                ),
            ),
            geom_core::Size::fixture(1.000_000_000_150_810_7),
            geom_core::Size::fixture(0.999_999_999_980_479_2),
        ))
    };
    let (a, b) = (3.471_459_888_656_629, 9.629_384_213_668_585);
    let there = run_reading(&surface, &ellipse(1.0), (a, b), band);
    let back = run_reading(&surface, &ellipse(-1.0), (-a, -b), band);
    assert!(
        matches!(there, RunReading::Uncertified(Some(_))),
        "{there:?}"
    );
    assert_eq!(there, back, "the same run, its carrier turned");
}
```

## Style

Read against the style page as it stands on main today. Exercised: Q1 to Q8;
for Q8 I read the function with its callers, its enum, and the end-rule rows.
**Start with s1 and s2.**

- **s1 (Q5).** `carrier_distance.rs:507-508` and `:519-520`: "alike from either
  end" and "nearest the run's middle" are claims about positions, made by code
  that holds only indices. The comment at `:570` calls it "twice a piece's
  distance from the level's middle", which is a third quantity.
  Confidence: sure.
- **s2 (Q2, class).** `revalue_corpus.rs`, `revalue_cut_cylinder`: the
  narrated sum is wrong for the second time (n2, then d2), and nothing goes red
  when it is. The other re-pin narratives in that file are the same shape, and
  I would look there first. Confidence: sure.
- **s3 (Q4).** `carrier_distance.rs:163-166`, `END_RUN_BUDGET`: its doc says
  `Uncertified` with no diagnosis means "every point read within the band's
  zero". The enum now lists a point with no distance under the same `None`. The
  two docs describe one value differently, and this pass rewrote one of them.
  Confidence: sure.
- **s4 (Q7).** `run_within_reading` is now a loop holding a walk holding a
  closure that mutates four captured locals. `bisect_within` is used only to
  visit a list and count, since no visit halves any more, and the
  `unreachable!` exists only because of that. A plain loop over the level would
  say the same. Confidence: unsure, taste.
- **s5 (Q2).** "The order is a cost, not an answer" is now written both at the
  caller (`cross.rs`) and in the callee. Two copies of one rule in step by
  hand. Confidence: likely.
- **s6 (Q3).** `a_run_whose_middle_is_in_the_gap_is_uncertified` pins the
  diagnosis on the one level that cannot tie, the first. That is why d1 passes.
  Confidence: sure.

Rubric: idiom and structure 4; test quality 4 (the new pins kill the mutants
they name, and miss ties); doc and comment honesty 3 (the budget limits are now
stated plainly; d1, d2 and d3 are false).

## What was executed

- Reader, level walk against the depth walk of `9752c4817d`: 2,739,360 conic
  runs at three ε. None went from `Off` to anything else; 55,466 went from
  `Uncertified` with a gap diagnosis to `Off`; `On` identical.
- `cross` door, both walks, at three ε: no arc's answer changed. Six refusals at
  1e-6 moved their diagnosis.
- Bodies: dome, hemisphere, torus at 45° and tilted tube, 240 operations each at
  three ε, both walks: no difference in what builds and no volume moved. The
  near-Villarceau rod was not run again.
- PR 9446's row: 528 cells at three ε (d3).
- Seven switches on the function over 26 rows. Killed: depth-first order (1
  row), last level's diagnosis (1), stop at the first gap (3, as the body says).
  Survived: ends in ascending order (a cost), the two tie rules (d1), settling a
  no-distance middle (d5). An eighth, settling it while still noting it, also
  survives.
- `curve_face`: 448 passed, 2 ignored at 1e-9 and 1e-12; 447 passed, 1 failed at
  1e-6, the slow-set `no_certified_miss_on_a_graze` that is already filed.
- Three ε each, all green: `torus_ring_rows` 5 of 5, `d9_mesh_goldens` 2 of 2,
  the revalue rows 12 passed and 1 ignored, the closed rim row. The torus counts
  also hold under the depth walk.
- `review_s2_probe` with `--features probe`: 1 of 1 at the default ε.

These ran on this head plus test-only probes and switches that are off by
default. Not run: the pristine tree by itself, any whole suite, clippy, the
gate scripts, the slow sets.
