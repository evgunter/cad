# Review of PR 9607 (U15, `oneround/march-state`), frozen head `fcb77e866f1`

Reviewer lane, per `briefs/review-march-state.md` (`oneround/briefs` at
`0a7272fb5dc`). Checkout confirmed at `fcb77e866f1103afe5a32a52c3a6ebc305db54a7`
(`git rev-parse HEAD`). Merge base with main: `0f447bee6`. I did not see any
other review of this PR, nor any branch under `analysis/` (the PR adds two files
under `analysis/oneround/march-state/`; I read neither).

## VERDICT: APPROVE-WITH-FIXES

The settle, the keep, the refusal arms and the re-posing are built as PR 9022
agreed, and I found no unsound certificate. The anchor's exactness holds by
construction. Every far row I ran certifies at head. Removing any snap makes
the write-back panic on every far row, so the write-back rule is enforced.

One finding blocks the merge, and it is mechanical: the hosted run's rustdoc gate
is red on four broken intra-doc links this diff introduced (MAJOR 1). The rest
are gaps in what the tests pin down:
- the keep's boundary at ε, the arm's turn at Kε and both arms of the slab
  bisection survive mutants;
- at PR 9580's least admitted ε the plane × wall re-posing cannot be observed on
  the committed fixtures;
- the PR body misstates what the R3 quadric lane reads.

## Findings

### MAJOR

