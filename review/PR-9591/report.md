# Review of PR 9591: a conic's walk against a torus, a sphere or a wall reads its distance from the surface

Frozen head reviewed: `1700ec43fb8cee87ea5ee5ab5966380b8a5ad12b` (branch `oneround/conic-distance-walk`).
Merge base used for base-versus-head: `59a501229659d15ad47c665ff9929cb8dda42206`.
Nothing later than the frozen head was read.

Isolation: I read no other review of this PR, no review branch, no scratch
file or report of another reviewer, and none of PR 9591's comments. Nothing
was glimpsed.

## VERDICT

**NOT-MERGEABLE-AS-IS**, on one finding (F1). The walk itself held up
under everything I ran at it: 18,774 whole-turn rows and 14,082 sub-arc
rows judged against the exact oracle with no wrong certified answer inside
the 1 km box, no count that main certified changed, and both bounds on the
fourth derivative holding over ~24,000 cells and 154,000 sampled angles. If
F1 is ruled to be what the end rule means, the verdict is
APPROVE-WITH-FIXES on F2–F6.

## Findings

Confidence is one of sure / likely / unsure on every finding.

### MAJOR

**F1. A restated slack-end row pins a newly certified answer that drops the
meeting at an arc's start lying 4.5e-13 m from the torus.**
`crates/geom-brep/src/curve_face/slack_end_rows.rs`,
`a_root_beside_the_start_meets_there_only_by_its_run` (l. 211), with
`curve_pair::Span::place_root` and `curve_face::carrier_distance::run_on`.
On the near-Villarceau ellipse of R 100 / r 0.01 at ε = 1e-9, an arc that
starts 3.16e-4 m past the quarter-turn crossing is answered with one
meeting (the far crossing, `Inside`) and none at the start, although the
exact distance at the start is −4.47e-13 m and the whole run from the
crossing to the start stays within that (the carrier lies inside the zero
band for about 0.7 m either side of the crossing). Main refuses all seven
stand-offs I tried; the head answers all seven, and from 3.16e-4 m up the
answer has no meeting where the arc begins on the surface. The cause is not
in the walk: `run_on` returning `false` means "not certified on" (its
second-order bound stops certifying between 2.9e-4 and 3.16e-4 m, about
√(1e-7)), and `place_root` reads that as "not joined", so the located root
is dropped as past the start. The row's doc calls this what "C5's end rule
owes", and asserts `at_start.len() == usize::from(joined)`, so the gate now
holds the omission in place. Before this PR the slack meter's refusal hid
it; the PR turns a refusal into a certified answer that is short a meeting
whose point is 2,000 times inside the zero band.
Confidence: **sure** of the behaviour (demonstrated below); **likely** that
it is a defect rather than the rule's intent — the approved text says a
meeting at an end is owed by a run, and I read "the run is on the surface"
as a fact about the geometry, not about whether one bound certified it. If
the orchestrator's reading is the other one, this is a MINOR about the
row's doc (it should say the start is on the surface and no meeting is
reported).
**DEMONSTRATED.** Probe in Appendix A, appended to `slack_end_rows.rs`'s
module; `cargo nextest run -p geom-brep zz_c7 --no-capture`:

```
HEAD (1700ec43f)
C7 past 1e-4: δ(start) = -1.4143148830989856e-13 (ε 1e-9, Kε 1e-8), most |δ| on the run 1.4143148830989856e-13; meetings 2 (at start ['1']), refused false
C7 past 2.5e-4: δ(start) = -3.535792509787833e-13 (ε 1e-9, Kε 1e-8), most |δ| on the run 3.535792509787833e-13; meetings 2 (at start ['1']), refused false
C7 past 2.9e-4: δ(start) = -4.101520951675567e-13 (ε 1e-9, Kε 1e-8), most |δ| on the run 4.101520951675567e-13; meetings 2 (at start ['1']), refused false
C7 past 3.16e-4: δ(start) = -4.4692446814882123e-13 (ε 1e-9, Kε 1e-8), most |δ| on the run 4.4692446814882123e-13; meetings 1 (at start ['0']), refused false
C7 past 5e-4: δ(start) = -7.071602694425557e-13 (ε 1e-9, Kε 1e-8), most |δ| on the run 7.071602694425557e-13; meetings 1 (at start ['0']), refused false
C7 past 1e-3: δ(start) = -1.4143276087434884e-12 (ε 1e-9, Kε 1e-8), most |δ| on the run 1.4143276087434884e-12; meetings 1 (at start ['0']), refused false
C7 past 3e-3: δ(start) = -4.243067662456114e-12 (ε 1e-9, Kε 1e-8), most |δ| on the run 4.243067662456114e-12; meetings 1 (at start ['0']), refused false

BASE (59a501229), same probe with the oracle's distance stubbed (main has no `Truth::distance_at`):
refused true at every one of the seven stand-offs.
```

### MINOR

**F2. Bisecting on δ instead of the residual (C5) is noticed by no test in
`geom-brep`, and its only pin ran nowhere in the hosted run.**
`crates/geom-brep/src/conic_distance.rs`, `walk` (l. 495, the `&residual`
argument). Mutant M6 hands `certified_subdivision_past` the closure
`|t| distance.value(t)` in place of `residual`: all 240 door rows of
`geom-brep` stay green. Two rows of `crates/sweep/tests/germ_circle_torus.rs`
turn red (`a_small_tilted_seam_crosses_the_wall_on_the_quartic_arm`,
`a_seam_whose_antipode_sits_beside_an_off_arc_root_still_pierces`), but the
hosted `test (kernel)` job ran `-p geom-brep -p test-utils -p gate-features`
only. The PR's claim that the store "reads a bracket with the residual
again, so the walk bisects on it" is therefore unpinned where the gate
looks. A `geom-brep` row that reads a stored bracket's two ends with
`implicit_residual` and asserts opposite signs would pin it. Confidence:
**sure**.

**F3. The pin on the sixteen-value sum (C3) does not hold its own
threshold away from its four poses.**
`crates/geom-brep/src/conic_distance.rs`,
`the_sixteen_value_sum_fits_under_the_admission_floor` (l. 875). The row
pins four poses as the worst and asserts the sum's error moves the
clearance by under 1e-2 of the admission floor. In the row's own measure
(`error·w⁴/24 / min ceiling`, w = π/16, floor 32·u·2√3·1000) I find in-box
poses over that threshold among 672: a nearly-round ellipse grazing the
outer equator of R 1 / r 0.25 with semi-axes 100 m (1.58e-2 and 1.61e-2 of
the floor), the same on R 0.05 / r 0.01 (1.44e-2, 1.59e-2), and a random
conic against R 0.05 / r 0.01 centred at (800, −600, 450) (2.78e-2). All
are still under the floor itself, the worst relative error of the sum is
2.4e-5 and the worst read-below is 4.9e-9 relative, so I do not claim the
sum is unsound — an f64 sum with unaccounted rounding is what the approved
text allows a walk to be told. The finding is that the row's doc and the
PR body's "≤ 3.8e-4" present measured poses as the worst when they are
not. Probe in Appendix B. Confidence: **sure** of the numbers, **likely**
that the row should either widen its poses or state a looser figure.

**F4. "0 of main's answers refused" does not hold outside the PR's
batteries: 18 whole-turn rows (and 3 sub-arcs) main answers MISS are now
refused `Tangency`.** `crates/geom-brep/src/curve_face/conic_quadric.rs`
(the sphere / wall walk through `conic_distance::walk`). All are ellipses
grazing a sphere or wall at ε = 1e-8 with a nominal stand-off of exactly
Kε = 1e-7; the trace shows the walk's `least` at 1.0000e-7, so the head is
refusing on the band's own boundary, at rounding level, where main's
charged form came down on the answered side. That is a sound refusal and I
would not hold the PR for it, but the PR body's count is a claim about its
own batteries and should say so. Rows: battery indices in Appendix D
(`Q[..] S|W graze-ell s=1e-7 a=0.3`, ε 1e-8). Confidence: **sure**.

**F5. What the unit row says goes is partly still there, undisclosed
(C9; SILENT).**
- `crates/geom-brep/src/implicit.rs`: `conic_torus_implicit` (l. 1108) has
  no caller at all; `conic_torus_jet` (l. 1143), `conic_torus_residual`
  (l. 1082), `conic_torus_split`, `TorusDegreeTwo::degree_two`,
  `f_per_metre_surface` and `ring_floor` (l. 1054) are `pub` with test-only
  or no production callers. The unit row's "What goes" names the charged
  torus forms; the PR body does not say they are kept.
