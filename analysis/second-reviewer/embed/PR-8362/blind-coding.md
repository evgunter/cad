# Blind coding: PR 8362, reports A and B, under DUAL-REVIEW-PROTOCOL rule 6

**Inputs read.** `A.md` and `B.md` in this directory, and rules 5 and 6 of
`/home/user/cad/docs/DUAL-REVIEW-PROTOCOL.md`. Nothing else: no other file
of this analysis tree, no code, no git history. No attempt was made to
attribute either report.

**Coding conventions.** One row per underlying defect (rule 6c). A numbered
item that bundles separate defects is split (A's M4 and B's m2 into four
mutants; A's M7 and M8 into two rows each; B's m4 into two; B's m8 into six
sentences). A style item or spec deviation that restates a MINOR or NOTE of
the same report is folded into that row. "In A" / "In B" give the item ids
and the severity the report itself gave; "unlabelled" means the report
raised it outside its MAJOR/MINOR/NOTE/style sections (verdict preamble,
the Claims walk, the mutant list or the timings). BILATERAL means both
reports mention the defect at any severity, in passing included.
"demonstrated" means the report ran something that showed it (a red probe,
a surviving mutant, a measured value, a red CI row); "inspection" means it
was raised by reading, the report's own label taking precedence where it
gives one. Class is one of code / test-gap / contract-API /
doc-or-claim-only / observational.

