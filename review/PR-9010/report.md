# Review of PR 9010 — `rounding-pads-on-well-conditioned-formulas-are-deleted`

Frozen head `1ef47085bec4e0a914893dbf23617fdc2f0d5033` (my checkout was that
sha: `git rev-parse HEAD` printed it before anything else ran). Merge base
`2c357c9f08`, read in a second worktree with its own target dir. Head
target dir `/home/user/review-target`, base `/home/user/review-target-base`,
both built with the gate's profile env; `Compiling geom-brep`, `Compiling
topo`, `Compiling profile` seen in both build logs.

Isolation: I read no other review of this PR, no `analysis/` branch and no
PR comment. Nothing was glimpsed.

## VERDICT: NOT-MERGEABLE-AS-IS

Two demonstrated cases where the head returns a wrong DEFINITE answer and
the merge base refused, each contradicting a sentence of the PR body
("no definite verdict moved to the wrong side in any pose"; "reads finite
margins and builds"). Both are narrow (the first lives within about 20% of
the least admitted ε on poses spanning the box diagonal, the second at radii
of 1e308), and neither needs much code. Everything else I attacked held.

## Findings

### MAJOR

**M1. `crates/geom-brep/src/pair_section/torus.rs`, `sphere_gap`
(`st_critical_gap`): a bare reading on the wrong side of the band at the
least admitted ε. DEMONSTRATED. Confidence: sure.**
At `CAD_TOLERANCE_EPS=2e-13` (K 10, admitted: `EPS_MIN` is 1.97e-13) a
small torus near one corner of the session box against a sphere centred at
the opposite corner reads *definitely not tangent* where the exact gap is
1.2964e-13 m (inside ε), and reads *tangent* five ulps of the radius later
where the exact gap is 2.1441e-12 m (past Kε). The merge base refuses both
(`st_critical_gap_floor` escalates). Both centres, the whole torus and the
touch point are inside the box; the sphere's radius is 3288.8 m, so only its
patch near the torus is. The formula's `f64` value is off by 1.2 to 1.3
times the admission floor `16u·box` (1.776e-12 m), which is the whole
headroom `(K − 1)ε` at the least ε: `h = q·â` and the two norms round at
`|q|` ≈ 3300 m, the box's diagonal, and the admission rule counts sixteen
roundings at 1000 m. With axes exactly along a coordinate axis the same
scan stayed at 0.63 of the floor, so the general axis's dot product is what
carries it over.
- Pose (draw 71886 of the scan below; decimals round-trip): torus centre
  `(911.6075356141163, 978.1986651634198, 925.6903832434103)`, axis
  `(0.2565513377295314, -0.7689348997234725, 0.5855941692814582)`
  (`|axis| − 1 = −4.4e-18`), R `0.30413532287448963`, r
  `0.052573598748258225`; sphere centre `(-906.5343885736952,
  -980.6395686846333, -990.5192318823861)`, radius `3288.799257102058`
  (exact gap 1.2964e-13) and `3288.7992571020604` (exact gap 2.1441e-12).
  The exact gaps are the same to four digits whether the stored axis is
  normalised or taken as stored (`check1.py`, 80 digits).
- Command (the row is `review_demo_sphere_gap_reads_the_wrong_side_at_the_least_eps`
  in `zz_review_pads.rs.txt`, added as a module of `crates/geom-brep/tests/all.rs`):
  `CAD_TOLERANCE_EPS=2e-13 cargo nextest run --profile ci -p geom-brep --test all -E 'test(/review_demo_sphere_gap/)'`
- Head: `FAIL`; `rs 3288.799257102058: tangent Ok(false); st_coaxial:Positive,st_critical_gap:Positive,`
  and `rs 3288.7992571020604: tangent Ok(true); st_coaxial:Positive,st_critical_gap:Zero,`.
  Base: `PASS` (both `Err`, escalated on `st_critical_gap_floor`).
- All seven of the worst draws of the second scan are wrong both ways on
  the head and refused on the base. In three more of them (338722, 369388,
  375318), and in draw 388702 of the first scan (wrong one way), the torus
  and the touch point are also wholly inside the box (`where.py`). With ε at 1e-12 or more no pose I drew is wrong: the hole
  is ε below about 2.4e-13 with K 10.
- The class, not only this site: any bare decision whose chain rounds
  several times at a box-diagonal length can pass `16u·box`. The other
  sites I measured the same way stayed under it (`kc_sphere_tangency` at
  most 0.77 of the floor in 400,000 opposite-corner draws,
  `kt_apex_on_torus` 0.11), so I report only this one as falsified; whether
  the answer is the site's or the admission constant's is not mine to say.

**M2. `crates/geom-brep/tests/conic_sizes_are_decided.rs`,
`the_audits_open_sites_refuse_past_the_range` (audit #17's deleted block)
and `torus.rs`'s coaxial tube: the pose the block held now builds a wrong
answer on an infinite margin. DEMONSTRATED. Confidence: sure.**
The PR body says the pose (a sphere of radius 1.5e308 coaxial with a torus
of radii 1.7e308 and 1e308) "reads finite margins and builds". Replayed,
the head returns `Ok(Built(..))` with `stance: Coaxial { .., tube:
(Negative, MarginDiag(Value(inf, ..))) }, gap: Transverse` and `components:
Counted([])`: no section, decided on a margin of `inf` (`Vec2::new(R,
h).norm()` overflows, so `cut` is `−∞`). The torus's points stand from
0.7e308 to 2.7e308 from the common centre, so a sphere of 1.5e308 crosses
the tube in two circles; "no section" is wrong, and the crossing's mint
(`SectionError::Size`), which the deleted comment named as the backstop, is
never reached because no crossing is read. The base returns
`Err(Escalated(.. predicate: Some("st_coaxial_tube_floor"), margin:
Invalid))`. The radii mint through the real doors (`RingTorus::given` and
`Radius::given` refuse only a radius that is no finite length), so
`pair_section` is reachable with them without a fixture, though no body of
that size passes the session box. The row was deleted as pinning only the
charge; what it pinned was that this audit site does not answer past the
range. Command: `cargo nextest run --profile ci -p geom-brep --test all -E
'test(/review_audit17/)' --no-capture` (row `review_audit17_replayed`).

### MINOR

1. **PR body, "The gate" (and `scripts/gates/`): the figures are not the
   tree's.** The gate on the frozen head prints "758 sites, 252 in
   production code"; the list sums to 252 prod / 506 test on the head and
   272 / 507 on the base. The body says 284 → 264 and 508 → 507, lowers
   `implicit` 65 → 64 (the list: 56 → 55), names a
   `cover-kind-match.counts` edit that is not in the diff, and does not
   name the `conic-centre-reads.counts` edit that is. Confidence: sure.
2. **`crates/geom-brep/src/pair_section/ruling.rs:3038`, `past`: a
   hand-written `(1.0 − 1e-12)` / `(1.0 + 1e-12)` pad the sweep's hit list
   does not name.** It is production code (the test module starts at line
   3133), in a file this unit edits, of the kind the body lists as kept
   ("outward rounding of an `Interval` lane's bound, written by hand"),
   beside `pair_section::farthest` and `pcurve_cache::patch`, which it does
   list. The body's second pass says its production hits are three; this is
   a fourth, and the dated line added to
   `work/certread/hand-written-ulp-pads-stand-in-for-interval-arithmetic.md`
   omits it too. Confidence: sure.
3. **`crates/topo/src/solid_contain.rs`, `reach_margin`'s kept
   `rounding_charge(terms)`: no row reads it, and it is not filed.** With
   the charge multiplied by zero, all 5,005 rows of topo's `ci` profile pass
   at the default ε and at 1e-12, and the 51 `solid_contain::` rows with
   the slow ones. The body keeps it on an argument ("would expose that
   residual's own far-centre rounding, which is germ's re-posing") and names
   no row for that re-posing; it filed the same shape for the tilt beside
   it and not for this. Confidence: sure (the survival), likely (that it is
   owed a row).
4. **`crates/geom-brep/src/curve_pair/pose/window.rs`, `bent` and
   `along_b`: pads of the deleted kind are kept under a reason that covers
   one term.** The row the body cites
   (`the_half_width_covers_a_piece_one_ulp_wide_far_from_zero`) goes red
   without the `2ε·|m|` term, as claimed. With `up` made the identity and
   the skew's `16ε·(sa + |k|·sb)` zeroed instead, the only row that goes
   red in geom-brep's lib set at three ε is
   `window::rows::the_bend_term_bounds_its_real_value`, a row that pins
   only that `bent`'s `f64` value stands above the real one. `bent`'s
   `up::<6>` is seven ulps on a product of non-negative terms, the argument
   under which `height_fourth`'s `up::<16>` and `level_on`'s `up::<33>` went.
   Confidence: likely.
5. **No row of the unit reads a deleted site at a far-stated pose at the
   least admitted ε, and two that read far poses went.** M1 is invisible to
   every suite: the property row
   `seg::clear_of_circle_tests::a_segment_read_clear_of_a_circle_is_clear_of_it`
   is pinned to `Band::new(1e-12, 1e-11)` (five floors of headroom), and the
   battery ran at 1e-9 and 1e-12. The wrong-sign mutant below survives
   everything. Confidence: likely.

### NOTE

1. Two slow-set rows are red on the head at a non-default ε and are red
   identically on the merge base (same panic text and numbers):
   `pair_section::spline_implicit::node_rows::a_node_is_listed_and_carried_to_at_every_scale`
   at 1e-12 (it expects `Unaccounted` "as on main" and gets `Escalated ..
   ssi_tube_transversality_straddle`; I found no row under `work/` naming
   it), and
   `rest_rows::an_arc_that_dips_past_the_walls_rim_between_two_nodes_is_refused_at_limb_2`
   at 1e-6 (named by `work/green/main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c.md`).
   Not this PR's. Confidence: sure.
2. `ruling::Cell::new`: `lo <= e && e <= hi` and `lo < e && e < hi` are
   indistinguishable (the mutant passes 2,855 fast rows and 28 ruling,
   cylinder and cone rows). At a cut that *is* a turning point's constant
   the end's own value already is the extreme (`cos(0) = 1`, `cos(PI) =
   −1`, `sin(FRAC_PI_2) = 1` in `f64`, and an enclosure holding it at
   `Interval`), so "a turning point on a cut held by both cells" does no
   work; what matters is that each constant is a neighbour of the true
   point, which I checked by hand (`3·FRAC_PI_2` is 1.84e-16 under 3π/2,
   under one ulp of 8.9e-16). Confidence: sure.
3. `circle_roots::harmonic_roots_as`: the body's "read to `u` of a turn,
   and its arc is that times ρ (≤ `u·box`)" is loose: half an ulp of an
   angle in `[4, 8)` rad is `4u`, so the place of a root on a 1 km circle is
   4.4e-13 m at best, above ε at the least ε and inside the gap. No verdict
   follows from it that I could build. Confidence: likely.
4. `spline_implicit::bracket`: a point `at` within `2⁻³¹` of the window's
   narrower side of its edge along the gradient now returns `None` on the
   first doubling where the old step could have fitted. A zero or NaN
   narrower side falls back to `φ/g` exactly as the base did with a zero
   floor (`f64::max` drops the NaN); an infinite one returns `None`.
   Read only. Confidence: likely.
5. The battery and the tally in the body are not in the tree, and the meter
   "in `k_stats`'s classifier" is not either: nothing re-takes "newly
   refuses: none".

## Per claim

- **P1** FALSIFIED for `torus::sphere_gap` (M1). Stands (executed) for
  `cones::against_sphere`'s rows (0 wrong of about 3 million judged
  decisions at 2e-13; rounding at most 0.77 of the floor) and
  `cone_torus::apex_on_torus` (0 wrong; at most 0.11). Stands (executed
  end to end, no oracle on the cell readings) for the cylinders'
  discriminant and slope. Stands (read only) for the ruled cone's
  discriminants, the coaxial tube, `meridian` (it does take `h₀` and
  `offset` from `param_and_offset`), `CEILING_PAD`'s four uses (their
  readers divide a clearance by a ceiling; a few `u` relative moves
  nothing), `level_on`, `height_fourth`, `end_slack` and the two profile
  shortcuts. "Lengths read in the pose's own frame" overstates
  `RuledCylinders::gap`, which the pose reads off world coordinates through
  the common perpendicular (a quotient by the axes' sine) at its one
  constructor (`cylinders.rs:467`); the same `gap` decides the pose's own
  tangency rows bare, so the deletion loses nothing there.
- **P2** stands (read; one equivalent mutant executed, NOTE 2). The
  argument also holds at `Interval`, where `sweep_coverage` builds
  `Cell::<Interval>`.
- **P3** stands (read only), unsure. The deleted slack was `16u·|t|`, the
  root's representation, never a bound on its placement; `RayHit::pair`'s
  margin moves by up to 1.2e-11 m for a root 3,400 m along a ray, which is
  band-sized at ε 1e-12. I built no containment body for it.
- **P4** stands (read; the seed mutant goes red on the new row).
- **P5** partly falsified: MINOR 3 and 4. "It goes with U6" is a named
  unit of the plan in `work/oneround/site-rounding-charges-owed-a-re-posing.md`;
  "germ's re-posing" names no row. The five census corrections are in no
  file (Style 2).
- **P6** FALSIFIED at the least ε by M1 (a decided answer on the wrong
  side where the base refused). Otherwise stands (executed): cylinder
  pairs, 128,017 poses at each of 2e-13, 1e-12, 1e-9, 1e-6 on both trees: 0
  outcomes differ at the three larger ε; at 2e-13, 139 differ, 133 base
  escalations the head answers with two loops where the exact nest margin
  is past −Kε, 3 where it is in the gap, 3 escalations on another row.
  Cone × cylinder, 1,316 poses at 1e-12: 2 differ, both refusals on a
  sibling row (the family mostly refuses on both trees, so it is weak).
- **P7** stands (executed). On the cylinder pairs the sweep's recorded
  escalations rise 33% at 1e-12, 13% at 1e-9 and 3% at 1e-6 while its
  verdicts fall 5%, 3% and 1% (the total readings are level), and no
  outcome moved in 384,051 poses: the cost is subdivision, not a refusal a
  user sees.
- **P8** partly falsified: M2. The profile claim that the deleted row's
  regime "does not exist inside" the box is doubtful by inspection: the
  deleted row's circle (radius 1e3 about `(1500.3, −1700.7)`) has an arc
  inside the box (for example at polar angle 2.2, the point `(912, −892)`),
  so that pose restates in the box with its foot's rounding unchanged; I
  did not run it. The property rows pass at a `(2e-13, 2e-12)` band on
  three seeds.
- **P9** done. The body's four re-planted: the coaxial swing, `end_slack`'s
  bracket and the window seed each go red on the row named; `along_b`'s
  `2ε·|m|` goes red on its row at three ε. Mine: `Cell::new` strict
  (survives, equivalent); the cylinders' discriminant pad restored with the
  wrong sign (survives 2,855 rows at each of three ε and 395 slow rows);
  `reach_margin`'s kept charge deleted (survives, MINOR 3); `up` as the
  identity with the skew's `16ε` zeroed (one row red, MINOR 4). The tilt
  survivor is filed (`work/inside/no-row-reads-the-reach-margins-tilt.md`;
  `work.py lint` passes).
- **P10** stands (executed) for the tree: no file of `geom-core` is in the
  diff, no added line names a `running` door, `rounding_charge`, `EPSILON`
  or `next_up`; 272 → 252. The body's own figures are wrong (MINOR 1).
- **P11** partly falsified: MINOR 2. My sweep (`sweep.py`: relative
  factors, `next_up`/`next_down`, literals of 1e-9 and below, `powi` of −30
  and below, `max` with a tiny floor, named `ULP`/`HAIR`/`PAD` constants)
  found no other production site in the unit's files.
- **P12** executed; see "The run".

## Spec deviations

Reported in the body: the sites kept against the row's list; four cone rows
where the census lists two; `census.rs` left out; `ConeDecision::floor` and
`Ring::size` deleted. SILENT: the `conic-centre-reads.counts` edit; that
`each_term_of_the_root_slack_decides_a_pose` gained a premise (`zero <
full`) is reported, its `max(t.noise)` is reported.

## The run

`test (kernel)` on the frozen head, step by step: scope `-p geom-brep -p
profile -p topo -p test-utils -p gate-features`; build; default ε, 8,456
run and 1,383 skipped, green; ε 1e-6 and 1e-12 over the three packages,
8,339 run each, green; doc-tests ran (`cargo test --doc`, eight result
lines, all ok); slow-set name check green. It did not run: the slow set
(its own job, at the default ε only), and the gated suites its
`TEST_FILTER` leaves out (fifteen modules of geom-brep's lib, ten of its
`all`, four of profile's, sixteen of topo's). `slow set`: 112 rows at the
default ε, two red, both
`curve_pair::pose::window::oracle` rows. On the merge base, with
`CAD_FUZZ_SEED=0x33c22a3d5023314b`, both are red with byte-identical text
(only the nextest run id differs), and over ten more seeds the fuzz row's
output is identical on both trees (red on seeds 1, 5, 7 on both). They are
held by `work/green/main-red-the-window-oracles-pinned-red-reads-radius-as-a-size.md`
and `work/green/main-red-the-window-oracle-fuzzer-is-red-at-random-seeds-at-every-eps-since-7131.md`.
`gate ok` is red through them alone. I did not read the separate "closure
tests (outside the gate)" job's log (it is green).
Run locally on the head: the slow set's 112 rows at 1e-12 and at 1e-6 (one
further red each, both the base's, NOTE 1); the gated suites, 306 rows at
the default ε and at 1e-12, green.

## Style

Questions exercised: Q1 (the prose sweep and a constants sweep over the
touched files), Q2, Q3, Q4, Q5 (the PR body against the tree), Q6, Q7. **Q8
was not exercised to its letter**: I read `ruling.rs` to line 260 and the
regions around each edit, `cones.rs`'s `against_sphere` and `carrier`,
`torus.rs`'s pose and gap, `spline_implicit::bracket`, and no file end to
end.

1. `crates/geom-brep/src/pair_section/ruling.rs:170-175` (`Iv`'s doc): "at
   `f64` each reading is widened by its rounding in the `f64` lane's sense
   (`rounding_charge`)" is now true of the root and the meetings and false
   of the discriminant and its slope. The doc rotted; the code is as the
   unit meant. (Q4) sure.
2. `work/oneround/site-rounding-charges-owed-a-re-posing.md` has a
   "Corrections to the census, from the units so far" list and this PR does
   not touch it; the unit's own row still lists `circle_sphere_harmonic`'s
   chain, `window`, `DEFECT_ROUNDING` and `reach_margin` among what goes.
   After the merge the five corrections live only in a PR body. Disclosed,
   unscheduled. (Q6) sure.
3. `circle_sphere_rows.rs`, `SlackTerms`: "Restated here only to pose the
   pin rows" is a test-side copy of the door's slack formula, edited by
   hand in step with it (the angle term went from both). The class is a
   production formula restated in its row; `circle_roots`'s other rows are
   where I would look next. (Q1, Q2) likely.
4. `solid_contain.rs:3843` and `:4786`: the torus arm now passes
   `T::zero()` through the slack channel (`push(t, T::zero(), ..)`,
   `slack: lower(T::zero())`). A field that is a constant for one arm reads
   as a removal stopped halfway. (Q7) likely.
5. `crates/profile/src/seg.rs`, `fine_band`'s doc: "where a computed
   point's rounding at `10⁶` m out passes the band's room". After this
   diff no row draws anything `10⁶` m out. (Q4) likely.
6. `seg.rs`, `a_segment_read_clear_of_a_circle_is_clear_of_it`: the note
   "with the foot's charge cut to a sixteenth, the second family reds it"
   went and nothing replaces it. The "tiny circle" family is kept with its
   floor of fires, and I know of no mutant that reds it now. (Q3) unsure.
7. `spline_implicit.rs`, `BRACKET_SEED`: "reaches the window's width well
   inside `BRACKET_DOUBLINGS`" ties −32 to 64 in prose only. (Q6) likely.
8. `ruling.rs`, `Cell::new`'s doc: "Each turning point is held as an `f64`
   neighbour of it" is an invariant no row or assertion holds (it is true
   by arithmetic today). (Q2) likely.
9. The literal ladder `1.0 ± 1e-12` stands in `ruling.rs:3038`,
   `pair_section.rs:3278` and `pcurve_cache/patch.rs:286` with no home and
   no sentence admitting the copies. (Q1, the constants grep) sure.
10. `torus.rs`: `st_coaxial_tube` keeps a `_floor` row for a geometric
    swing while every sibling's `_floor` row (which meant rounding) went;
    one suffix now means one thing here and meant another a line away.
    (Q7) unsure.
11. The PR body argues each deletion at length and the two that are wrong
    (M1's "lengths of the pose's own size", M2's "finite margins") are
    argued in the same register as those that hold; a reader cannot tell
    which were measured. (Q2) likely.
12. `window.rs:410-417`, `along_b`'s doc: "The rest is f64 arithmetic,
    raised past its rounding (`up`)" is the sentence the unit's principle
    retires, kept verbatim beside the deleted `height_fourth` one. (Q4)
    likely.
13. `the_bend_term_bounds_its_real_value` asserts an `f64` value stands
    above the real one, the kind of row this PR re-stated for the ring
    floor (`a_ring_a_float_from_fat_keeps_its_floor`); one was re-stated
    and its sibling left. (Q4, sibling sweep) likely.

## Rubric

- Idiom and structure: **4**. The deletions are clean and the dead API went
  with them (`read_across`, `ConeDecision::floor`, `Ring::size`); Style 4
  and 10 are the leftovers.
- Test quality: **2**. The kept charges are pinned by rows that do go red,
  but no row reads a deleted site at the edge of the admitted range, a
  wrong-sign pad passes every row, and the audit row was deleted over a
  pose that now answers wrongly.
- Doc and comment honesty: **2**. The code comments were kept in step; the
  PR body's gate figures, "finite margins", "no definite verdict moved" and
  the profile "regime does not exist" are each wrong or unchecked.

## What I executed and what I only read

Executed (probe source `zz_review_pads.rs.txt`, a module of
`crates/geom-brep/tests/all.rs`; oracle `oracle.py`, 60-digit `mpmath` on
the stored bits, each decision read from a `k_stats::Bracket`):
- cone × sphere, sphere × torus and apex-on-torus at ε 2e-13: 218,328 poses
  over scales 1 to 1000 m (0 wrong), then 1,203,722 poses at the box's
  corners (0 wrong);
- uncensored rounding scans at ε 1e-9 (every decision escalates and carries
  its `f64` margin): 943,839 corner poses, 200,402 opposite-corner
  sphere × torus poses with exact axes, 333,363 with general axes, 400,000
  opposite-corner cone × sphere poses; replays of the twelve worst on both
  trees over a one-ulp radius ladder;
- cylinder pairs, 128,017 poses × 4 ε × 2 trees (`cmp.py`, `dcheck.py`);
  cone × cylinder, 1,316 poses × 2 trees;
- the window oracle rows at CI's seed and ten more, both trees; the slow
  set's 112 rows at 1e-12 and 1e-6 and the 306 gated rows at two ε, head;
  the two extra reds on the base;
- nine mutants (P9); the rounding gate and three sibling gates on the
  head; `work.py lint`; the audit replay on both trees; the profile
  property rows at a `(2e-13, 2e-12)` band, three seeds.

Read only: P2's arithmetic, P3, P4's bracket argument, the `CEILING_PAD`
readers, `meridian`, `level_on`, `end_slack`, the profile shortcuts, the
hosted logs, `docs/prompts/reviewer-style-lane.md`, the unit's row, the
"Float rounding" section and the three DESIGN clauses, the principle on
`origin/oneround/ev-no-rounding-bound`.

## Rows the fix pass can lift

Both are in `zz_review_pads.rs.txt` as written and run:
`review_demo_sphere_gap_reads_the_wrong_side_at_the_least_eps` (M1; needs
`CAD_TOLERANCE_EPS=2e-13`, asserts the band's zero) and
`review_audit17_replayed` (M2; it prints, and wants the deleted block's
assertion or its successor).