**MAJOR 1. The hosted rustdoc gate is red on four links this diff broke.**
`crates/geom-brep/src/pair_section/spline_implicit/cells.rs` `Enclosure::first_on`
(l. 365, 370: ``[`Self::first`]``, which is now `#[cfg(test)]`);
`crates/geom-brep/src/ssi/implicit_chart.rs` `ImplicitSection::on_grid` (l. 342:
``[`SectionSystem::grid`]``, not in scope); `crates/geom-brep/src/ssi/certify.rs`
(l. 2788: ``[`super::residual::ImplicitForm::residual`]``, which this diff deleted
in `residual.rs`). The lint job therefore fails, and `gate ok` fails with it. The
PR body reports "Gates: green" and "Clippy … clean", but the doc gate is a separate
lint step and the body does not say it was run. The certify.rs link is also a Q4
case: the sentence still says the form's `f64` residual is "the boundary pass's
settling" read. That read now goes through `crate::implicit_residual` on the
re-posed partner (`boundary.rs` `Partner::settle`), so the sentence needs its
reference re-pointed as well as its link fixed.
DEMONSTRATED: hosted run 50485881405, job 155778106675 "lint (fmt, clippy,
gates)", step 17 "rustdoc (the doc gate's workspace pass)": `error: unresolved link
to 'Self::first'` (twice), `… 'super::residual::ImplicitForm::residual'`, `…
'SectionSystem::grid'`, then `doc-gate: rustdoc rejected the workspace pass`.
Confidence: sure.

### MINOR

**MINOR 1. The keep's boundary at ε and the arm's turn at Kε are not pinned.**
`crates/geom-brep/src/ssi/march.rs` `MarchTol::keep` (l. 337) and
`MarchTol::unsettled` (l. 354). Two of my mutants survive every row of the march
suite (375 rows) and the four seven-row tests:
- a keep widened from `≤ ε` to `≤ 1.5ε`;
- an arm read at `residual/1.9`, which moves the sign-certain edge from Kε to
  1.9·Kε.

The authors' `settle-keeps-in-band` mutant (keep within Kε) and the single row at
3ε / 20ε catch only a gross move of either boundary. C2 and C3 are about exactly
these two constants. Rows that kill both mutants are below; they compile and
pass at head (addendum).
DEMONSTRATED (mutants surviving, `REVIEW_MUT=r-keep-1.5` and `r-arm-1.9`, each
"375 tests run: 375 passed" plus "5 tests run: 5 passed").
Confidence: sure.

**MINOR 2. No row reaches either arm of the slab bisection's failed settle.**
`crates/geom-brep/src/ssi/march.rs` `push_boundary` (l. 2136, the match at
l. 2156–2170). This is the one place the agreed state lets a refusal be read as a
fact. Two mutants survive all 8,491 ci-profile rows of geom-brep and topo:
- `r-slab-undecided-outside` reads an undecided settle as "outside", as base did;
- `r-slab-certain-refuses` refuses on a sign-certain one too.

So nothing in the suites exercises the agreed reading, and nothing exercises the
new refusal it creates either. That refusal is: a bisection point whose settle
stalls in (ε, Kε] now fails the whole march (`StepRefinementFailed`), where base
narrowed the bracket (`_ => hi = m`) and went on. The class is real but unmeasured:
no suite row reaches it, so the tallies could not see it (C1).
DEMONSTRATED (both mutants surviving: `slab.log`, "8491 tests run: 8491 passed" for
each). Confidence: sure that no row reaches it. Whether a natural body reaches it:
unsure.

**MINOR 3. At PR 9580's least admitted ε the plane × wall re-posing cannot be seen
on the committed fixtures, so three of the five killing rows test a band no run can
be admitted at.**
`crates/geom-brep/tests/m5_pr7_ssi.rs` (`the_seven_in_box_rows_…`, `the_seven_rows_read_whole_…`)
and `crates/topo/tests/the_offset_door_reads_a_far_spline_pair_about_its_own_point.rs`
(`a_far_plane_and_wall_…`). I copied the same fixtures at ε = 1.4e-12 and 2e-12
(just above 1.37e-12) and ran them under `world-coordinates`:
- plane × wall still certifies at every placement through all three doors
  (`plane_nurbs_ssi`, `pair_section`'s spline × implicit arm, topo's plane × wall),
  in 0.35–0.73 s each;
- the spline-pair doors still fail without the re-posing at the admitted ε
  (`TubeNotOneArc { rungs: 20, cause: Undecided }` at 520 m, through both
  `Section::branch_about` and topo's wall × wall).

So the re-posing is load-bearing at the admitted ε for the spline pair. For the
plane × wall lane, the seven rows' hazard exists only below the floor PR 9580 sets:
the rows hard-code 2e-13 and 4e-13 (deviation 9). The unit's "landed without the
re-posing, seven in-box rows near the least ε would trade an instant refusal for a
slow undecided one" was measured against the old least ε (2e-13). This does not
make the plane × wall re-posing wrong, but once 9580 lands its rows cannot fail
for any admitted run.
DEMONSTRATED: `review_probe_*` rows (code below) with `REVIEW_MUT=world-coordinates`:
- `review_probe_seven_at_admitted_eps_plane_nurbs` PASS, `…_pair_section` PASS,
  topo `review_probe_a_far_plane_and_wall_…_admitted` PASS;
- `review_probe_spline_pair_doors_at_admitted_eps` FAIL, topo
  `review_probe_a_far_wall_pair_…_admitted` FAIL;
- without the mutant all five PASS.

Confidence: sure.

**MINOR 4. The PR body and deviation 5 misdescribe the R3 quadric lane.**
`crates/geom-brep/src/ssi/system.rs` `ImplicitPairR3` (l. 129). The body says "a
march on world operands (the R3 quadric lane, raw `Section::of().all()`) still
reads its residuals about the pair's point". Deviation 5 says the R3 lane's "march
reads its residuals about the pair's point". Neither is true of the code:
- `ImplicitPairR3::residual` evaluates `implicit_residual(self.a, p)` at the
  world `p`, unchanged by this diff;
- only `ImplicitChartR2` and `ParametricPairR4` re-pose their residuals (`new`),
  and `pose.rs`'s module doc names exactly those two.

The R3 lane is wholly world-read. That is what deviation 5 should say, with a
schedule (Style S10). Confidence: sure (read: `system.rs:129–150`, unchanged in the
diff).

**MINOR 5. The settle loop has a second copy that the settle's mutants do not reach.**
`crates/geom-brep/src/ssi/pair.rs` `PairLane::settle_crossing` (l. 660–740)
re-implements the march's settle: lowest state, `Target`/`Stall`/`Cap`/`NotFinite`,
two-round stall. It says so itself ("as the march's settle", l. 679).
`settle-keeps-last` mutates only `march::settle`, so the copy's
keep-the-lowest is pinned by no row. `section.rs` `settle_by` is a third,
bracketed variant with its own stop rules. The fix this unit delivers (one settle
that stops on its own progress) mints a second copy of the thing it fixes. That is
the trap the style lane warns about.
Confidence: sure (read). That the copy is unpinned is likely: it follows from the
mutant's scope, and I did not plant a mutant in the copy.

### NOTE

**NOTE 1. Leaving the anchor's reach is spelled four ways, and one is undisclosed (SILENT).**
- `ends.rs` `CARRIER_OFF_GRID` (an `UnsupportedCertificate`, ending NotYet);
- `pair_section.rs` `LoopTubeRefusal::OffAnchor` (ending `KERNEL_DEFECT_ENDING`,
  l. 3841);
- `spline_implicit.rs` `listed` (l. 1242): a node frame off the anchor refuses as
  `SectionError::Pinched { predicate: NODE_BOX }`, the same spelling as a node
  wider than ε;
- `enclose.rs` `Box3::centre_and_reach_on` (l. 129) returns `None`, and the
  component quietly loses its witness.

Deviation 4 names only the first two. One fact therefore tells three different
stories (`[tolerance.recourse]` (iv)), and the third borrows another decision's
name. Confidence: likely that these are unreachable in practice (read). Sure that
they differ.

**NOTE 2. The node width is read after the snap (SILENT cost).**
`critical.rs` `NodeFrame::on_grid` (l. 130) widens the node's box outward to the
grid before `listed` checks `width > band.zero()`. A node whose box was within ε
by less than ulp(o) now refuses `Pinched { NODE_BOX }`. Deviation 3 names only the
witness-pad cost of the snap. Confidence: unsure that any body reaches it (read).

**NOTE 3. `RefusedArm::Straddle` stands in for "undecided, no value read".**
`ssi.rs` `stopped` (l. 1882), used for `Fit(..)` (l. 1721), `CrossingUnmatched`
(l. 1752) and `MarchShortOfFit` (l. 1774). `recourse.rs` (l. 578–582) defines
`Straddle` as "two sound bounds on the one margin straddle the band … neither
bound is unreadable". These endings read no bound at all. The rendering is the
intended one, but the arm's documented meaning is now false at three sites.
Deviation 1 says these endings "stand undecided"; in the code they stand on
Straddle. Confidence: likely.

**NOTE 4. The tallies' meter cannot see the keep or the stops.**
The keep (`residual <= meters`), the settle's stops and the root settle's
`Target`/`Stall` are `f64` branches, not decisions the meter counts. The meter
sees their effect only through later decisions. The new slab refusal (MINOR 2) is
reached by no row, so no tally could have seen it. Confidence: likely (read; I
did not run the meter).

**NOTE 5. Two settle failures are read as "no branch here" whatever their arm.**
`SeedRefinementFailed` now carries its `Unsettled`, yet the certifying doors
(`ssi.rs` `march_seeds` l. 4269, `handle.rs` `closed_loops` l. 288) still `continue` on it
whatever its arm, and its ending is a lever (`SEED_RECOURSE`) that ignores the arm.
That is not a fact read: the accounting decides whether a branch was missed.
But it is a sixth stopped-short approximation that the (iv) sentence covers and
the unit does not list. Confidence: unsure whether it matters.

**NOTE 6. The write-back rule's content is pinned only by its panic.**
No row compares the certified carrier with the stored one. The far rows check
place within 1 m (`the_seven_in_box_rows`), within 1e-9 m (`…_read_whole`) or
within 2ε. Removing the snap is caught, because the write-back panics on every far
row (`r-snap-skip`, `r-carrier-snap-skip`: 7–8 rows red). Removing the assert is
caught only by `pose::tests::a_write_back_that_rounds_panics`
(`r-writeback-no-assert`). The two together would pass every row. Confidence:
sure (executed).

**NOTE 7. A partner left out of the anchor's set is unpinned.**
`pose.rs` `Anchor::of_net`. Dropping the partner's frame origin from the anchor's
points (`r-anchor-no-partner`) survives every row, because every fixture's partner
origin lies inside the wall's own range on each re-posed axis. A row needs an
`of_net` with a partner origin past 1.5× of the wall's nearest coordinate.
Confidence: sure (executed).

**NOTE 8. The unit row is still `status: parked, blocked_on: [9022]`.**
`work/oneround/the-march-keeps-a-state-within-eps-and-lands-with-its-doors-re-posing.md`
says this on the frozen head, though 9022 has merged and the unit is in review.
Whether the PR or the orchestrator owns that edit: unsure.

**NOTE 9. Two random-seed fuzz rows failed locally, in paths this diff does not touch.**
- `geom-brep curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance`
  (seed `0x74dc1437eed2d708`);
- `geom-brep pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound`
  (seed `0xa63af819c8e7f5c2`).

Both failed in my release run of the march slow subset. Neither reaches the
march. The hosted slow-set job passed the first on its own seed. Not this PR's:
likely. I did not re-run them on base.

## Per claim

- **C1, no class newly refuses: stands (executed in part), with one unmeasured
  class.**
  - Every slow row I ran that reaches the march passes at head, at the default ε.
  - The slab bisection's new refusal (MINOR 2) is a path no suite row reaches,
    so the tallies are blind to it.
  - At the admitted ε, plane × wall certifies even without the re-posing, and the
    spline pair does not (MINOR 3).
  - Not checked: step-import's slow rows, and any body outside the suites
    compared against base. I built no base worktree.
- **C2, the settle and the keep: stands (executed and read).**
  - The keep is a reading that the certificate re-derives, so a kept state that
    lies off the locus can only yield a worse carrier, which certifies honestly
    or refuses.
  - Every caller goes through `keep`: `newton_refine`, `settle_crossing`,
    `Partner::settle` and `corner_crossing`.
  - The stops are reachable: `Target`, `Stall` and `Cap` by unit rows; `Given`
    via `corner_crossing`; `NotFinite` (read).
  - The boundary at ε is unpinned (MINOR 1).
- **C3, the refusal arms: stands (executed).**
  - No caller reads an undecided refusal as a fact. The seed skips and the
    halving census defer to the accounting and to `MarchShortOfFit`'s arm.
  - Unpinned: the Kε edge (MINOR 1) and both slab arms (MINOR 2).
  - Endings with no value read stand on `Straddle`, not on an undecided arm
    (NOTE 3).
- **C4, the anchor is exact or the axis reads about zero: stands (executed).**
  - Within 1.5× Sterbenz makes the assert unreachable, and `r-margin-4` shows
    the margin is load-bearing and pinned by `an_axis_read_about_zero_moves_nothing`.
  - The domain centre and the seed are re-posed inexactly, by design: they only
    choose the branch.
  - The list of doors is complete for the spline lanes. The R3 lane is entirely
    world-read, against the body's text (MINOR 4).
- **C5, the write-back rule: stands (executed).**
  - Removing a snap panics on the far rows, and `snapped_box` widens outward
    (`r-box-nearest` is killed by its row).
  - `CARRIER_OFF_GRID` and `OffAnchor` look unreachable in the box (read; unsure).
  - Undisclosed: the third and fourth off-anchor spellings and the node-width
    cost (NOTE 1, NOTE 2).
- **C6, the shared chart: stands (read).**
  - On the re-posed path the chart is minted from the very net that is read, so
    it cannot be mis-paired, and the `WrongLane` check still guards the world path.
  - What is lost is the cache: a chart is minted per reading. Unmeasured.
- **C7, the mutants: their five stand (executed). Of my ten, five are killed and
  five survive.**
  - Theirs: all five go red as claimed, at the default ε.
  - Mine killed: `r-margin-4`, `r-snap-skip`, `r-box-nearest`,
    `r-carrier-snap-skip`, `r-writeback-no-assert`.
  - Mine surviving: `r-keep-1.5` and `r-arm-1.9` (MINOR 1);
    `r-slab-undecided-outside` and `r-slab-certain-refuses` (MINOR 2);
    `r-anchor-no-partner` (NOTE 7).
  - Also: `world-coordinates` survives the plane × wall rows at the admitted ε
    (MINOR 3).
- **C8, the standing rules: stands (read).**
  - The keep is a structural read of an `f64` value, and the certificate then
    checks it; it does not decide a rounding bound.
  - The arms read the `f64` residual on the band as agreed. The snap is exact
    arithmetic (two-sum), not a held bound.
  - The diff touches no `geom` or `geom_core` file. The anchor is built from the
    wall's control points and the partner's origin, the geometry consumed.
  - SILENT deviations: NOTE 1 (the `Pinched { NODE_BOX }` spelling and the
    dropped witness) and NOTE 2 (the node-width cost).
- **C9, the run: falsified on the lint job (MAJOR 1). Otherwise as the body says.**

## Spec deviations

- Deviations 1–10: reported in the PR body. Deviation 1's wording ("stand
  undecided") and deviation 5's description (residuals "about the pair's point")
  do not match the code (NOTE 3, MINOR 4).
- SILENT: an off-anchor node refuses as `Pinched { NODE_BOX }`, and an off-anchor
  witness is dropped (NOTE 1).
- SILENT: the snap widens the node box before the width check (NOTE 2).
- SILENT: a sixth stopped-short approximation, `SeedRefinementFailed`, carries its
  value but its ending does not read it (NOTE 5; arguably out of scope).

## Style

I exercised Q1, Q2, Q3, Q4, Q5, Q6, Q7 and Q8. Q8 was the whole of `pose.rs` and
`march.rs`'s changed regions and doc. `ssi.rs`, the largest file I touched, I read
in part only: the endings block and the doors, not end to end.

- **S1 (Q1).** `pair.rs:660–740` `settle_crossing` is a self-declared copy of
  `march::settle`, and `section.rs` `settle_by` is a third settle with its own
  stops (`Stall` meaning "bracket ends adjacent"). One concept now has three
  homes. Sure.
- **S2 (Q1).** `Anchor::of_net(&[wall], partner.frame().map(|f| f.origin()))` is
  computed separately at five sites:
  - `system.rs` `ImplicitChartR2::new`;
  - `implicit_chart.rs` `read_about`;
  - `ssi.rs` `plane_nurbs_ssi_within`;
  - `boundary.rs` `Partner::settle`;
  - `spline_implicit.rs` `posed`.

  These agree only because re-posing is idempotent: posed coordinates touch zero,
  so the inner anchor is the world's. Nothing states or asserts this. Likely.
- **S3 (Q1).** Four copies in `pose.rs` of "two-sum, then check that the residual
  is zero and the sum finite": `exact`, `snapped`, `snapped_box`'s `end`, and
  `written_back`. Likely.
- **S4 (Q1).** The four off-anchor spellings (NOTE 1). Sure.
- **S5 (Q1, pre-existing but touched in parallel).** The node-settle loop in
  `march.rs` `NodeExit` (l. 1295–1330) and the one in `ends.rs` `Ends::enter`
  (l. 631–690) are near-identical. This diff edits both the same way. Also,
  `enter` changed a refusal (`lost(&outside)`) into `unreachable!` for a missing
  entry. Likely.
- **S6 (Q2).** `pose.rs`'s module doc and `PairSection::written_back`'s doc argue
  at length that a translation leaves "directions, distances, chart data,
  verdicts and counts" alone. `written_back` enforces that only by listing
  fields. A new `PairSection` field holding a point would be carried through
  `..self` unwritten, and nothing would go red. Likely.
- **S7 (Q3).** The world-coordinates rows assert placement within 1 m or 1e-9 m.
  On their own they cannot fail on a write-back drift (NOTE 6). Sure.
- **S8 (Q3).** `a_state_not_kept_stands_on_its_residuals_arm` uses 3ε and 20ε,
  so it is monotone in the wrong direction for both boundaries it names
  (MINOR 1). Sure.
- **S9 (Q4).** `certify.rs:2788` still cites the deleted
  `ImplicitForm::residual` as what the boundary pass reads (MAJOR 1). This is a
  doc rot, not a code drift. Sure.
- **S10 (Q6).** Deviations 5, 6, 7 and 8 are disclosed but unscheduled: no
  `work/` issue file in the diff. Deviation 7 covers a plane whose stored origin
  is far from the wall, which reads that axis in the world. That is the common
  datum-plane case, and `pair_section` already has a pivot for it that
  `plane_nurbs_ssi` lacks. Sure that they are unscheduled; likely that 7 matters.
- **S11 (Q6).** The seven rows' measured figures in their doc comments (for
  example "limb 2 undecided after 47 to 124 s", `m5_pr7_ssi.rs:6339`) sit at
  the claim site with no guard and no register. They are dated prose that
  nothing re-takes. Likely.
- **S12 (Q5).** `Unsettled`'s doc says "past it the state certainly lies off one
  of the surfaces". On the ℝ⁴ lane both chart points lie on their surfaces by
  construction; what is certain is that the two points are apart. Unsure that it
  matters.
- **S13 (Q7).** `SettleStop::Cap` is the default stop in `settle_by` and is
  overwritten afterwards. `SettleStop::NotFinite` is the initial stop in
  `settle` before the loop. These placeholder stops are carried until
  overwritten. I would not have built it that way. Unsure.
- **S14 (Q7).** `MUTANT_SITES` and the `mutant()` hooks are compiled into
  production code (`pub fn mutant`, `#[doc(hidden)]`). The hooks sit on the
  settle's hot path (`mutant("settle-keeps-last")` is called on every
  correction), and `Anchor::of` checks a mutant on every anchor. This is a
  production surface that exists for tests. Likely.
