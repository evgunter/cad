CODING OF REVIEWER A vs REVIEWER B (PR 8033, head ffec9dcd47). Only the two review files were read.

1. FINDINGS (one row per distinct finding; "DEM" = demonstrated by execution, "INSP" = by inspection, "-" = not raised)
# | finding | coding | A label/severity | B label/severity | class | A | B
1 | chords.rs:948 unit row red at eps 1e-12 (new line fixture 2.0e-10 off the cylinder; mint refuses before the assertion) | UNILATERAL-B | - (verdict says "No MAJOR"; never names the row) | M1 MAJOR | code (test fixture; see 6a) | - | DEM (hosted red job + local repro; passes at 1e-9, 1e-6)
2 | control-window-one-off mutant survives the new rows | BILATERAL | MINOR | MINOR (m1 part) | test-gap | DEM | DEM
3 | reversed span-chunk mutant survives; search row's "Breaks if ... another span" is false | BILATERAL | MINOR + S3 "sure" | MINOR (m1 part) + rubric | test-gap + doc | DEM | DEM
4 | open-for-closed overlap mutant survives (split from B m1) | UNILATERAL-B; A contradicts | claim 1/9: survives but "equivalent", not a finding | MINOR (m1 part) | test-gap | (saw survival, ruled equivalent) | DEM
5 | cylinder/cone v axis read off first stretch survives the new rows (split from B m1) | UNILATERAL-B; A contradicts | claim 9: "first stretch only goes red" | MINOR (m1 part) | test-gap | (reports it red) | DEM
6 | every fixture / search draw is a uniform non-rational cubic | BILATERAL | style S5 "sure" | MINOR (m1 part) | test-gap | INSP | DEM (via mutants)
7 | search row accepts ThroughSingularSet with no floor on answers | BILATERAL | style S4 "likely" (+ claim 6: about half refuse) | m2 MINOR | test-gap | INSP (refusal rate measured, vacuous pass not shown) | DEM (0/96 answer under mutant, still passes)
8 | equatorial / 45-degree quarter-parallel refused ThroughSingularSet, surfaced as SphereTrimShape ThroughPole (false type) | UNILATERAL-B | - (claim 6 "CORRECTED/UNBUILT", no such content) | m3 MINOR | contract-API | - | DEM at the bound; no body built
9 | geom::span_speed_upper_bounds has no row of its own in geom | UNILATERAL-A | MINOR | - | test-gap | INSP | -
10 | tracker filing titled "up to 1.6x", body shows 7.9x | UNILATERAL-B | - | N1 NOTE | doc | - | INSP
11 | net_stretches rebuilds the whole net's pieces per ask, unmemoised | BILATERAL | style S8 "unsure" (+ claim 7) | N2 NOTE (+ rubric) | code (perf) | DEM (timed) | DEM (timed)
12 | large-scale boolean exhausts memory; a_loops_edges..._at_every_scale does not complete (not this unit) | BILATERAL (low confidence, 6b) | NOTE | N3 NOTE + claim 14 (hosted cancelled at 6 h in that row) | code (upstream) | DEM (dmesg OOM, both trees) | DEM (killed past 5 GB)
13 | reviewer's random-net probe is worth keeping as a slow row | BILATERAL | NOTE | closing remark, unlabelled | test-gap | DEM (kills both survivors) | DEM (reds all 8 mutants)
14 | per-patch digests owed by the unit were replaced, silently | UNILATERAL-A; B contradicts ("SILENT: none found") | spec-deviation list, no severity | - | claim / test-gap | INSP | -
15 | rows run at eps 1e-9 only / other eps and sets not run (PR-reported) | BILATERAL | spec-deviation list, no severity | spec-deviation list + claim 13 | test-gap / claim | INSP | INSP
16 | doc says None where the statement refuses, but a poisoned piece gives Some(NaN) | UNILATERAL-A; B contradicts ("None iff the whole statement refuses") | style S6 "likely" + claim 2 correction | - | doc | INSP | -
17 | the `% != 0` guard cannot fire | BILATERAL | S6 / claim 2 | style "sure" | code (dead guard) | INSP | INSP
18 | span_speed_upper_bounds re-spells length_upper_bound's span/chunk pairing | BILATERAL | style S1 "sure" | style "sure" | code (dup) | INSP | INSP
19 | raw-net window box in speed.rs duplicates the existing per-span restriction (pcurve_cache/projected) | BILATERAL (6f) | style S2 "likely" | style "likely" | code (dup) | INSP | INSP
20 | lever selector closures take an unused chart with unreachable!; Net accepted where never given | BILATERAL | style S7 "likely" | style "likely" + rubric | code (structure) | INSP | INSP
21 | net_stretches empty branch returns NetUnbounded (mislabelled, unreachable) | BILATERAL | style S9 "unsure" | style "unsure" | code (naming) | INSP | INSP
22 | doc makes the closed overlap sound necessary when open is equally sound | UNILATERAL-A | style S9 second half, "unsure" | - | doc | INSP | -
23 | chords.rs test doc "and so does a spline chart's form" reads oddly | UNILATERAL-A | style S10 "unsure" | - | doc | INSP | -
24 | reach row's sampled azimuth differences are not angle-wrapped | BILATERAL (split from B's sampler item) | style S11 "unsure" | style "sure", parenthetical | test code | INSP | INSP
25 | umbrella row says delta 2e-2 to 2e-4; wall_probes asserts 2e-4 only, no CI default row runs it | UNILATERAL-A | style S12 "unsure" | - | doc / claim | INSP | -
26 | speed_net_rows sampled/image/charts copy speed_rows token for token | UNILATERAL-B | - | style "sure" | test code (dup) | - | INSP
27 | third and fourth hand-rolled speed samplers (reach_probes, trimmed.rs:5109) (split from 24) | UNILATERAL-B | - | style "sure" | test code (dup) | - | INSP
28 | spline_section_trims ball/DELTAS copy quadric_pair_sections; ball inlined a third time | UNILATERAL-B | - | style "sure" | test code (dup) | - | INSP
29 | speed.rs:12-16 lists "two decisions at f64"; the overlap filter is an unlisted third | UNILATERAL-B | - | style "likely" | doc | - | INSP
30 | types.rs:729 ThroughPole doc says "closed-form"; :1084 sentence made false by m3 | UNILATERAL-B | - | style "likely" | doc | - | INSP
31 | chords.rs:945 doc line unwrapped at 118 columns | UNILATERAL-B | - | style "sure" | doc (format) | - | INSP
32 | RING_SLACK measurement sits at the claim site, "nothing owed" (non-defect) | UNILATERAL-B | - | style "sure" | none | - | INSP
33 | chords unit row carries two unrelated fixtures under one "and" name | UNILATERAL-B | - | style "likely" (taste) | test structure | - | INSP