- `crates/geom-brep/src/conic_distance.rs`, `ConicDistance::fourth` (l. 304)
  and `jet`: the torus arm (δ's own Faà di Bruno on a torus) is reached by
  tests only, since production steps the quartic on a torus.
- `crates/geom-brep/tests/recourse_roster.rs` ll. 234 and 253 still declare
  `NameCarrier::Const("ROOT_SLACK")` and `"TORUS_ROOT_SLACK"`, whose consts
  this PR deletes; the PR removed `STORED_SIGN` from the same roster but
  not these.
- `crates/geom-brep/src/curve_face/window_rows.rs` l. 511 still builds a
  `RootSlack` refusal with row `"conic_quadric_sub_root_slack"`, a row no
  door can now name.
- `crates/geom-brep/src/curve_face/conic_quadric.rs` l. 442: `quadric_ladder`
  keeps an unused `_span` parameter.
Confidence: **sure** for each by grep; **likely** that the unit row meant
them to go.

**F6. Module docs still describe the method this PR removes (doc
honesty).** `crates/geom-brep/src/curve_face/circle_torus.rs` ll. 14–97
and l. 551 (root slack, `conic_torus_jet`, the ladder); `torus_method`'s
doc (l. 229) still says "the half-angle walk on the residual's harmonics";
`ellipse_torus.rs` ll. 24–39; `conic_quadric.rs` ll. 77–79, 166, 344;
`docs/predicate-dimension-audit.md` ll. 614, 617 still list
`*_sub_root_slack`; the `work/hone` note cites the deleted
`circle_torus::circle_walk`. A reader of these files at the head is told
the walk charges its jet and meters a root's slack. Confidence: **sure**.

**F7. `RootFault::UnchargedJet` has no row, and is a runtime check where
the types could say it (C8).** `crates/geom-brep/src/half_angle.rs` l. 909;
`crates/geom-brep/src/roots.rs` l. 265. Only `conic_distance::walk` builds
`LocalJet::Read`, always with no slack and no touch, so the fault is
unreachable from production (read only). It is reachable by handing
`certified_subdivision` / `certified_subdivision_touching` a `Read` jet; no
test does so, so deleting the check turns nothing red. Either pin it with
one row or make the slack-taking entry points accept only a charged jet.
Confidence: **sure** that it is unpinned (grep), **likely** on the remedy.

**F8. No door row notices an understated fourth-derivative bound.**
Mutants M1 (torus sum halved), M3 (sphere/wall bound halved) and M10
(sphere/wall bound ×0.1) are each killed by exactly one unit row in
`conic_distance::tests` and by no row through a door; M11 (torus sum zero)
needs the bound to vanish before five door rows notice. The unit rows are
good ones, so the bound is pinned, but nothing shows a door answer depends
on it. Confidence: **sure** of the counts.

**F9. Weakened or near-vacuous rows.**
`crates/geom-brep/src/curve_face/circle_torus.rs`,
`a_graze_in_a_far_frame_is_answered_truly_or_not_at_all` (l. 1659) now
asserts `answered >= 12` and pins no refusal;
`conic_quadric/in_band_sweep.rs`, `certified_near_gap` (l. 650) checks a
root with the same f64 `hypot` the door read and accepts any typed
refusal; `conic_oracle::settled` drops a door's root that lies off the arc
before counting, so with both sets empty it passes vacuously (it should
fail a certified root it cannot place). Confidence: **likely**.

### NOTE

**F10. Two certified roots stand 1.26e-12 m and one 1.32e-12 m off the
surface at ε = 1e-12, outside the 1 km box.** Wall r = 300 against a
grazing circle of radius 9,000 m (battery rows 17162, 17981; sub-arc
17216/0). Main refuses these by its slack meter. Out of the box the
kernel claims, so not a defect of the unit, and under DL5.2 a root's
position is not claimed; recorded because it is the one place the removed
meter was doing something visible. Confidence: **sure**.

**F11. The torus step jet divides by ρ and by g with no guard.**
`conic_distance.rs`, `step_jet` (l. 372). On the axis or the core circle
that is a NaN, and near the axis F″ and F‴ are ill-conditioned. My battery's
through-axis and through-core families (offsets 0 to 1e-3) were all
answered correctly or refused, so this is BY-INSPECTION only. Confidence:
**unsure** whether a reachable pose reads a NaN into a decision.

**F12. A stored root's parameter differs by 1.4e-8 rad (about 1.4e-6 m,
1,400 ε) between two arcs of one carrier** (the far crossing in the F1
probe). DL5.2 does not claim position, so this is as designed; a caller
comparing roots across arcs by parameter would be surprised. Confidence:
**sure**.

**F13. `steps_the_quartic()` is a kind match spelled as an `Option`** to
keep the `cover-kind-match` gate's count where the base has it
(`conic_distance.rs` l. 162). Disclosed in the PR body with a filed work
item, so reported, not silent. Confidence: **sure**.

**F14. Small structure.** `conic_distance::Surface` (l. 141) is a second
enum beside `geom::Surface` with two construction spellings (`Surface::of`
in `conic_quadric`, hand-built `Surface::Torus(line, R, r)` in
`torus_walk`); `torus_walk` lives in `ellipse_torus.rs` and serves circles
too; `step_value` (l. 398) and `step_jet(..)[0]`, and `value` and
`jet(..)[0]`, are two spellings of one function each; a `hypot` closure is
defined twice; on a sphere or wall `Local.fourth` is filled with
`distance.slope_hi()`, a value of another unit that nothing reads when
`per_cell` is set. Confidence: **sure**.

## Per-claim status

| Claim | Status | Basis |
|---|---|---|
| C1 the walk is sound | **stands (executed)** | 18,774 whole-turn + 14,082 sub-arc rows against the exact oracle: 0 wrong certified answers in the box, all 6,291 + 5,494 MISS sound; 3 out-of-box roots just past ε (F10) |
| C2 fourth-derivative bounds | **stands (executed)** | sphere/wall: 23,962 random cells, worst true/bound 0.99817; torus: 600 conics × 257 angles, worst 0.9999993, harmonics past the door's degree ≤ 9.3e-10 of the sum; formulas re-derived by hand |
| C3 the f64 sixteen-value sum | **stands with F3 (executed)** | under the floor on 672 poses; the pin's "worst" poses are not the worst (up to 2.78e-2 of floor vs the row's 1e-2) |
| C4 clear / monotone decisions | **stands (executed)** | read; mutants M4, M5, M7a, M7b, M9 all red (12, 51, 10, 6, 4 rows) |
| C5 signs and bisection on the residual | **stands (executed), unpinned in the gate (F2)** | read; M6 survives geom-brep, red only in sweep |
| C6 no decision of main's moves the wrong way | **stands in direction, literal count falsified (F4)** | 7,067 CERT→CERT with 0 count changes; 0 CERT→MISS, 0 MISS→CERT whole-turn; 18 MISS→refused at the band's edge; oracle read as code (`conic_oracle/exact.rs`), sign-change cross-check 0 undercounts |
| C7 slack-end rows | **falsified (F1)** | probe, base vs head |
| C8 `LocalJet` | **stands (read only)**, F7 | one constructor of `Read`, no slack, no touch; `curve_pair/pose.rs` change neutral by construction |
| C9 what went is fully replaced | **partly falsified (F5, F6)** | `circle_walk`, `torus_walk_metered`, `LADDER_ROOT_SLACK` gone; charged forms, roster names, docs left |
| C10 standing rules | **stands (read only)** | no diff under `crates/geom` or `crates/geom-core`; one disclosed gate-shaped spelling (F13) |
| C11 five mutants of my own | **done (executed)** | twelve; table below |
| C12 the hosted run, and what it skipped | **stands (executed)**, with F2 | steps read from the run's records; sweep and the slow door rows run locally |

## Spec deviations

- **SILENT**: the charged torus forms and `conic_torus_implicit` kept
  (F5); the two roster names and the window row naming a slack row no door
  names (F5); the stale module docs (F6).
- **SILENT**: the restated slack-end row changes what an arc starting on
  the surface is owed and the PR body presents it as the end rule's
  existing meaning (F1).