- **S15 (Q7).** `branch_about` and `read_about` return
  `Result<Result<_, SsiError>, SsiError>`, outer for the section and inner for
  the reading, and topo maps both arms by hand. Unsure.
- **S16 (Q8).** `march.rs` is 3,444 lines. Its header (l. 1–146) still narrates
  the idealized stepper and T4 history beside the new settle, and the mutant
  machinery sits between the header and the first type. Likely.

## Rubric

- **Idiom and structure: 3.** One helper (`pose::Anchor`) serves every door, and
  the write-back is checked by two-sum. Against that: three settles, four
  off-anchor spellings, and production mutant hooks.
- **Test quality: 3.** The far rows are real and slow in the right places, and
  the snap/panic coverage is good. But the keep, the arm boundary and the slab
  reading survive mutants, and the plane × wall rows can fail only below the
  admitted ε.
- **Doc and comment honesty: 3.** The comments are mostly careful. But the body
  misstates the R3 lane, deviation 1's wording does not match the code, the
  certify.rs reference is stale and its link broken, and the doc gate was not run.

## What I executed, and what I only read

Executed, all in release, with `CARGO_TARGET_DIR=/home/user/review-target`
("Compiling geom-brep" seen in each build):
- 54 unit rows (`ssi::march`, `ssi::pose`, `ssi::ending_tests`, `ssi::refine`,
  `ssi::system`): all pass.