2. COUNTS
- Bilateral: 14 (rows 2, 3, 6, 7, 11, 12, 13, 15, 17, 18, 19, 20, 21, 24).
- Unilateral-A: 6 = MAJOR 0, MINOR 1 (row 9), NOTE 0, style 4 (16, 22, 23, 25), unlabelled spec deviation 1 (14).
- Unilateral-B: 13 = MAJOR 1 (row 1), MINOR 3 (4, 5, 8; rows 4 and 5 are splits of m1), NOTE 1 (10), style 8 (26-33; row 32 is a non-defect).
- Severity divergences on bilateral findings: 3. Rows 6 and 7 are A style vs B MINOR; row 11 is A style vs B NOTE.
- Label-only differences: row 13 (A NOTE vs B unlabelled remark); row 24 (A "unsure" vs B "sure").
- Contradictions noted: rows 4, 5, 14, 16. Row 2 has a factual divergence (see 6d).

3. CLAIMS
1 | A HELD (executed, 44,006 asks, 0 violations) | B HELD (executed, 50,412 asks, 0 under) | agree
2 | A HELD by inspection, two doc corrections | B HELD (executed + read), asserts "None iff" | ruling agrees; None/NaN detail contradicts (row 16)
3 | A HELD (executed; mesh differential, sweep meshing not run) | B HELD (executed; mesh and sweep digests) | agree
4 | A HELD by inspection | B HELD (read) | agree
5 | A HELD (executed; ball x cylinder incl. scaled; donut rod refused upstream) | B HELD on what builds (executed, nine bodies) | agree, both qualified
6 | A CORRECTED/UNBUILT (no body; 8% of asks refuse) | B CORRECTED (m3, false ThroughPole type) | same label, different content
7 | A MEASURED, linear, no worse than old read | B measured, linear, no worse than old read | agree
8 | A NOT REPRODUCED | B NOT REPRODUCED (read only; points to N1) | agree
9 | A Mostly HELD (two surviving mutants) | B PARTLY FALSIFIED (M1, m1, m2) | DISAGREE
10 | A HELD (teapot row not run by A) | B HELD (teapot row run, PASS 360 s) | agree
11 | A no further whole-net lower distance found | B HELD as far as searched, not exhaustive | agree
12 | A HELD | B HELD but N1 | agree, B adds a note
13 | A Mostly true | B true where checked; undisclosed-eps gap is where M1 sits | broadly agree
14 | A lists CI reds; app and mesh budget meter still in progress | B lists the same reds, plus app red on M1 then cancelled at 6 h, budget meter cancelled, one time-bar fail | partial: differ on the app job (A saw no result)
15 | A nothing further | B nothing further | agree