- **Reported by the PR**: `steps_the_quartic` (F13); the weakened far-frame
  row's count; the refusal-to-answer moves.
- Against the approved text (PR 9001's README diff and its body's section
  2) I found no deviation in the walk itself: the step is the quartic on a
  torus and δ on a sphere or wall, the jet is read not charged, a root is
  admitted on its monotone piece, and no site holds a rounding bound.

## Style

Questions of `docs/prompts/reviewer-style-lane.md` exercised: **Q1**
(duplication: F14's double spellings, the parallel `Surface` enum), **Q2**
(dead code and leftovers: F5), **Q3** (names and where things live:
`torus_walk` in `ellipse_torus.rs`, F14), **Q4** (types over runtime
checks: F7, F13), **Q5** (comments and docs true at the head: F6, F1's row
doc, F3's row doc), **Q6** (test quality and vacuity: F2, F8, F9), **Q7**
(parameters and signatures: the unused `_span`, the placeholder
`Local.fourth`), **Q8** (disclosure in the PR body: F4, F5). Not
exercised beyond reading: formatting and lint, which the hosted `lint` job
ran green.

Long tail, each **sure** unless marked:
- `conic_distance.rs` `walk`: `fourth: distance.slope_hi()` in the
  sphere/wall arm reads as a bug to the next reader; a named
  `unused_when_per_cell` or an enum arm would say it.
- `conic_distance.rs`: `steps_the_quartic` returning `(T, T)` unnamed
  radii; `step_per_metre` then takes `(big, r)` as a tuple.
- `circle_torus.rs` `torus_method`: the circle and ellipse arms differ in
  two literals only (`(2, &CIRCLE_TORUS_ROWS)` / `(4, &TORUS_ROWS)`).
- `half_angle.rs`: `Local` now carries `per_cell` and `per_metre` as two
  `Option`s of which exactly one is set by each caller (likely an enum).
- `slack_end_rows.rs`: the row computes `joined` with the same `run_on`
  the door uses and then asserts the door agrees with it, which tests the
  wiring and not the outcome (likely).
- `conic_oracle::settled` pairs roots in sorted order without checking the
  pairing is the nearest one (unsure it can matter at these separations).

## Rubric

- **Idiom and structure: 4.** One small module with the mathematics in one
  place and two honest bounds; marked down for the parallel `Surface`
  enum, the two-`Option` `Local`, and the leftovers of F5.
- **Test quality: 3.** The unit rows on the bounds are sharp (each of M1,
  M3, M10 dies on one), and the in-band sweeps are real; marked down for
  F1's row pinning an omission, F2's survivor, F3's pin and F9's weakened
  rows.
- **Doc and comment honesty: 2.** The new module's docs are accurate and
  the PR body discloses most of what it should; three door modules still
  describe the removed method (F6), and two row docs state as settled what
  my probes contradict (F1, F3).

## What was executed, and what was only read

Executed (own target directory, base in a second worktree at the merge
base):
- **Whole-turn battery**, 18,774 rows, arcs (−π, π), ε ∈ {1e-8, 1e-9,
  1e-12}, K = 10; tori R/r ∈ {1/0.25, 1/0.9, 100/0.01, 100/99.9,
  300/299.99, 10/9.9999, 5/0.25, 300/30} at the origin and at
  (−150, 80, 40); spheres and walls r ∈ {1, 0.01, 300}. Generator in
  Appendix D.
  - base: CERT 7,067 · MISS 6,155 · ON 78 · refused 5,474; 0 wrong.
  - head: CERT 8,859 · MISS 6,291 · ON 78 · refused 3,546; 2 CERT out of
    the box just past ε (F10), all MISS sound by the exact depth.
  - transitions: CERT→CERT 7,067 (0 count changes) · MISS→MISS 6,137 ·
    refused→CERT 1,792 · refused→MISS 154 · MISS→refused 18 (F4) ·
    1,860 `KernelLimit` on R = 300 tori in both trees.
- **Sub-arc battery**, 14,082 arcs (every fourth row, three random arcs of
  0.2 to 5 rad each): head CERT 7,318 ok + 1 out-of-box (F10) · MISS 5,494
  ok · ON 63 · refused 1,206; base CERT 5,842 ok · MISS 5,857 ok · ON 63 ·
  refused 2,320; MISS→refused 3 (F4's family). The test doors report the
  whole carrier's roots where no refused window meets the arc, so a base
  MISS beside a head CERT here is main's off-arc refusal, not a
  disagreement; the judge counts roots on the arc only.
- **C2 probes** (Appendix C), **C3 probe** (Appendix B), **C7 probe**
  (Appendix A) on head; C7 also on base.
- **Mutants**, each against 240 door rows of `geom-brep` including the
  slow set (filter and runner in Appendix E; unmutated 240/240):

  | Mutant | Red |
  |---|---|
  | M1 torus `step_fourth` halved | 1 (the unit pin only) |
  | M2 top harmonic dropped | 3 |
  | M3 sphere/wall `fourth` halved | 1 (unit row only) |
  | M4 `step_per_metre` upper bounds flipped to lower | 12 |
  | M5 monotone reads `most_slope` | 51 |
  | M6 bisect on δ, not the residual | **0** in geom-brep; 2 of 11 in sweep `germ_circle_torus` |
  | M7a value-alone rule ignores the slope | 10 |
  | M7b spine check at the middle only | 6 |
  | M8 circle degree 1 | 4 |
  | M9 `clear` drops the fourth-derivative term | 4 |
  | M10 sphere/wall `fourth` × 0.1 | 1 (unit row only) |
  | M11 torus `step_fourth` zero | 5 |

- **What the hosted gate skipped, run locally on head**: sweep
  `germ_circle_torus` 11/11; `geom-brep` door set with the slow rows
  240/240; a full debug `geom-brep` run stopped at 1,972 passed, 0 failed
  (not finished); a wider sweep run (668 tests matching
  `germ_|torus|conic|ellipse|villarceau|ring`, slow set included) stopped
  at 68 passed, 0 failed (not finished: single tests run past six
  minutes). Demos, the interval pass, the python suite, tools, the viewer
  and step export were skipped by the hosted run and **not** run by me; no
  item whose public signature changed is used outside `geom-brep` (grep).
- **Hosted run on the frozen head**, read from the check runs: `gate ok`,
  `test (kernel)` (3,005 passed, 817 skipped; `geom-brep`, `test-utils`,
  `gate-features` only; ε 1e-6 and 1e-12 passes of 2,885 each),
  `slow set` (139 tests), `lint`, `mesh budget meter`, `closure tests`
  green; nine jobs skipped.

Read only: `conic_distance.rs` in full; the `half_angle.rs`, `piece.rs`,
`roots.rs`, `curve_pair/pose.rs`, `circle_torus.rs`, `ellipse_torus.rs`,
`conic_quadric.rs` diffs with their callers; `conic_oracle.rs` and
`conic_oracle/exact.rs`; the row diffs; the work-file diffs; C8 and C10 as
marked above.

Local note: `geom-core`'s
`enclosure_mints::every_variant_of_held_is_a_named_mint` is red on main
and is not this PR's.

## Appendix A: the C7 probe (F1)

Appended inside `crates/geom-brep/src/curve_face/slack_end_rows.rs`; it uses the module's own `torus`, `near_villarceau_ellipse`, `truth`, `arc_beside`, `read`.

```rust
/// Reviewer probe (C7): the exact distance at the start and along the run
/// from the root to it, at both stand-offs.
#[test]
fn zz_c7_start_distance() {
    let surface = torus(100.0, 0.01);
    let carrier = near_villarceau_ellipse(100.0, 0.01);
    let exact = truth(&carrier, &surface);
    let root = exact
        .roots
        .iter()
        .copied()
        .find(|t| (t - core::f64::consts::FRAC_PI_4).abs() < 1e-3)
        .unwrap();
    for past in [1e-4, 2.5e-4, 2.9e-4, 3.16e-4, 5e-4, 1e-3, 3e-3] {
        let params = arc_beside(&carrier, root, SpanEnd::Start, past);
        let at_start = exact.distance_at(params.0);
        let run_most = (0..=64)
            .map(|k| exact.distance_at(root + (params.0 - root) * f64::from(k) / 64.0).abs())
            .fold(0.0, f64::max);
        let (meetings, refused) = read(&carrier, &surface, params);
        let at: Vec<_> = meetings
            .iter()
            .filter(|m| m.on_span.end() == Some(SpanEnd::Start))
            .count()
            .to_string()
            .chars()
            .collect();
        eprintln!(
            "C7 past {past:e}: δ(start) = {at_start:e} (ε 1e-9, Kε 1e-8), most |δ| on the run {run_most:e}; meetings {} (at start {:?}), refused {refused}",
            meetings.len(),
            at
        );
    }
}
```

## Appendix B: the C3 probe (F3)

Appended inside `conic_distance.rs`'s `tests` module, after Appendix C's helpers (`Lcg`, `rand_conic`). Run with `--no-capture`; lines starting `OVER` are in-box poses past the pin's threshold.

```rust
    #[test]
    fn zz_c3_sum_on_other_poses() {
        use crate::curve_face::conic_oracle::exact::truth;
        let geom_torus = |o: [f64; 3], big: f64, r: f64| geom::Surface::Torus {
            frame: geom::Frame::new(Point3::from_array(o), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
        };
        let u = f64::EPSILON / 2.0;
        let floor = 32.0 * u * 2.0 * 3f64.sqrt() * 1000.0;
        let w = core::f64::consts::PI / 16.0;
        let mut rng = Lcg(4242);
        let mut worst = (0.0_f64, String::new());
        let mut worst_below = (0.0_f64, String::new());
        let mut worst_rel = (0.0_f64, String::new());
        let mut poses: Vec<(String, geom::Curve3<f64>, geom::Surface<f64>)> = Vec::new();
        for (o, big, r) in [
            ([0.0; 3], 1.0, 0.25),
            ([800.0, -600.0, 450.0], 1.0, 0.25),
            ([800.0, -600.0, 450.0], 0.05, 0.01),
            ([0.0; 3], 0.05, 0.01),
            ([-150.0, 80.0, 40.0], 100.0, 99.9),
            ([300.0, 300.0, 300.0], 300.0, 299.99),
            ([0.0; 3], 495.0, 494.99),
        ] {
            let at = |x: f64, y: f64, z: f64| [o[0] + x, o[1] + y, o[2] + z];
            for rad in [500.0, 100.0, 10.0, 1e-3] {
                for s in [1e-6, -1e-6] {
                    // A circle grazing the outer equator from outside, in a tilted plane.
                    poses.push((
                        format!("graze-out o={o:?} R={big} r={r} rad={rad} s={s:e}"),
                        circle(at(big + r + rad + s, 0.0, 0.0), [0.0, 1.0, 0.02], rad),
                        geom_torus(o, big, r),
                    ));
                    for eta in [1e-2, 1e-6, 1e-9] {
                        poses.push((
                            format!("graze-out-ell o={o:?} R={big} r={r} rad={rad} s={s:e} eta={eta:e}"),
                            crate::curve_face::conic_oracle::ellipse(
                                at(big + r + rad + s, 0.0, 0.0),
                                [0.0, 1.0, 0.02],
                                [1.0, 0.0, 0.0],
                                rad,
                                rad * (1.0 + eta),
                            ),
                            geom_torus(o, big, r),
                        ));
                        poses.push((
                            format!("wind-ell o={o:?} R={big} r={r} s={s:e} eta={eta:e}"),
                            crate::curve_face::conic_oracle::ellipse(
                                at(big, 0.0, 0.0),
                                [0.0, 1.0, 0.0],
                                [1.0, 0.0, 0.0],
                                (r + s) * (1.0 + eta),
                                r + s,
                            ),
                            geom_torus(o, big, r),
                        ));
                    }
                }
            }
            for k in 0..40u32 {
                poses.push((format!("rand {k} o={o:?} R={big} r={r}"), rand_conic(&mut rng, o, big, k), geom_torus(o, big, r)));
            }
        }
        let count = poses.len();
        for (label, carrier, surface) in poses {
            if !matches!(carrier, geom::Curve3::Circle(_)) && carrier.data().named(geom::CurveDatum::Anchor).is_some() {
                // arc-held: the oracle reads it too
            }
            let conic = carrier.conic().unwrap();
            let d = ConicDistance::new(&conic, Surface::of(&surface).unwrap());
            let degree = if matches!(carrier, geom::Curve3::Circle(_)) { 2 } else { 4 };
            let read = d.step_fourth(degree);
            let exact = truth(&carrier, &surface).step_fourth(degree);
            let error = (read - exact).abs();
            let radii = d.surface.steps_the_quartic().unwrap();
            let ceiling = (0..16)
                .map(|j| d.step_per_metre(radii, w * f64::from(2 * j + 1), w))
                .fold(f64::INFINITY, f64::min);
            let shift = error * w.powi(4) / 24.0 / ceiling;
            let in_box = (0..64).all(|j| {
                let p = conic.point_at(f64::from(j) * 0.1);
                p.x.abs() <= 1000.0 && p.y.abs() <= 1000.0 && p.z.abs() <= 1000.0
            });
            if !in_box {
                continue;
            }
            if shift / floor > 1e-2 {
                eprintln!("OVER {:.3e} of floor: {label}: read {read:e} exact {exact:e} rel {:.2e}", shift / floor, error / exact);
            }
            if shift / floor > worst.0 {
                worst = (shift / floor, format!("{label}: read {read:e} exact {exact:e} shift {shift:e}"));
            }
            if (exact - read) / exact > worst_below.0 {
                worst_below = ((exact - read) / exact, label.clone());
            }
            if error / exact > worst_rel.0 {
                worst_rel = (error / exact, label.clone());
            }
        }
        eprintln!("C3 over {count} poses:\n worst shift/floor {:e} at {}\n worst read-below (rel) {:e} at {}\n worst rel error {:e} at {}", worst.0, worst.1, worst_below.0, worst_below.1, worst_rel.0, worst_rel.1);
    }
```

## Appendix C: the C2 probes

Appended inside `conic_distance.rs`'s `tests` module.

```rust

    // ---- reviewer probes (PR 9591, C2) ----
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            (z >> 11) as f64 / (1u64 << 53) as f64
        }
        fn range(&mut self, a: f64, b: f64) -> f64 {
            a + (b - a) * self.next()
        }
        fn unit(&mut self) -> [f64; 3] {
            loop {
                let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0));
                if v.norm() > 0.2 && v.norm() < 1.0 {
                    return v.normalize().to_array();
                }
            }
        }
    }

    fn rand_conic(rng: &mut Lcg, o: [f64; 3], scale: f64, k: u32) -> geom::Curve3<f64> {
        let near = 10f64.powf(rng.range(-9.0, 0.5));
        let c = match k % 4 {
            // Passing near the anchor / the axis.
            0 => [o[0] + scale * near, o[1], o[2] + rng.range(-1.0, 1.0) * scale],
            _ => [
                o[0] + rng.range(-2.0, 2.0) * scale,
                o[1] + rng.range(-2.0, 2.0) * scale,
                o[2] + rng.range(-1.0, 1.0) * scale,
            ],
        };
        let n = if k % 4 == 0 { [0.0, 1.0, rng.range(-0.3, 0.3)] } else { rng.unit() };
        let a = scale * 10f64.powf(rng.range(-1.5, 1.5));
        let u = rng.unit();
        let nn = Vec3::from_array(n).normalize();
        let uu = Vec3::from_array(u);
        let u = if (uu - nn * uu.dot(nn)).norm() < 1e-2 { nn.orthonormal_basis().0.to_array() } else { u };
        match k % 3 {
            0 => {
                let n = Vec3::from_array(n);
                let u = Vec3::from_array(u);
                let u = (u - n.normalize() * u.dot(n.normalize())).normalize();
                geom::Curve3::Circle(geom::Circle::new(
                    geom::Frame::new(Point3::from_array(c), n, u),
                    geom_core::Size::fixture(a),
                ))
            }
            1 => crate::curve_face::conic_oracle::ellipse(c, n, u, a, a * rng.range(0.05, 1.0)),
            _ => {
                let n = Vec3::from_array(n).normalize();
                let u = Vec3::from_array(u);
                let u = (u - n * u.dot(n)).normalize();
                geom::Curve3::ellipse_anchored(
                    Point3::from_array(c),
                    n,
                    u,
                    (geom_core::Size::fixture(a), geom_core::Size::fixture(a * rng.range(0.05, 1.0))),
                )
                .unwrap()
            }
        }
    }

    /// The sphere/wall per-cell bound against the DD series over random and
    /// dyadic cells: the worst ratio of sampled `|δ⁗|` to the bound.
    #[test]
    fn zz_c2_quadric_fourth_bound_random_cells() {
        let mut rng = Lcg(77);
        let (mut worst, mut cells, mut alone) = (0.0_f64, 0u32, 0u32);
        let mut worst_at = String::new();
        for k in 0..600u32 {
            let o = if k % 2 == 0 { [0.1, -0.2, 0.3] } else { [-150.0, 80.0, 40.0] };
            let r = [1.0, 0.01, 300.0][(k % 3) as usize];
            let conic_curve = rand_conic(&mut rng, o, r, k);
            let conic = conic_curve.conic().unwrap();
            let surface = if k % 2 == 0 {
                Surface::Sphere(Point3::from_array(o), r)
            } else {
                Surface::Wall(
                    geom::Line {
                        origin: Point3::from_array(o),
                        dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                    },
                    r,
                )
            };
            let d = ConicDistance::new(&conic, surface);
            for _ in 0..40 {
                let m = rng.range(-3.2, 3.2);
                let w = 10f64.powf(rng.range(-7.0, -0.4));
                let Some(bound) = d.fourth(m, w) else {
                    alone += 1;
                    continue;
                };
                cells += 1;
                let n = 16;
                let most = (0..=n)
                    .map(|i| delta(&d, m - w + 2.0 * w * f64::from(i) / f64::from(n)).derivative(4).abs())
                    .fold(0.0, f64::max);
                let ratio = most / bound;
                if ratio > worst {
                    worst = ratio;
                    worst_at = format!("row {k} m={m} w={w:e} most={most:e} bound={bound:e}");
                }
            }
        }
        eprintln!("C2 quadric: worst ratio {worst} over {cells} cells ({alone} on the value) at {worst_at}");
        assert!(worst <= 1.0, "bound read below the true value: {worst} at {worst_at}");
    }

    /// `F` along `θ₀ + t` as a DD series, for the torus step.
    fn step_series(d: &ConicDistance<'_, f64>, theta: f64) -> S {
        let Surface::Torus(_, big, r) = d.surface else { panic!() };
        let q = offset(d.conic, d.surface.anchor(), theta);
        let a = d.surface.axis().unwrap().get().to_array().map(S::c);
        let z = dot(q, a);
        let x: V = core::array::from_fn(|i| q[i].sub(z.mul(a[i])));
        let p = dot(x, x);
        let s = p.add(z.mul(z));
        let first = s.add(S::c(big * big - r * r));
        first.mul(first).sub(S::c(4.0 * big * big).mul(p))
    }

    /// The torus's `Σ k⁴|Aₖ|` against sampled `|F⁗|`, and the harmonics
    /// above the door's degree against the largest.
    #[test]
    fn zz_c2_torus_step_fourth_bounds_f4() {
        let mut rng = Lcg(99);
        let (mut worst, mut worst_at) = (0.0_f64, String::new());
        let mut worst_high = 0.0_f64;
        let mut worst_jet = 0.0_f64;
        for k in 0..600u32 {
            let o = if k % 2 == 0 { [0.1, -0.2, 0.3] } else { [-150.0, 80.0, 40.0] };
            let (big, r) = [(1.0, 0.25), (1.0, 0.9), (100.0, 0.01), (100.0, 99.9), (10.0, 9.9999)][(k % 5) as usize];
            let curve = rand_conic(&mut rng, o, big, k);
            let conic = curve.conic().unwrap();
            let surface = Surface::Torus(
                geom::Line {
                    origin: Point3::from_array(o),
                    dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                },
                big,
                r,
            );
            let d = ConicDistance::new(&conic, surface);
            let degree = if matches!(curve, geom::Curve3::Circle(_)) { 2 } else { 4 };
            let bound = d.step_fourth(degree);
            let full = d.step_fourth(7);
            worst_high = worst_high.max((full - bound) / full.max(1e-300));
            let n = 257;
            for i in 0..n {
                let th = core::f64::consts::TAU * f64::from(i) / f64::from(n) + 0.01;
                let series = step_series(&d, th);
                let f4 = series.derivative(4).abs();
                let ratio = f4 / bound;
                if ratio > worst {
                    worst = ratio;
                    worst_at = format!("row {k} th={th} f4={f4:e} bound={bound:e} deg={degree}");
                }
                // The step's jet against the series (relative to M4 scale).
                let jet = d.step_jet(th);
                for (j, &got) in jet.iter().enumerate() {
                    let want = series.derivative(j);
                    let err = (got - want).abs() / bound.max(1e-300);
                    if err.is_finite() {
                        worst_jet = worst_jet.max(err);
                    } else {
                        worst_jet = f64::INFINITY;
                    }
                }
            }
        }
        eprintln!("C2 torus: worst |F4|/bound {worst} at {worst_at}; harmonics above degree, share of the sum: {worst_high:e}; worst jet error over M4: {worst_jet:e}");
        assert!(worst <= 1.0 + 1e-9, "bound read below the true value: {worst} at {worst_at}");
    }

    /// Reviewer probe (C3): the f64 sum against the exact one, in the
    /// pin's own units, on poses outside its four.
```

## Appendix D: the battery

`crates/geom-brep/src/curve_face/zz_probe.rs` (`#[cfg(test)] mod zz_probe;` in `curve_face.rs`; builds on base and head). `REVIEW_OUT=<file>` dumps the whole-turn rows, `REVIEW_OUT_ARCS=<file>` the sub-arcs.

```rust
//! Reviewer's battery (PR 9591): shared by base and head. Dumps one line
//! per row to `$REVIEW_OUT`.
#![allow(clippy::unwrap_used, clippy::panic, clippy::type_complexity)]

use core::f64::consts::PI;
use geom_core::{Band, Point3, Vec3};

use super::circle_roots::CircleRoots;
use super::conic_oracle;

pub struct Row {
    pub label: String,
    pub carrier: geom::Curve3<f64>,
    pub surface: geom::Surface<f64>,
    pub eps: f64,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            if v.norm() > 0.2 && v.norm() < 1.0 {
                return v.normalize();
            }
        }
    }
}

pub fn circle(c: [f64; 3], n: [f64; 3], u: [f64; 3], rad: f64) -> geom::Curve3<f64> {
    let n = Vec3::from_array(n).normalize();
    let u = Vec3::from_array(u);
    let u = u - n * u.dot(n);
    let u = if u.norm() < 1e-3 {
        n.orthonormal_basis().0
    } else {
        u.normalize()
    };
    geom::Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::from_array(c), n, u),
        geom_core::Size::fixture(rad),
    ))
}

fn ellipse(c: [f64; 3], n: [f64; 3], u: [f64; 3], a: f64, b: f64) -> geom::Curve3<f64> {
    let nn = Vec3::from_array(n).normalize();
    let uu = Vec3::from_array(u);
    let uu = uu - nn * uu.dot(nn);
    let u = if uu.norm() < 1e-3 {
        nn.orthonormal_basis().0.to_array()
    } else {
        u
    };
    conic_oracle::ellipse(c, n, u, a, b)
}

fn sphere(c: [f64; 3], r: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::from_array(c),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn wall(o: [f64; 3], r: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::from_array(o),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

const EPS: [f64; 3] = [1e-8, 1e-9, 1e-12];

/// The torus rows on a torus about `o` with axis z.
fn torus_rows(out: &mut Vec<Row>, o: [f64; 3], big: f64, r: f64, rng: &mut Rng) {
    let at = |x: f64, y: f64, z: f64| [o[0] + x, o[1] + y, o[2] + z];
    let surface =
        || conic_oracle::torus(Point3::from_array(o), Vec3::new(0.0, 0.0, 1.0), big, r, geom_core::Tol::witness());
    let tag = format!("T[{big}/{r}@{}]", o[0]);
    let mut push = |label: String, carrier: geom::Curve3<f64>| {
        for eps in EPS {
            out.push(Row {
                label: format!("{tag} {label}"),
                carrier: carrier.clone(),
                surface: surface(),
                eps,
            });
        }
    };
    let ux = [1.0, 0.3, 0.1];
    // F1: along the tube's top circle, tilted, at a stand-off.
    for s in [-1e-5, -1e-7, 1e-7, 1e-5, 1e-3] {
        for tau in [2e-4, 1e-2] {
            for dx in [0.0, 1e-2] {
                push(
                    format!("along s={s:e} tau={tau:e} dx={dx:e}"),
                    circle(at(dx, 0.0, r + s), [0.0, tau, 1.0], ux, big),
                );
                push(
                    format!("along-ell s={s:e} tau={tau:e} dx={dx:e}"),
                    ellipse(at(dx, 0.0, r + s), [0.0, tau, 1.0], ux, big * (1.0 + 1e-4), big),
                );
            }
        }
        // The outer equator, tilted.
        push(
            format!("equator s={s:e}"),
            circle(at(1e-3, 0.0, 0.0), [0.0, 1e-3, 1.0], ux, big + r + s),
        );
    }
    // F2: winding round the tube.
    for s in [-1e-5, -1e-6, -1e-7, 1e-7, 1e-6, 1e-5] {
        for tau in [0.0, 1e-3, 0.05] {
            for dx in [0.0, 1e-3 * r] {
                push(
                    format!("wind s={s:e} tau={tau:e} dx={dx:e}"),
                    circle(at(big + dx, 0.0, 0.0), [tau, 1.0, 0.0], [0.2, 0.0, 1.0], r + s),
                );
            }
        }
        for eta in [1e-2, 1e-4, 1e-6] {
            push(
                format!("wind-ell s={s:e} eta={eta:e}"),
                ellipse(at(big, 0.0, 0.0), [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], (r + s) * (1.0 + eta), r + s),
            );
        }
    }
    // F3: Villarceau, its radius moved.
    let th = (r / big).asin();
    for s in [-1e-5, -1e-7, 0.0, 1e-7, 1e-5] {
        push(
            format!("villarceau s={s:e}"),
            circle(at(0.0, r, 0.0), [th.sin(), 0.0, th.cos()], ux, big + s),
        );
        push(
            format!("villarceau-tilt s={s:e}"),
            circle(at(0.0, r, 0.0), [th.sin(), 1e-4, th.cos()], ux, big + s),
        );
    }
    // F4: near or through the axis.
    for d in [0.0, 1e-12, 1e-9, 1e-6, 1e-3] {
        for (c, h, rad) in [
            (big, 0.0, 2.0 * big - 0.5 * r),
            (big, 0.0, 1.5 * big),
            (0.3 * big, 0.2 * r, big),
            (0.5 * big, 0.0, big + 0.5 * r),
            (big, 0.3 * r, 2.0 * big + 0.9 * r),
        ] {
            push(
                format!("axis d={d:e} c={c} h={h} rad={rad}"),
                circle(at(c, d, h), [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], rad),
            );
            push(
                format!("axis-u d={d:e} c={c} h={h} rad={rad}"),
                circle(at(c, d, h), [0.0, 1.0, 0.0], [0.37, 0.0, 1.0], rad),
            );
            push(
                format!("axis-ell d={d:e} c={c} h={h} rad={rad}"),
                ellipse(at(c, d, h), [0.0, 1.0, 0.0], [1.0, 0.0, 0.3], rad, 0.8 * rad),
            );
        }
    }
    // F5: near or through the core circle.
    for d in [0.0, 1e-12, 1e-9, 1e-6, 1e-3 * r] {
        for rad in [0.5 * r, 3.0 * r, 1.5 * r] {
            push(
                format!("core d={d:e} rad={rad}"),
                circle(at(big + rad, 0.0, d), [0.0, 1.0, 0.0], [1.0, 0.0, 0.2], rad),
            );
            push(
                format!("core-skew d={d:e} rad={rad}"),
                circle(at(big + rad, 0.0, d), [0.3, 1.0, 0.1], [1.0, 0.0, 0.2], rad),
            );
        }
        // The core circle itself, tilted out of the tube or not.
        for tau in [1e-3, 0.5 * r / big, 2.0 * r / big, 0.7] {
            push(
                format!("corecircle d={d:e} tau={tau:e}"),
                circle(at(0.0, 0.0, d), [0.0, tau.sin(), tau.cos()], ux, big),
            );
            push(
                format!("corecircle-ell d={d:e} tau={tau:e}"),
                ellipse(at(0.0, 0.0, d), [0.0, tau.sin(), tau.cos()], ux, big * 1.3, big),
            );
        }
    }
    // F6: random.
    for i in 0..40 {
        let reach = 1.5 * (big + r);
        let c = at(
            rng.range(-reach, reach),
            rng.range(-reach, reach),
            rng.range(-r, r),
        );
        let n = rng.unit().to_array();
        let u = rng.unit().to_array();
        let rad = (big + r) * 10f64.powf(rng.range(-1.5, 0.5));
        if i % 2 == 0 {
            push(format!("rand-circle {i}"), circle(c, n, u, rad));
        } else {
            let b = rad * rng.range(0.2, 1.0);
            push(format!("rand-ellipse {i}"), ellipse(c, n, u, rad, b));
        }
    }
    // F8: tangent from outside at the outer equator: a circle in a
    // meridian-ish plane, touching at stand-off s.
    for s in [-1e-6, -1e-8, -1e-10, 1e-10, 1e-8, 1e-6] {
        for rad in [0.3 * r, 2.0 * r, 5.0 * big] {
            push(
                format!("touch-out s={s:e} rad={rad}"),
                circle(at(big + r + rad + s, 0.0, 0.0), [0.0, 1.0, 0.02], [1.0, 0.0, 0.5], rad),
            );
            push(
                format!("touch-out-ell s={s:e} rad={rad}"),
                ellipse(at(big + r + rad + s, 0.0, 0.0), [0.0, 0.1, 1.0], [1.0, 0.0, 0.0], rad, 0.6 * rad),
            );
        }
    }
}

fn quadric_rows(out: &mut Vec<Row>, o: [f64; 3], r: f64, rng: &mut Rng) {
    let at = |x: f64, y: f64, z: f64| [o[0] + x, o[1] + y, o[2] + z];
    let tag = format!("Q[{r}@{}]", o[0]);
    let mut push = |label: String, carrier: geom::Curve3<f64>, surface: geom::Surface<f64>| {
        for eps in EPS {
            out.push(Row {
                label: format!("{tag} {label}"),
                carrier: carrier.clone(),
                surface: surface.clone(),
                eps,
            });
        }
    };
    for s in [-1e-5, -1e-7, -1e-9, 1e-9, 1e-7, 1e-5] {
        // An ellipse grazing the sphere at its vertex.
        for (a, b) in [(2.0 * r, 0.5 * r), (0.3 * r, 0.1 * r), (30.0 * r, 10.0 * r)] {
            push(
                format!("S graze-ell s={s:e} a={a}"),
                ellipse(at(r + a + s, 0.0, 0.0), [0.0, 0.1, 1.0], [1.0, 0.0, 0.0], a, b),
                sphere(o, r),
            );
            push(
                format!("W graze-ell s={s:e} a={a}"),
                ellipse(at(r + a + s, 0.0, 0.0), [0.0, 0.3, 1.0], [1.0, 0.0, 0.0], a, b),
                wall(o, r),
            );
            push(
                format!("W graze-circ s={s:e} a={a}"),
                circle(at(r + a + s, 0.0, 0.0), [0.0, 0.3, 1.0], [1.0, 0.4, 0.0], a),
                wall(o, r),
            );
        }
        // Hugging the wall: a circle of the wall's radius, tilted, moved.
        for tau in [1e-4, 1e-2, 0.3] {
            push(
                format!("W hug s={s:e} tau={tau:e}"),
                circle(at(s, 0.0, 0.0), [0.0, tau, 1.0], [1.0, 0.3, 0.0], r),
                wall(o, r),
            );
            push(
                format!("W hug-ell s={s:e} tau={tau:e}"),
                ellipse(at(0.0, 0.0, 0.0), [0.0, tau.sin(), tau.cos()], [1.0, 0.0, 0.0], r + s, r / tau.cos()),
                wall(o, r),
            );
            push(
                format!("S hug-ell s={s:e} tau={tau:e}"),
                ellipse(at(0.0, 0.0, 0.0), [0.0, tau, 1.0], [1.0, 0.3, 0.0], r + s, r * (1.0 - tau * 1e-3)),
                sphere(o, r),
            );
        }
    }
    // Near or through the centre / the axis.
    for d in [0.0, 1e-12, 1e-9, 1e-6, 1e-3 * r] {
        for (a, b) in [(2.0 * r, 0.7 * r), (1.5 * r, 1.2 * r), (0.9 * r, 0.4 * r)] {
            push(
                format!("S centre-ell d={d:e} a={a}"),
                ellipse(at(a, d, 0.0), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], a, b),
                sphere(o, r),
            );
            push(
                format!("W axis-ell d={d:e} a={a}"),
                ellipse(at(a, d, 0.1), [0.0, 1.0, 0.2], [1.0, 0.0, 0.0], a, b),
                wall(o, r),
            );
            push(
                format!("W axis-circ d={d:e} a={a}"),
                circle(at(a, d, 0.1), [0.0, 1.0, 0.2], [1.0, 0.0, 0.3], a),
                wall(o, r),
            );
        }
    }
    for i in 0..40 {
        let c = at(
            rng.range(-2.0 * r, 2.0 * r),
            rng.range(-2.0 * r, 2.0 * r),
            rng.range(-r, r),
        );
        let n = rng.unit().to_array();
        let u = rng.unit().to_array();
        let a = r * 10f64.powf(rng.range(-1.0, 1.0));
        let b = a * rng.range(0.2, 1.0);
        push(format!("S rand-ell {i}"), ellipse(c, n, u, a, b), sphere(o, r));
        push(format!("W rand-ell {i}"), ellipse(c, n, u, a, b), wall(o, r));
        push(format!("W rand-circ {i}"), circle(c, n, u, a), wall(o, r));
    }
}

pub fn rows() -> Vec<Row> {
    let mut out = Vec::new();
    let mut rng = Rng(0x5EED);
    let far = [-150.0, 80.0, 40.0];
    for (big, r) in [
        (1.0, 0.25),
        (1.0, 0.9),
        (100.0, 0.01),
        (100.0, 99.9),
        (300.0, 299.99),
        (10.0, 9.9999),
        (5.0, 0.25),
        (300.0, 30.0),
    ] {
        torus_rows(&mut out, [0.0; 3], big, r, &mut rng);
        if big <= 100.0 {
            torus_rows(&mut out, far, big, r, &mut rng);
        }
    }
    for r in [1.0, 0.01, 300.0] {
        quadric_rows(&mut out, [0.0; 3], r, &mut rng);
        quadric_rows(&mut out, far, r, &mut rng);
    }
    out
}

/// The `k`-th arc of row `i`.
pub fn arc_of(i: usize, k: u64) -> (f64, f64) {
    let mut rng = Rng(0xA5C0 ^ ((i as u64) << 8) ^ k);
    let t0 = rng.range(-PI, PI);
    (t0, t0 + rng.range(0.2, 5.0))
}

pub fn run(row: &Row) -> (String, Vec<f64>) {
    run_on(row, (-PI, PI))
}

pub fn run_on(row: &Row, (t0, t1): (f64, f64)) -> (String, Vec<f64>) {
    let band = Band::new(row.eps, 10.0 * row.eps).unwrap();
    let shape = |got: Result<CircleRoots<f64>, crate::roots::Unsettled>| match got {
        Ok(CircleRoots::Certified(found)) => ("CERT".to_string(), found.roots().to_vec()),
        Ok(CircleRoots::Miss) => ("MISS".to_string(), vec![]),
        Ok(CircleRoots::On(_)) => ("ON".to_string(), vec![]),
        Err(why) => (format!("UNSETTLED {why:?}"), vec![]),
    };
    let caught = std::panic::catch_unwind(|| match (&row.carrier, &row.surface) {
        (geom::Curve3::Circle(..), geom::Surface::Torus { .. }) => {
            match super::circle_torus::circle_torus_roots(&row.carrier, t0, t1, &row.surface, band) {
                Ok(got) => shape(got),
                Err(why) => (format!("DOOR {why:?}"), vec![]),
            }
        }
        (geom::Curve3::Ellipse(..), geom::Surface::Torus { .. }) => {
            match super::ellipse_torus::ellipse_torus_roots(&row.carrier, t0, t1, &row.surface, band) {
                Ok(got) => shape(got),
                Err(why) => (format!("DOOR {why:?}"), vec![]),
            }
        }
        _ => match super::conic_quadric::conic_quadric_roots(&row.carrier, t0, t1, &row.surface, band) {
            Ok(got) => shape(got),
            Err(why) => (format!("DOOR {why:?}"), vec![]),
        },
    });
    caught.unwrap_or_else(|_| ("PANIC".to_string(), vec![]))
}

#[test]
fn zz_probe_dump() {
    use std::io::Write;
    let Ok(path) = std::env::var("REVIEW_OUT") else {
        return;
    };
    let mut f = std::fs::File::create(path).unwrap();
    for (i, row) in rows().iter().enumerate() {
        let (verdict, roots) = run(row);
        let verdict = verdict.replace(['\n', '\t'], " ");
        let roots: Vec<String> = roots.iter().map(|r| format!("{:016x}", r.to_bits())).collect();
        writeln!(f, "{i}\t{}\t{:e}\t{verdict}\t{}", row.label, row.eps, roots.join(",")).unwrap();
    }
}

#[test]
fn zz_row_debug() {
    let Ok(which) = std::env::var("REVIEW_ROW") else {
        return;
    };
    let rows = rows();
    for i in which.split(',').map(|s| s.parse::<usize>().unwrap()) {
        let row = &rows[i];
        eprintln!("ROW {i} {} eps {:e}", row.label, row.eps);
        eprintln!("  carrier {:?}", row.carrier);
        eprintln!("  surface {:?}", row.surface);
        eprintln!("  verdict {:?}", run(row));
        for k in 0..3u64 {
            let arc = arc_of(i, k);
            eprintln!("  arc {k} {arc:?} -> {:?}", run_on(row, arc));
            #[cfg(any())]
            eprintln!("  truth {:?}", ());
        }
    }
}

#[test]
fn zz_probe_dump_arcs() {
    use std::io::Write;
    let Ok(path) = std::env::var("REVIEW_OUT_ARCS") else {
        return;
    };
    let mut f = std::fs::File::create(path).unwrap();
    for (i, row) in rows().iter().enumerate() {
        if i % 4 != 0 {
            continue;
        }
        for k in 0..3u64 {
            let arc = arc_of(i, k);
            let (verdict, roots) = run_on(row, arc);
            let verdict = verdict.replace(['\n', '\t'], " ");
            let roots: Vec<String> = roots.iter().map(|r| format!("{:016x}", r.to_bits())).collect();
            writeln!(f, "{i}\t{k}\t{}\t{:e}\t{verdict}\t{}", row.label, row.eps, roots.join(",")).unwrap();
        }
    }
}
```

The judge, head only (`mod zz_judge;`): `REVIEW_IN`/`REVIEW_JUDGED`, `REVIEW_IN_ARCS`/`REVIEW_JUDGED_ARCS`.

```rust
//! Reviewer's judge (head only): reads a dump and judges each row against
//! the exact oracle.
#![allow(clippy::unwrap_used, clippy::panic)]
use core::f64::consts::PI;
use super::conic_oracle;

#[test]
fn zz_probe_judge() {
    use std::io::Write;
    let (Ok(path), Ok(out)) = (std::env::var("REVIEW_IN"), std::env::var("REVIEW_JUDGED")) else {
        return;
    };
    let rows = super::zz_probe::rows();
    let text = std::fs::read_to_string(path).unwrap();
    let mut f = std::fs::File::create(out).unwrap();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        let i: usize = parts[0].parse().unwrap();
        let row = &rows[i];
        assert_eq!(parts[1], row.label);
        let verdict = parts[3];
        let roots: Vec<f64> = parts[4]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| f64::from_bits(u64::from_str_radix(s, 16).unwrap()))
            .collect();
        if std::env::var("REVIEW_ONLY").is_ok_and(|only| only != verdict) {
            continue;
        }
        let truth = conic_oracle::exact::truth(&row.carrier, &row.surface);
        // The oracle's own count against a dense sampling of its distance.
        let n = 1_500;
        let ds: Vec<f64> = (0..=n)
            .map(|k| truth.distance_at(-PI + 2.0 * PI * f64::from(k) / f64::from(n)))
            .collect();
        let sampled = ds.windows(2).filter(|w| (w[0] > 0.0) != (w[1] > 0.0)).count();
        let least = ds.iter().fold(f64::INFINITY, |m, d| m.min(d.abs())).min(truth.depth);
        let oracle_note = if sampled > truth.roots.len() {
            format!(" ORACLE-UNDERCOUNT sampled {sampled} roots {}", truth.roots.len())
        } else {
            String::new()
        };
        let judged = match verdict {
            "CERT" => match conic_oracle::settled(&roots, &truth, (-PI, PI), row.eps) {
                Ok(()) => "ok".to_string(),
                Err(why) => format!("WRONG {why}"),
            },
            "MISS" => {
                if !truth.roots.is_empty() || sampled > 0 {
                    format!("WRONG miss, oracle roots {:?}", truth.roots)
                } else if least <= row.eps {
                    format!("WRONG miss within eps: least {least:e}")
                } else if least <= 10.0 * row.eps {
                    format!("GAPMISS least {least:e}")
                } else {
                    "ok".to_string()
                }
            }
            _ => "-".to_string(),
        };
        writeln!(
            f,
            "{i}\t{}\t{:e}\t{verdict}\t{}\t{judged}{oracle_note}\ttrue={} least={least:.3e}",
            row.label,
            row.eps,
            roots.len(),
            truth.roots.len()
        )
        .unwrap();
    }
}

#[test]
fn zz_probe_judge_arcs() {
    use std::io::Write;
    let (Ok(path), Ok(out)) = (std::env::var("REVIEW_IN_ARCS"), std::env::var("REVIEW_JUDGED_ARCS")) else {
        return;
    };
    let rows = super::zz_probe::rows();
    let text = std::fs::read_to_string(path).unwrap();
    let mut f = std::fs::File::create(out).unwrap();
    let mut cache: Option<(usize, conic_oracle::exact::Truth)> = None;
    for line in text.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        let i: usize = parts[0].parse().unwrap();
        let k: u64 = parts[1].parse().unwrap();
        let row = &rows[i];
        let verdict = parts[4];
        if verdict != "CERT" && verdict != "MISS" {
            writeln!(f, "{i}\t{k}\t{}\t{:e}\t{verdict}\t-", row.label, row.eps).unwrap();
            continue;
        }
        let roots: Vec<f64> = parts[5]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| f64::from_bits(u64::from_str_radix(s, 16).unwrap()))
            .collect();
        if cache.as_ref().is_none_or(|c| c.0 != i) {
            cache = Some((i, conic_oracle::exact::truth(&row.carrier, &row.surface)));
        }
        let truth = &cache.as_ref().unwrap().1;
        let (t0, t1) = super::zz_probe::arc_of(i, k);
        // The exact distance at each end, and the least distance of an
        // oracle root's parameter from an end, in metres of arc.
        let speed = row.carrier.conic().unwrap().speed_hi();
        let ends = (truth.distance_at(t0), truth.distance_at(t1));
        let near_end = truth
            .roots
            .iter()
            .flat_map(|&r| [t0, t1].map(|e| ((r - e + PI).rem_euclid(2.0 * PI) - PI).abs() * speed))
            .fold(f64::INFINITY, f64::min);
        let edge = ends.0.abs() <= 10.0 * row.eps || ends.1.abs() <= 10.0 * row.eps || near_end <= 100.0 * row.eps;
        let judged = match conic_oracle::settled(&roots, truth, (t0, t1), row.eps) {
            Ok(()) => "ok".to_string(),
            Err(why) => format!("WRONG {why}"),
        };
        writeln!(
            f,
            "{i}\t{k}\t{}\t{:e}\t{verdict}\t{judged}\tedge={edge} ends=({:.3e},{:.3e}) near_end={near_end:.3e}",
            row.label, row.eps, ends.0, ends.1
        )
        .unwrap();
    }
}
```

## Appendix E: the mutant runner

```python
import subprocess, sys, shutil, os, re
ROOT='/home/user/cad/crates/geom-brep/src/'
M = {
 'M1-halve-step-fourth': ('conic_distance.rs', "            acc + T::integer(k.pow(4)) * amplitude\n", "            acc + T::from_f64(0.5) * T::integer(k.pow(4)) * amplitude\n"),
 'M2-drop-top-harmonic': ('conic_distance.rs', "        (1..=u32::from(degree)).fold(T::zero(), |acc, k| {", "        (1..u32::from(degree)).fold(T::zero(), |acc, k| {"),
 'M3-halve-quadric-fourth': ('conic_distance.rs', "            return Some(rho4);", "            return Some(rho4 * T::from_f64(0.5));"),
 'M4-ceiling-at-middle-only': ('conic_distance.rs', "        let rho_hi = x.norm() + self.sigma * w;\n        let z_hi = z.abs() + self.z1 * w;\n        let d_hi = self.value(m).abs() + self.conic.speed_hi() * w;", "        let rho_hi = x.norm() - self.sigma * w;\n        let z_hi = z.abs() - self.z1 * w;\n        let d_hi = self.value(m).abs() - self.conic.speed_hi() * w;"),
 'M5-monotone-reads-most-slope': ('half_angle.rs', "        let least_slope = piece.least_slope;\n        if definitely_as(rows.monotone(), speed_hi * least_slope / piece.most_bend) {", "        let least_slope = piece.most_slope;\n        if definitely_as(rows.monotone(), speed_hi * least_slope / piece.most_bend) {"),
 'M6-bisect-on-delta': ('conic_distance.rs', "    certified_subdivision_past(\n        Terms::Local(local),\n        &residual,", "    certified_subdivision_past(\n        Terms::Local(local),\n        &|t: T| distance.value(t),"),
 'M7a-value-only-ignores-slope': ('half_angle.rs', "let clear = (piece_at(m, T::zero(), T::zero()).0.abs() - cell.slope_hi * half)", "let clear = (piece_at(m, T::zero(), T::zero()).0.abs() - cell.slope_hi * half * T::zero())"),
 'M7b-spine-check-at-middle': ('conic_distance.rs', "        let rho_lo = (x.norm() - self.sigma * w).max((p - p1 * w).max(T::zero()).sqrt());", "        let rho_lo = x.norm();"),
 'M8-circle-degree-one': ('curve_face/circle_torus.rs', "                (2, &CIRCLE_TORUS_ROWS),", "                (1, &CIRCLE_TORUS_ROWS),"),
 'M9-clear-drops-fourth-term': ('half_angle.rs', "        let (_, piece) = piece_at(m, fourth_hi, half);\n        let clear = piece.least / f_per_metre_hi;", "        let (_, piece) = piece_at(m, fourth_hi, half);\n        let clear = piece_at(m, T::zero(), half).1.least / f_per_metre_hi;"),
 'M10-quadric-fourth-tenth': ('conic_distance.rs', "            return Some(rho4);", "            return Some(rho4 * T::from_f64(0.1));"),
 'M11-step-fourth-zero': ('conic_distance.rs', "            acc + T::integer(k.pow(4)) * amplitude\n", "            acc + T::zero() * T::integer(k.pow(4)) * amplitude\n"),
}
FILTER = "test(/conic_distance|curve_face::circle_torus|curve_face::ellipse_torus|curve_face::conic_quadric|curve_face::slack_end_rows|curve_face::window_rows|curve_face::store_rows|curve_face::rows|curve_face::wall_rows|curve_face::end_rule_rows|half_angle|curve_pair::pose/) and not test(/zz_/)"
names = sys.argv[1:] or list(M)
for name in names:
    f, old, new = M[name]
    p = ROOT+f
    s = open(p).read()
    if 'REVIEW_TRACE' in old: pass
    # the trace line sits between the two lines of M9's anchor
    if s.count(old) != 1:
        print(name, 'ANCHOR COUNT', s.count(old)); continue
    open(p,'w').write(s.replace(old,new))
    try:
        env = dict(os.environ, CARGO_TARGET_DIR='/home/user/review-target')
        r = subprocess.run(['timeout','560','cargo','nextest','run','-p','geom-brep','--ignore-default-filter','--no-fail-fast','-E',FILTER], capture_output=True, text=True, env=env, cwd='/home/user/cad')
        out = r.stdout + r.stderr
        open(f'/home/user/review-scratch/mut/{name}.log','w').write(out)
        fails = sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \([^)]*\) geom-brep (\S+)', out, re.M)))
        summ = re.findall(r'Summary.*', out)
        err = 'COMPILE-ERROR' if 'could not compile' in out else ''
        print(name, err, summ[-1] if summ else 'no summary', len(fails), 'red')
        for t in fails[:12]: print('    ', t)
    finally:
        open(p,'w').write(s)
    sys.stdout.flush()
```