- The five seven-row tests: all pass (1.5–12.7 s).
- The march slow subset, 483 slow-set rows of geom-brep and topo whose names
  reach the march:
  - 478 pass;
  - 2 random-seed fuzz rows fail in untouched code (NOTE 9);
  - 3 planar topo rows (`tongue_rows … a_far_corner …` ×2,
    `the_fin_crown … every_poked_crowns …`) I stopped at about 466 s. Their
    fixtures contain no curved surface, so they do not reach the march.
- A second worktree at the frozen head with a runtime mutant switch
  (`REVIEW_MUT`, one build):
  - the authors' 5 mutants and my 10, each against the march suite (375 rows)
    and the five seven-row tests;
  - the two slab mutants again against all 8,491 ci-profile rows of geom-brep
    and topo;
  - the geom-brep slow set under `r-slab-certain-refuses`: see the addendum.
- 6 probe rows at the admitted ε, with and without `world-coordinates` (MINOR 3).
- Hosted run 50485881405, read step by step from the job records:
  - lint: rustdoc failed;
  - test (kernel): only main's `enclosure_mints` red, at the default ε, 1e-12
    and 1e-6;
  - slow set: 281 rows across 3 binaries, at the default ε only, all pass;
  - every other job passes; `gate ok` fails.

  The gate did not run: the slow rows of files the diff does not edit, which
  reach the march (I ran 483 of them); step-import's slow rows; the slow set at
  1e-12 and 1e-6; and the tallies' meter.