## 1. Findings table

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---------|------|------|--------|-------|--------|--------|
| 1 | "One verdict turned" is wrong: two pinned verdicts turned (6 and 10 periods); repeated in the PR body and three or four rows | M1 MINOR | m1 MINOR | BILATERAL (same severity) | doc-or-claim-only | demonstrated (probe p3 under mutant A7) | demonstrated (probe under mutant a7) |
| 2 | The certified zero guards one reader only; sibling "zero by structure" readers read bounds alone (`Pcurve::stretched`, `cover.rs:1585`, `link.rs:4178`; A adds `clearance::monotone_axes`; B adds `chart_region.rs:2726`, `geom/curves.rs:241`, `spline/weights.rs:95`); none filed | M2 MINOR (+S1 tail) | m4 MINOR (+S15) | BILATERAL (same severity) | code (A: code and contract) | demonstrated (probe p5: `stretched` true where `coordinate_line` false); other siblings by inspection | inspection (self-labelled) |
| 3 | Inside `coordinate_line` the held value `c` and the rate are not asked for certification: an image whose held `c` is uncertified holds a line | not mentioned (N7 covers the zeros a, b, l only) | m4 last sentence, MINOR | UNILATERAL-B | code | n/a | demonstrated (probe) |
| 4 | `Dual::is_uncertified` reads the value channel only; a certified-0 value with an uncertified `[0,0]` derivative is read as a structural zero | M3 MINOR (+S2, N7) | m3 MINOR (+claim 2) | BILATERAL (same severity) | code (A: code and contract) | demonstrated (probe p4) | demonstrated (probe) |
| 5 | Surviving mutant: `lift_run_way` answers `InRun` where a sign is not shown; no author row has a zero or straddling rate | M4 (mutant M1) MINOR | m2 (b1) MINOR | BILATERAL (same severity) | test-gap | demonstrated (survives author rows; red on p7 only) | demonstrated (survives 85 rows; probe shows head reads `Reverses`) |
| 6 | Surviving mutant: `enclosure()` drops `entering`; the author row's premise excludes the failing mode | M4 (mutant M5) MINOR (+S10) | m2 (b5) MINOR | BILATERAL (same severity) | test-gap | demonstrated (survives; red on p8 only) | demonstrated (survives) |
| 7 | Surviving mutant: the `SingularJoints` length check removed; no row pins the panic | M4 (mutant M3) MINOR | m2 (b3) MINOR | BILATERAL (same severity) | test-gap | demonstrated (survives everything) | demonstrated (survives; own `should_panic` probe is the only catch) |
| 8 | Surviving mutant: `Sym::is_uncertified` answers `false`; no row exercises `Sym` | M4 (mutant M6) MINOR | m2 (b6) MINOR | BILATERAL (same severity) | test-gap | demonstrated (survives) | demonstrated (survives) |
| 9 | The "`singular_joints` empty" mutant is caught by the sweep octant row alone (A: "no topo row") | mutant list (M2), unlabelled | mutant list (b2) and claim 8, unlabelled | BILATERAL (in passing, both unlabelled) | test-gap (thin, not a survivor) | demonstrated (mutant red on one row) | demonstrated (mutant red on one row) |
| 10 | The length check is loud only on some lifts: `runs` on a one-row lift takes a seven-entry set and answers `Ok`, so `runs`' "# Panics" doc is false; `SingularJoints` is `Clone` and tied to its lift by length alone | M5 MINOR (+S4) | m8 4th sentence MINOR (+claim 4) | BILATERAL (same severity; class differs) | contract-API per A ("contract and doc"); doc-only per B | demonstrated (probe p1) | demonstrated (probe: seven flags, `Ok(1)`) |
| 11 | `Joint::point` doc false: at a `Singular` joint between a column and a row the point is the meet; `corner()` never asks the incidence that `kind()` asks | M6 MINOR (+S11) | m8 1st sentence MINOR (+S2 style, sure) | BILATERAL (same severity) | doc-or-claim-only (B's S2 frames the cause as code structure) | demonstrated (probe p2, stated lift) | demonstrated (probe, stated rows) |
| 12 | `JointKind` doc "never off a value" is false: `InRun` against `Reverses` is a proved sign of a rate | M7 MINOR (+S11) | m8 2nd sentence MINOR | BILATERAL (same severity) | doc-or-claim-only | inspection (self-labelled; cites p7) | inspection |
| 13 | `Reverses` also covers "way not shown" (A: the doc's "for either" reads as "neither"; B: the variant names a not-shown way too) | M7 last sentence MINOR | S5 style (likely) | BILATERAL (MINOR vs style) | doc-or-claim-only | inspection (behaviour shown by p7) | inspection (behaviour shown by the b1 probe) |
| 14 | `JointKind::InRun` doc "two images of one line": the code compares the axis, never the value | not mentioned as a doc defect (see row 15) | m8 3rd sentence MINOR | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 15 | Undisclosed spec deviation: "one run, its line the enclosure of its members' stated lines" is not built; `HeldRun` has no run line | SD2 (+N2) | Spec deviations "not reported" (+claim 3) | BILATERAL (both as spec deviation) | contract-API (spec) | inspection | inspection |
| 16 | `Real::is_uncertified` doc ("did the expression leave its domain somewhere?") is false at an `f64` NaN | not mentioned | m8 5th sentence MINOR (+S1) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 17 | `Joint<Interval>::enclosure` doc claims a reader; no production code calls it, and `Corner`/`Singular`/`Unheld` have no production reader (built ahead of use) | not mentioned | m8 6th sentence MINOR (+S4 style, sure) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 18 | The new breaks are inert in production: `trim_rectangle`'s `held` regroups by axis and exact value, and `rectangle_patch` gates on iso variants, so the pole and reversal breaks are exercised by pins only | M8 first half MINOR (+N2, S5) | n1 NOTE (+claim 3) | BILATERAL (MINOR vs NOTE) | code | inspection | demonstrated (probe: flagged pole == unflagged at three starts) |
| 19 | `singular_joints` adds a refusal main did not raise: its `Indeterminate` becomes a `QuadratureUnsupported` with no recourse | M8 second half MINOR (+SD1) | n2 NOTE (+claim 4, S14) | BILATERAL (MINOR vs NOTE) | code | the `Err` demonstrated by probe (test-only reach); production reach by inspection | the `Err` demonstrated by probe (octant at a band holding sqrt 2); reach by inspection |
| 20 | `singular_joints`' structural shortcut (all-off where `singular_points` is empty) is not the walk's reading on a spline chart whose `u` reach is under the band | not mentioned | m5 MINOR | UNILATERAL-B | code | n/a | inspection (self-labelled) |
| 21 | At the symbolic scalar a cylinder ruling holds no line (the 82 images), so the lift's reading differs by scalar; nothing pins or files it for the lift | N5 NOTE | m6 MINOR (+claim 12) | BILATERAL (NOTE vs MINOR) | contract-API | inspection | inspection (self-labelled) |
| 22 | "`PcurveCache::certify`, the only constructor of a stored row" is false (`stretched`, `mirrored_v`, `restated`, `certify_fitted/general/projected`) | not mentioned | m7 MINOR | UNILATERAL-B | doc-or-claim-only | n/a | inspection (self-labelled) |
| 23 | `chart_region` takes the meet for an image's own end and checks the gap nowhere | N4 NOTE | claim 6, unlabelled | BILATERAL (NOTE vs in passing) | observational | inspection | inspection |
| 24 | The sweep row's "bit for bit" equalities compare `Lift::joint` with the accessors it is built from (identities) | N6 NOTE (+S9) | claim 8 and rubric, unlabelled | BILATERAL (NOTE vs in passing) | test-gap | inspection | inspection |
| 25 | `bodies()` uses `filter_map(.ok())`: a pose that stops building drops silently | N6 NOTE (+S9) | S11 style (sure) (+claim 8) | BILATERAL (NOTE vs style) | test-gap | inspection | inspection |
| 26 | `is_uncertified` has the wrong home and adds one more "certified" vocabulary; `SpanLocate::plain_constant` answering `None` is the one home | S1, S3 style (likely) (+N7) | S1 style (likely) | BILATERAL (same severity) | contract-API | inspection | inspection |
| 27 | `quad_lane.rs:1687` `unreachable!` on `arriving == None` rests on an upstream winding check | S6 style (likely) | not mentioned | UNILATERAL-A | code | inspection | n/a |
| 28 | `chart_region.rs:2703` iso arm left as `unreachable!` after the early return | S7 style (unsure) | S8 style (unsure) (+S14) | BILATERAL (same severity) | code | inspection | inspection |
| 29 | `quad_lane` tests repeat `off(lift.rows().len())` at nine sites, with brace-wrapped blocks; `off()` duplicated in `joint_kind_rows.rs` | S8 style (sure, taste) | not mentioned | UNILATERAL-A | code (test style) | inspection | n/a |
| 30 | `trim_rectangle`'s doc ("grouped into runs on one held axis there are exactly four") is stale | S12 style (likely) | not mentioned | UNILATERAL-A | doc-or-claim-only | inspection | n/a |
| 31 | A one-row closed loop's joint is to itself and reads `InRun` | S13 style (unsure) (+N2) | claim 3, recorded as behaviour, no defect stated | BILATERAL (style vs in passing) | observational | demonstrated (probe p9) | demonstrated (probe) |
| 32 | The `work/select` filing says "Read, not measured" in its header, then labels a section "(measured)" | S14 style (unsure) | not mentioned | UNILATERAL-A | doc-or-claim-only | inspection | n/a |
| 33 | Disclosed spec deviation: `coordinate_line` landed from another PR instead of widening `held_line` (B adds: the certified zero added) | SD3 | Spec deviations "reported" | BILATERAL | observational | inspection | inspection |
| 34 | Spec deviation: kinds `Reverses` and `Unjoined` beyond the spec's four (called an improvement) | SD4 | not mentioned | UNILATERAL-A | observational | inspection | n/a |
| 35 | Undisclosed spec deviation: "each is measured before and after" was done for `quad_lane` and `chart_region` only; three other files were dispositioned by reading | not mentioned | Spec deviations "not reported" | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 36 | Hosted CI `test (kernel)` is red on a row outside the diff (main's red, disclosed), and its filing's title says "green on the hosted kernel job" | verdict preamble (a), unlabelled | not mentioned (claim 9 confirms "the two topo guards" red on both trees locally) | UNILATERAL-A | doc-or-claim-only | demonstrated (red CI row) | n/a |
| 37 | Hosted CI `corrupt input (release)` is red: a random-seed fuzzer row panicked at `pcurves/site.rs:407`, outside the diff; not reproduced, not attributed | verdict preamble (b), unlabelled | not mentioned | UNILATERAL-A | observational (unattributed) | red CI row observed; not reproduced | n/a |
| 38 | Moving the meet row to the slow set is right on time, and costs the fast gate its built-body corners (B adds: 0.52–0.56 s here against the PR's 0.35–0.37 s) | Timings, unlabelled | n3 NOTE (+claim 9) | BILATERAL (in passing vs NOTE) | observational | demonstrated (timed x3, 0.41 s) | demonstrated (timed x3) |
| 39 | The PR body lists sweep's reds without names, so they could not be run on both trees | not mentioned | n4 NOTE | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 40 | The tour walk's "87 lines equal" says little about the unit: it asks at `f64`, where `is_uncertified` is constant `false` | not mentioned (tour listed as read-only) | n5 NOTE | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 41 | The PR's `held_line` caller list is off by one: `replace_face::iso_image_row` matches the variant and does not call it | not mentioned | claim 1, unlabelled | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 42 | A third joint reader (`mesh/walk.rs:1116`) beside the two the charttail row names; `Body::loop_lift` is a door the PR's pattern cannot match | not mentioned | claim 10, unlabelled | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 43 | The SELECT filing is P3 where `work/README.md` puts "two implementations of one logic" at P1 (unsure) | not mentioned | claim 12, unlabelled | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 44 | A second `Joint` type in the crate; `lift.joint(i, s)` beside `body.joint(he)` return different things | not mentioned | S3 style (sure) | UNILATERAL-B | contract-API | n/a | inspection |
| 45 | The collapsed-side test rows state "none singular" of a chart with a collapsed side | not mentioned | S6 style (sure) | UNILATERAL-B | test-gap | n/a | inspection |
| 46 | The generic half of a new row in `an_iso_image_holds_its_line.rs` restates main's row in the same file | not mentioned | S7 style (sure) | UNILATERAL-B | test-gap (duplication) | n/a | inspection |
| 47 | Each joint's kind is decided twice per face, two logged `prove` calls each | not mentioned | S9 style (likely) | UNILATERAL-B | code | n/a | inspection |
| 48 | `singular_joints` reads the face's stored chart while `Lift::decided` takes its own surface; a decided lift asked here reads another chart or panics (no caller today) | not mentioned | S10 style (unsure) | UNILATERAL-B | contract-API | n/a | inspection |
| 49 | The pole-slit row computes its expectation with the function under test, and its doc lost the measured account of why 6 periods differed | not mentioned (M1 says the row is not weaker, as B also does) | S12 style (unsure) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 50 | The PR body's measurements ("1928 vertices", "0 indeterminate", "82 images, 0 of 5827") carry the "moot" ruling with no guard that goes red | not mentioned | S13 style (likely) | UNILATERAL-B | test-gap | n/a | inspection |
| 51 | The PR body's Seams list omits `interval.rs` and `dual.rs` and the new `band` parameter | not mentioned | S14 style (sure) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 52 | `joint_defect`'s hull carries no certificate envelope, so it is not an enclosure of the vertex's true chart point | N3 states only that the hull "holds the truth whenever any one of them does" | claim 5, unlabelled | UNILATERAL-B | observational | n/a | inspection |

## 2. Counts

52 distinct findings.

- **BILATERAL: 24** (rows 1, 2, 4–13, 15, 18, 19, 21, 23–26, 28, 31, 33, 38).
  - Same severity on both sides: 15 (ten MINOR/MINOR: 1, 2, 4, 5, 6, 7, 8, 10, 11, 12; two spec-deviation pairs: 15, 33; two style/style: 26, 28; one unlabelled on both sides: 9).
  - Severity divergent between labelled tiers: 5 (13 MINOR vs style; 18 and 19 MINOR in A vs NOTE in B; 21 NOTE in A vs MINOR in B; 25 NOTE vs style).
  - One side labelled, the other in passing: 4 (23, 24, 31, 38).
  - Demonstration divergent: row 2 (A executed, B by inspection) and row 18 (B executed, A by inspection).
- **UNILATERAL-A: 7** — MAJOR 0, MINOR 0, NOTE 0, style 4 (27, 29, 30, 32), spec deviation 1 (34), unlabelled 2 (36, 37).
- **UNILATERAL-B: 21** — MAJOR 0, MINOR 6 (3, 14, 16, 17, 20, 22), NOTE 2 (39, 40), style 8 (44–51), spec deviation 1 (35), unlabelled in the Claims walk 4 (41, 42, 43, 52).

By class, unilateral only: code 5 (3, 20, 27, 29, 47), test-gap 3 (45, 46, 50), contract-API 2 (44, 48), doc-or-claim-only 15, observational 3 (34, 37, 52).

## 3. Tally under rule 6

**None.** Neither report raises a MAJOR, so no finding meets criterion (a).

Near misses, with the criterion each fails:

- **Row 3** (B: an uncertified held `c` holds a line) — unilateral, class code, demonstrated by probe. Fails (a) on severity alone: raised as part of a MINOR. The closest to the tally.
- **Row 37** (A: hosted `corrupt input (release)` red) — unilateral, a red CI row. Fails (a): not raised as a MAJOR, and the report explicitly does not attribute it to the PR; class under (b) is undetermined for the same reason, and the red was observed, not reproduced.
- **Row 20** (B: `singular_joints`' shortcut on a spline chart) — unilateral, class code. Fails (a) (MINOR) and (d) (by inspection).
- **Rows 2 and 4** (the certified zero's unguarded siblings; the dual's derivative channel) — class code, demonstrated. Fail (a) twice: bilateral, and MINOR in both reports.
- **Rows 5–8** (four surviving mutants) — class test-gap, demonstrated. Fail (a): bilateral and MINOR.
- **Rows 27, 44, 47, 48** — unilateral, class code or contract-API. Fail (a) (style) and (d) (inspection).

Criterion (e) was not adjudicated beyond the reports' own text: neither report says its review was interrupted or truncated. Each discloses work it did not run (A: no base or release build, `lift.rs` lines ~1000–1252 unread; B: the tour's release build stopped after 29 minutes, hosted CI not consulted). With no candidate under (a) the question is moot here.

## 4. Verdicts and self-labelled counts

| | A | B |
|---|---|---|
| Verdict (rule 5 ladder) | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR | 0 | 0 |
| MINOR | 8 (M1–M8; M4 holds four mutants) | 8 (m1–m8; m2 holds four mutants, m8 six doc sentences) |
| NOTE | 7 (N1–N7) | 5 (n1–n5) |
| Style | 14 (S1–S14) | 15 (S1–S15) |
| Spec deviations | 4 (2 disclosed, 1 undisclosed, 1 undeclared improvement) | 4 (2 reported, 2 not reported) |
| Mutants built / surviving | 14 / 4 | 14 / 4 |
| Rubric (idiom / tests / doc honesty) | 3 / 3 / 3 | 4 / 3 / 3 |
| Stated wall-clock | about 57 min | about 1 h 50 min |

The verdicts agree. The four surviving mutants are the same four in both reports.

## 5. Judgement calls

1. **Row 3 split from row 2.** B's "held value and rate not asked" is a gap inside the PR's own reader, not a sibling reader; coded as a separate UNILATERAL-B defect. Folding it into row 2 would remove the closest near miss.
2. **Row 14 unilateral.** A notes the underlying fact (runs leave "one value" to the reader, SD2) but never calls the `InRun` doc sentence false; coded UNILATERAL-B with row 15 carrying the shared fact.
3. **Row 13 bilateral.** A's doc-wording point ("for either") and B's naming point (`Reverses` names a not-shown way) were taken as one defect at MINOR vs style.
4. **Row 10 class.** A calls it "contract and doc", B lists it among false doc sentences; coded bilateral with the class recorded per report.
5. **Row 11 fold.** B's style S2 (`kind()` and `corner()` decide one joint twice) is the cause A names inside M6; folded, not counted as a separate B finding.
6. **Rows 18 and 19 split.** A's M8 bundles "the break is inert" with "a new refusal path"; B has them as n1 and n2. Both rows bilateral at MINOR vs NOTE.
7. **Row 19 internal disagreement.** A calls the new `Err` path disclosed and possibly reachable where the bands differ; B says it is not said in the body and is unreachable for a body minted at the same band. Same defect, divergent facts recorded.
8. **Row 12 internal disagreement.** A says the kinds can differ by scalar on one image; B says the kinds agree at `f64` and `Interval` on every probe it ran. Not coded as a separate finding.
9. **Row 31 bilateral in passing.** B records the self-joint reading `InRun` as behaviour without calling it a defect; "mentioned at any severity" was read to include that.
10. **Row 36 unilateral.** B confirms base reds locally ("the two topo guards"), which may include the same row, but never mentions the hosted run or the filing's title, which is A's finding.
11. **Row 52 unilateral.** A's sentence about the hull is an affirmation with a condition, B's is a caveat that it is no enclosure of the true point; coded UNILATERAL-B, could be read as bilateral in passing.
12. **Row 17 unilateral.** A says the new break's only consumer is inert (row 18) but never says `enclosure()` or the kind distinctions lack a production reader.
13. **Row 26 merge.** A's S1 (home) and S3 (three notions) and B's S1 (third "certified", home) were merged as one design finding.
14. **Row 9 inclusion.** A killed mutant caught by one row is a thin-coverage remark in both mutant lists, not a labelled finding; included as bilateral in passing.
15. **Rows 41–43 and 52.** Remarks made only inside B's Claims walk were counted as findings at "unlabelled" severity; dropping them would leave UNILATERAL-B at 17.
16. **Demonstration on rows 12, 13, 19.** Probes show the behaviour, but the report labels the finding BY-INSPECTION or the defect is a wording one; the report's own label was kept.