4. VERDICTS AND RUBRIC
- A: APPROVE-WITH-FIXES, "No MAJOR". Idiom/structure 4, Test quality 3, Doc/comment honesty 4.
- B: NOT-MERGEABLE-AS-IS (narrowly, on M1; APPROVE-WITH-FIXES once the fixture is cured). Idiom/structure 4, Test quality 2, Doc/comment honesty 4.
- Verdicts differ. Rubric differs by one point on Test quality only.

5. TALLY CANDIDATES
- One: row 1, B's M1 (unilateral-B).
  (a) Raised as MAJOR by B. A never mentions the row or any 1e-12 failure of the unit's rows; A's CI section records the app job as still in progress.
  (b) Class is a defect in the unit's own test code (fixture), not doc-only or claim-only. See 6a for the caveat.
  (c) One defect. B's row 33 and B's "other eps not run" remark point at it but are coded separately; A's row 15 entry is the non-execution gap, not the red row.
  (d) Demonstrated: hosted red job 143500846099 and a local reproduction at 1e-12, passing at 1e-9 and 1e-6.
- A direction: none. A raised no MAJOR.

6. NOT CODED CONFIDENTLY
a. Row 1 class. The instrument lists code / test-gap / contract-API. M1 is a broken test fixture (a red row), not a production defect (B says none was found) and not a coverage gap. I coded it "code (test fixture)" and so in the tally; a reading that limits "code" to production code would exclude it.
b. Row 12. A's NOTE is an OOM of one named row on both trees; B's N3 is a x100 body exhausting memory in the boolean, and B separately names the same row as where hosted was cancelled. I merged them as one upstream defect by inference. A also reports its own pose at scale 1e3 meshing on all six ops. If split, that is one more unilateral NOTE each way (the row-name mention stays bilateral).
c. Row 4. Both saw the open-overlap mutant survive; A rules it equivalent (no defect), B counts it against the rows. Coded unilateral-B with a contradiction; it could be read as bilateral with opposite interpretations. MINOR, so no tally effect.
d. Rows 2 and 5. A says the window mutant survives every committed row; B says an older speed_rows row reds on it. A says a first-stretch mutant goes red; B says a v-axis first-stretch mutant survives the three new rows. These may be different mutants or different row sets; I cannot tell without the code.
e. Claim 6 / row 8. A rules "CORRECTED" but states only that no body was built and the refusal rates; it never says the type is false. Coded unilateral-B.
f. Row 19. A names net_span_box / image_controls_over, B names FrameBox / piece_controls; matched as the same duplication by description only.
g. Rows 14 and 15 carry no severity (spec-deviation lists). A's third deviation line (sweep meshing, tess-budget sweep, other eps "REPORTED not run") is folded into row 15.
h. Not coded as findings (unlabelled observations):
   - A: a rod through a donut's inner side is refused InteriorLoopGuard on every op, while B meshed a tilted rod through the tube's inner side (poses may differ).
   - A: seam crossing not verified.
   - B: handle drawn apart, disclosed and filed P1.
   - B: fast-set time-bar fail on a sweep row (2.4 s).
   - B: process note that one of its mutants was found left applied and restored.
i. Claim 14. The two name the three-eps kernel red differently (A "ruled_region", B "topo a_cones_circle_legs..."); counts match (five), identity unconfirmed.