Only read: PR 9022's body and comments, the unit row, `[tolerance.recourse]`
(iv), "Float rounding", the full diff of `pose.rs`, `march.rs`, `pair.rs`,
`system.rs`, `section.rs`, `boundary.rs`, `ends.rs`, `enclose.rs`, `refine.rs`,
`residual.rs`, `implicit_chart.rs`, `ssi.rs` (the endings and doors),
`pair_section.rs`, `spline_implicit.rs`, `cells.rs`, `critical.rs`,
`spline_pair.rs`, `offset_derive.rs`, and the new tests.

Not run: a base worktree (no head-against-base comparison of bodies), step-import,
sweep and editor-core at three ε, the meter, and PR 9580.

## Rows the fix pass can lift

In `ssi::march::tests`, using that module's `Scripted` and `near`; these kill
`r-keep-1.5` and `r-arm-1.9` (compiled and run; see the addendum):

```rust
    /// **The keep stands at ε, not past it.** Iterates read 3ε, 1.2ε,
    /// 2ε, 3ε: the lowest, 1.2ε, is past ε and is not kept, and it reads
    /// undecided (within K·ε).
    #[test]
    fn a_state_just_past_eps_is_not_kept() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let e = band.zero();
        let sys = Scripted::new(&[3.0 * e, -1.2 * e, 2.0 * e, -3.0 * e]);
        let stopped = newton_refine(&sys, sys.start(), MarchTol::of(band))
            .expect_err("1.2 eps is past the tolerance");
        assert!(near(stopped.residual, 1.2 * e), "{stopped:?}");
        assert!(!stopped.certain(), "within K eps: {stopped:?}");
        let sys = Scripted::new(&[3.0 * e, -0.95 * e, 2.0 * e, -3.0 * e]);
        assert!(
            newton_refine(&sys, sys.start(), MarchTol::of(band)).is_ok(),
            "0.95 eps is within it"
        );
    }

    /// **The arm turns at K·ε.** Stalled at 9.5ε a state is undecided;
    /// at 10.5ε (K = 10) it is sign-certain.
    #[test]
    fn the_refusals_arm_turns_at_k_eps() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let e = band.zero();
        for (r, certain) in [(9.5, false), (10.5, true)] {
            let sys = Scripted::new(&[r * e, (r + 1.0) * e, (r + 2.0) * e]);
            let stopped = newton_refine(&sys, sys.start(), MarchTol::of(band)).unwrap_err();
            assert_eq!(stopped.certain(), certain, "{r} eps: {stopped:?}");
        }
    }
```

In `ssi::pose::tests`, a second guard on the margin. Under a margin of 4 the
subtraction `(3 + 2^-51) − (1 + 2^-52)` rounds and the assert panics on geometry a
user can write:

```rust
    #[test]
    fn a_piece_past_the_margin_reads_about_zero_without_panicking() {
        let lo = 1.0 + f64::EPSILON;
        let hi = 3.0 + 2.0 * f64::EPSILON;
        let a = Anchor::of([Point3::new(lo, 0.0, 0.0), Point3::new(hi, 0.0, 0.0)]);
        assert_eq!(a.offset().x, 0.0);
    }
```

The admitted-ε probe, appended to `tests/m5_pr7_ssi.rs`, uses that file's
`moved_plane_wall`, `wall_domain` and `band_at`. Under `world-coordinates` it
passes; that it passes is the finding:

```rust
#[test]
fn review_probe_seven_at_admitted_eps_plane_nurbs() {
    for eps in [1.4e-12_f64, 2.0e-12] {
        for d in [300.0, 520.0, 700.0, 900.0] {
            let (p, w) = moved_plane_wall(d);
            let dom = SsiDomain { center: Point3::new(0.5, d, 0.4 + d), ..wall_domain() };
            assert!(ssi::plane_nurbs_ssi(&p, &w, dom, band_at(eps)).is_ok(), "eps {eps:e} at {d}");
        }
    }
}
```

The spline-pair probe is `the_seven_rows_read_through_the_spline_pair_doors_…` with
its rows replaced by `(1.4e-12, 300/520/700/900), (2e-12, 520/900)`. Under
`world-coordinates` it fails at 520 m with `TubeNotOneArc { rungs: 20, cause:
Undecided }`.

## Addendum: the last runs

- **Slab mutants over every geom-brep row, slow set included**
  (`--ignore-default-filter`, minus my probes):
  - `r-slab-certain-refuses`: "3691 tests run: 3691 passed (4 slow)";
  - `r-slab-undecided-outside`: "3691 tests run: 3691 passed (4 slow)".

  With the 8,491 ci-profile rows above, this means no geom-brep row and no topo
  ci row reaches either arm (MINOR 2).
- **The three proposed rows**, appended to `ssi::march::tests` and
  `ssi::pose::tests` in my worktree and run with `--release -p geom-brep --lib`:
  - unmutated: 3 of 3 pass;
  - `r-keep-1.5`: `a_state_just_past_eps_is_not_kept` FAIL, the other two pass;
  - `r-arm-1.9`: `the_refusals_arm_turns_at_k_eps` FAIL, the other two pass;
  - `r-margin-4`: `a_piece_past_the_margin_reads_about_zero_without_panicking`
    FAIL, the other two pass.

  Each row kills exactly its own mutant.
