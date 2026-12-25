# Review of PR 10959 at `0d2888ab5` (base `27f4a1af8`)

## Verdict: APPROVE-WITH-FIXES

Six of the 48 `cap` markers have the wrong class. Every fix is to a marker, a reason or a row; no value moves.

- `LAY_ROUNDS` and `LAY_PIECES` can pick the carrier that is stored: `construction`.
- `QUOTIENT_WORK_MAX` and `WINDOW_COPIES` reach the arm of check 4 that says nothing: `unsettled`, on the row that has the other five.
- `SAMPLED_CUTS` reaches another arm of tier 3 that says nothing: `unsettled`, on its own open row.
- `SPREAD_HALVINGS` always runs in full: `unspendable`.

With those changed the counts are: `cap` 42 (32 still bare), `construction` 56, `unsettled` 8, `unspendable` 103, `floor` 1. The PR body and the program row state the old ones. Everything else that I read holds. I read all 48 caps.

Paths are under `crates/geom-brep/src/` unless they start with another crate's name.

## Findings

**1. MAJOR, BY-INSPECTION, `sure` of the path. `chart_cover/laps.rs:173` `LAY_ROUNDS` and `:177` `LAY_PIECES` pick a stored carrier.**

- Spent, `between_seams` answers `SsiError::UnsupportedCertificate` (`laps.rs:356-357`, `:379-384`). Its two callers pass it on with `?` (`ssi/certify.rs:4856`, `:4908`), and it leaves `LocusCertificate::searched` at `ssi/ends.rs:986`.
- `Ends::hermite` refuses on it (`ends.rs:1048`), and `Ends::branches` then takes the marched branch instead (`ends.rs:535`, `Err(hermite) => match self.marched(..)`). So the marched carrier is stored where a larger count would store the Hermite one.
- `Banked::closed_loops` does the same by seed: the refusal goes on `refused` (`ssi/handle.rs:395`) and is dropped where a later seed's tube holds that point (`:408`).
- This is the PR's own ground for marking `IMAGE_ROUNDS` and `IMAGE_KNOTS` `construction` (`carrier_image.rs:194`, `:199`). The program row says it in general: "Whichever cap a candidate's certificate comes to refuse on is in the same place."
- No input is known. I looked for a third cap in the same place and found none (`ssi/four.rs` `ROW_DEPTH` is read only by the at-rest row, `certify.rs:7432`).

**2. MAJOR, DEMONSTRATED at the wedge reading, `sure`. `patch_bound.rs:190` `QUOTIENT_WORK_MAX` is the sixth site that reaches check 4's silent arm.**

- The marker says "the statement is not read past it, and the bound is refused". That is so in the mesh, the offset fit and the quadrature, but not at check 4.
- Path: `TooCostly::check` (`patch_bound.rs:242`, called at `:1185`) → `quotient_span_cells(net).ok()?` in `window_normal_turn` (`offset_meters.rs:1436`) → `None` from `face_turn` (`edge_wedge.rs:358`) → every rung of `carry` (`:1127`) unread, halved to the end → `WedgeRung::Span` → `(Unmarked, None)` (`topo/src/validate.rs:8923-8927`).
- Two shorter ways reach the same place through the crossing's arm (`curvature_arm.rs:146` `.ok()?`, then `contact_class`, `edge_wedge.rs:996`):
- a rational chart, whose cells are refused outright;
- an integral chart with a cell too loosely bounded, whose finer pieces are missing (`offset_meters.rs:1172` `.unwrap_or_default()`, read at `:1105-1108`).
- **Shown by running.** I read a flat unit-square floor, exact at every degree, against a cylinder of radius 10, with the walk of `a_spline_faces_agreeing_stations_certify_a_class_only_under_its_bound`:

| Floor's degree and `u` spans | `QUOTIENT_WORK_MAX` 22 000 | 40 000 |
|---|---|---|
| (18, 1), 22 spans | crease | crease |
| (19, 1), 21 spans | crease | crease |
| (19, 1), 22 spans | **`InBand` at `Span`** | **crease** |
| (18, 18), 1 span | crease | crease |
| (19, 19), 1 span | **`InBand` at `Span`** | **crease** |

- The escalation has `spent: None`, so nothing says that a bound ran out.
- An integral wall gets no other refusal from check 7, whose quotient lane is taken only for a rational net (`props/quad/patch.rs:305`, `trimmed.rs:1472`). A rational wall of that work is refused there as `WallCostly`.
- Not shown: a whole body. That such a body stands is by reading, `likely`.
- It bites only at degree 19 and up.

**3. MINOR, BY-INSPECTION, `sure`. `chart_cover.rs:220` `WINDOW_COPIES` reaches the same arm, and its reason is untrue.**

- The marker says "its reader refuses". Its one production reader is `face_turn` (`edge_wedge.rs:373`), which answers `None` as in finding 2 (`chart_cover.rs:276`, `:322`).
- It is remote: the window of a span cut 64 times has to meet more than four laps.

**4. MAJOR, BY-INSPECTION, `sure`. `chart_singularity.rs:1040` `SAMPLED_CUTS`, spent, leaves a body standing without a word.**

- The marker says "refuses as `CarrierUnread::Spent`". `Undecided::of` answers `None` for `Unread::Carrier` (`chart_singularity.rs:635`), and tier 3 takes `None => {}` for a pole (`topo/src/validate.rs:10310`). A larger count can turn that into `ChartSingularityNotAVertex`.
- A sheet's apex does refuse there (`SheetApexReached`), and so does STEP import (`step-import/src/normalize/singularity.rs:267-276`).
- It is known: check 6's not-yet list names it (`validate.rs:7630-7643`), and so does the open row `work/restfront/a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt.md`. So it has the shape of the five `unsettled` ones and a row to name. That row still calls the constant `SAMPLED_BUDGET`.

**5. MINOR, BY-INSPECTION, `sure`. `curve_face/end_root.rs:193` `SPREAD_HALVINGS` is `unspendable` by the gate's words.**

- Its loop has no exit (`end_root.rs:526-533`), so all 52 halvings always run.
- A factor would change the spread every time, and not only where work ran out. One reader is not monotone in it: `junction_side` levers a departure by the spread, so a smaller spread can bring a decided side into the band (`topo/src/boolean/reduce.rs:3548`). At 52 halvings that is below rounding.
- The program row called it a cap before this PR (its line 433), so that text changes too.

**6. MINOR, DEMONSTRATED, `sure`, outside the diff. A seventh way into check 4's silent arm, through a constant of a crate already covered.**

- `geom-core`'s `BINOMIAL_EXACT_MAX` is marked "no loop: past it the same row is held as exact sums". `contact.rs:495-498` uses it as a limit: a product past degree 56 is `None`, the sine is not formed (`contact.rs:3880`), and the edge goes to `Span`.
- The doc of `times` says "the contact is read there without it". For a wall's row on a plane it is not: the flat floor above, against an upright plane, reads a crease at degree (1, 14) and `InBand` at `Span` (`ContactRead::Crossing`) at (1, 16).
- It bounds no work, so its class can stand. The doc is wrong, and the row on check 4 should name it, since degree 16 is lower than anything finding 2 needs.

**7. NOTES.** None changes a class.

- `COVERAGE_DEPTH`, `COVERAGE_CELLS` and `COVERAGE_CELLS_PER_BOX`: spent, they panic a debug build and do nothing in release (`ssi.rs:3777-3790`, `:4276-4285`). The reason says so. (`sure`)
- `MAX_REFINE`: at `topo/src/pcurves/site.rs:1193` and `:1212` a refused row leaves the face's rows unminted (`SiteRows::Clear`). No other value is taken. (`likely`)
- `spline_incidence.rs:576` `STEPS`: Gauss–Newton is not monotone in its steps, but the cell walk behind it decides the same incidence. (`likely`)
- `SSI_MAX_CELLS`: told as `Pinched` at `spline_implicit.rs:1091`, which the program row already records. (`sure`)
- `QUOTIENT_WORK_MAX`'s doc, not in the diff, says that one Bézier wall comes to the limit at (24, 10). By the formula beside it that is 15 950, and the first past 22 000 at `p` = 24 is (24, 13). (`sure`)

**Text for `work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`**, after the sentence on `PAIRINGS`:

> So do `QUOTIENT_WORK_MAX` (`crates/geom-brep/src/patch_bound.rs`), where a spline wall's normal turn is not bounded, and `WINDOW_COPIES` (`chart_cover.rs`), by reading alone. `QUOTIENT_WORK_MAX` was seen by running: a flat floor of degree (19, 1) in 22 knot spans, beside a cylinder, is unread at 22 000 and a crease at 40 000. A limit that is no work does it too: `contact.rs` `times` forms no product past degree 56, so a wall of degree 16 along its row on a plane is unread.

## Claims

1. **No `cap` picks: falsified** for `LAY_ROUNDS` and `LAY_PIECES`. Three more turn a refusal into silence (findings 2 to 4). The seven named first all hold: each hands on a wider enclosure of the same thing, and no reader picks by it.
2. **`unspendable` is so: holds where read.**
 - *Resting on another bound:* `stretch.rs:68` `MAX_DOUBLINGS` (`likely`); `composite/walk.rs:195` `WIDENINGS`; `piece.rs:21` `HALVINGS`, where only a bracket wider than about 2²⁶ with a root at zero could spend it, harmlessly; `ssi/one_arc.rs:822` `NEAR_HALVINGS` (`likely`); `spline_implicit.rs:742` `BRACKET_DOUBLINGS`; `half_angle.rs:355` `POLE_CANDIDATES`; `composite/walk.rs:1781` `DOUBLINGS`.
 - *Always run in full:* the reasons I read say what turns on the number. I did not open every one of the 102.
3. **`SAMPLED_DEPTH` is a floor: holds** (`likely`). At depth 60 a span is 2⁻⁶⁶ of the edge, and its reach is under half the band's zero for any edge up to about 10¹⁰ m.
4. **The `construction` reasons are true: hold.** I followed more than 18 to what is taken:
 - `JOIN_BUDGET`, `PART_HALVINGS`, `NARROW_DEPTH`, `CLOSE_DEPTH`, `line_patch` `ROW_DEPTH`, `end_root` `HALVINGS`, `OFFSET_METER_LADDER`;
 - `UNBROKEN_*`, `IMAGE_*`, `FOLLOW_HALVINGS`, `CROSSING_HALVINGS`, `NODE_GRADES`, `NODE_SETTLES`, `NODE_GRADE_LEVELS`, `REGULARITY_CELLS`;
 - `ruling` `SETTLE`, `faces` `WORK`, `SKIP_CUTS`, `COVER_ROW_DEPTH`, `patch` `MAX_PIECES`, `HALVING_DEPTH`, `PART_RESTRICTIONS`, `POWER_DEGREE_MAX`.
 - Read in the doc alone: `GAP_FINEST`, `GAP_CELLS`, `WINDING_CELLS`, `MAX_TURNS`, `WINDOW_PIECES`, `limb2_quick`'s two.
5. **`unsettled`:** the row says of `PAIRINGS` what the code does (`contact.rs:3607-3609`, then `edge_wedge.rs:996`). **A sixth site exists**: findings 2, 3 and 6.
6. **Nothing moved: holds.**
 - With comments stripped the diff is the split, eight named loops, and two lines of the gate.
 - `Real::integer` is a default method that no scalar overrides (`geom-core/src/real.rs:664`), and its body is `T::from_f64(n.to_f64())` (`constant.rs:282-285`). So it is the same `8.0` at every scalar, `Sym` and a dual included.
 - `from-f64-allowlist` counts literal calls for its green line but pins no number, and it passes.
7. **What left the docs: holds.** The bold phrase is gone from `geom-brep`, and still stands in `topo`, `mesh` and `step-import`. The seven `pub` construction constants say that no factor may reach them. No doc says that a type settles a class.
8. **The table against the older list: holds** for the eight rows I checked: `NODE_GRADE_LEVELS`, `SIDE_SIGN_HALVINGS` (`stretch_clear` is gone from the tree), `WITNESS_HALVINGS`, `STRIP_PIECES_LOG2`, `COVERAGE_START` and `CYCLE`, `CELL_DEPTH`, `OFFSET_METER_LADDER`, `SAMPLED_DEPTH`. `capscale/the-list.md` is on a branch that this clone lacks, so I compared with the PR body and the program row, not with the list itself.

## The 48 caps, each read to its reader's end

| Constant | What spending it does, and where seen | Class |
|---|---|---|
| `boundary_move.rs:104` `MOST_PARTS` | open parts are charged as they stand (267-330); `topo/src/props.rs:1063`, then `MassPropsError::Undetermined`; only the refusal's numbers move | holds |
| `patch_bound.rs:190` `QUOTIENT_WORK_MAX` | refuses in mesh, fit and quadrature; at check 4 the edge is unmarked, nothing said | **finding 2** |
| `curve_face/line_patch.rs:182` `CELL_DEPTH` | `Unsettled::Spent` → `PatchRefusal` → `cross.rs:1759-1763`; callers refuse (`topo/src/ring_path.rs:2657`, `region.rs:588`) | holds |
| `line_patch.rs:205` `CELL_VISITS` | the same | holds |
| `line_patch.rs:208` `DEPTH_CAP` | names `CELL_DEPTH` in the refusal | holds |
| `line_patch.rs:217` `VISITS_CAP` | names `CELL_VISITS` in the refusal | holds |
| `curve_face/end_root.rs:193` `SPREAD_HALVINGS` | all 52 always run (526-533) | **finding 5** |
| `curve_face/carrier_distance.rs:251` `RUN_BUDGET` | `RunReading::Uncertified` → a window at `cross.rs:1416`, `:1676-1706`; `topo/src/boolean/face_reading.rs:556-625` refuses | holds |
| `pcurve_cache/projected.rs:2153` `MAX_REFINE` | `Step::Stop` (2805-2840) → `pcurve_cache.rs:12680`, `:12696`; minting refuses (`topo/src/pcurves/mint.rs:754`, `lift.rs:898`) | holds, note |
| `projected.rs:3813` `APEX_GRADE` | looser envelope (3885-3930); check 4 refuses it as `EnvelopeTerm::Incidence` | holds |
| `projected.rs:4749` `LEVER_DEPTH` | refuses as `SectorChannel::Lever` (4714) | holds |
| `pcurve_cache/closed_bound.rs:89` `GRID_CAP` | read only once the bound has refused (655-735); picks which refusal is told | holds |
| `pcurve_cache/trig.rs:30` `MAX_WINDING` | `Trig::angle` `None` (94) → `ImageMismatch` | holds |
| `pcurve_cache/spline_incidence.rs:123` `CELL_DEPTH` | `Read::Unsettled` → `pcurve_cache.rs:15994`, `:16058` refuse; `mint.rs:1137` goes on to the general image, whose own certificate decides | holds |
| `spline_incidence.rs:130` `CELL_VISITS` | the same | holds |
| `spline_incidence.rs:576` `STEPS` | the cell walk decides the same incidence | holds, note |
| `offset_fit.rs:284` `OFFSET_FIT_SAMPLE_CAP` | typed refusals (930-1010) | holds |
| `offset_fit.rs:310` `OFFSET_FIT_WORK` | typed refusals (930-1010) | holds |
| `one_net.rs:316` `TURNS` | lower floor → undecided (`topo/src/boolean/carrier_pair/verdict.rs:562-641`) → `NetsUndecided`, treated as no one record (`glue.rs:386-397`) | holds |
| `one_net.rs:321` `HALVINGS` | the same | holds |
| `curve_face.rs:636` `MAX_TURNS_READ` | the whole span is one window of a refusal (`curve_face/pose.rs:879`, `cross.rs:1339`, `:1831`) | holds |
| `chart_cover.rs:220` `WINDOW_COPIES` | as `QUOTIENT_WORK_MAX` at check 4 | **finding 3** |
| `chart_cover/repeated.rs:21` `COVER_LAPS` | `None` (26-42) → `QuadratureUnsupported` (`props/quad/cover.rs:205`); mesh refuses (`mesh/src/nurbs_cert.rs:602`) | holds |
| `chart_cover/laps.rs:173` `LAY_ROUNDS` | the marched carrier, or a later seed's, is stored | **finding 1** |
| `laps.rs:177` `LAY_PIECES` | the same | **finding 1** |
| `chart_singularity.rs:1040` `SAMPLED_CUTS` | import refuses; tier 3 exempts a pole without a word | **finding 4** |
| `chart_singularity.rs:1290` `WALK_BUDGET` | `Unread::Loop`; import refuses (`step-import/src/normalize/singularity.rs:282`, `:520`), and an apex refuses as `SheetApexReached` | holds |
| `chart_singularity.rs:1292` `WALK_DEPTH` | the same | holds |
| `pair_section/spline_implicit.rs:747` `BRACKET_HALVINGS` | only the pad widens; `topo/src/boolean/section_cert.rs:2096-2117` refuses what it cannot place | holds |
| `spline_implicit/sides.rs:29` `SIDE_STRETCHES` | `SsiError::SectionSpent` (82, 123-127) → `SectionError::Spent` | holds |
| `spline_implicit/cells.rs:58` `FIRST_CUTS` | wider pads; meeting cells are halved later, and a site on two components escalates (`pair_section.rs:5555-5590`) | holds |
| `cells.rs:90` `REFINE_PER_CELL` | `CarryRefusal::PadsMeet` (925-960) | holds |
| `cells.rs:96` `REFINE_FLOOR` | the same | holds |
| `pair_section/ruling.rs:104` `CELLS` | `stuck` (2064-2080) → `SectionError::Spent` | holds |
| `ruling.rs:3120` `COVERAGE_DEPTH` | read by a `debug_assert!` alone (`ssi.rs:3777-3790`) | holds, note |
| `ruling.rs:3123` `COVERAGE_CELLS` | the same | holds, note |
| `ruling.rs:3137` `COVERAGE_CELLS_PER_BOX` | the same | holds, note |
| `pcurve_cache.rs:4934` `TOUCH_ROUNDS` | wider enclosure (4975-5065), read only by `edge_nurbs.rs:2711` → `topo/src/boolean/contact_verify.rs:706-720`; the census refuses | holds |
| `pcurve_cache.rs:4943` `TOUCH_WORK` | the same | holds |
| `props/quad/rotational.rs:331` `MOST_SPAN_PIECES` | coarser first round, halved by the rounds; a turn still wide refuses as `QuadratureUnsupported` (1372-1375; `entry_turn`'s refusal taken from its doc) | holds |
| `props/quad/run.rs:45` `KERNEL_QUESTION_WORK` | narrowest enclosure; undecided or refused (`topo/src/props/settle.rs:136`, `solid_contain.rs:5012-5016`) | holds |
| `ssi/exhaust.rs:98` `SSI_MAX_CELLS` | `SsiError::CellBudget` refuses the section (764, 981); `topo/src/offset_derive.rs:2058-2332` refuses | holds, note |
| `ssi/section.rs:464` `SIDE_SIGN_HALVINGS` | `SideSignBudget`; `ssi/boundary.rs:395-399` and `offset_derive.rs:2308-2332` refuse | holds |
| `ssi/four.rs:492` `PAIR_BOUNDARY_PIECES` | `PairBoundaryCause::Budget`, whole pass refuses | holds |
| `four.rs:497` `PAIR_BOUNDARY_DEPTH` | `PairBoundaryCause::Unresolved`, whole pass refuses | holds |
| `four.rs:553` `ACCOUNT_CUTS` | the cell is halved (`exhaust.rs:1354`) or refuses as `ExhaustivenessInconclusive` | holds |
| `four.rs:920` `ROW_DEPTH` | `RowCrossing::Unread` → poison margin (`certify.rs:1046`) → `CertifyError::Escalated` | holds |
| `ssi/pair.rs:1091` `WITNESS_HALVINGS` | no witness (`spline_pair.rs:294`) → `section_cert.rs:2096-2098` refuses | holds |

## Style

Questions exercised: Q1, Q2, Q4, Q5, Q6. Q3 does not arise (no new test), and I raise nothing under Q7 or Q8. S1 and S2 matter most.

- **S1 (Q5, `sure`).** Several `cap` reasons stop at the first function that answers `None` or `Err` and call that a refusal. All five wrong caps of findings 1 to 4 are of this kind. "Refuses as X" reads as a statement about the kernel, while the author had checked it only of the constant's own function. Whoever moves a bare cap onto the counter will trust the word.
- **S2 (Q5, `likely`).** `IMAGE_ROUNDS`, `IMAGE_KNOTS`, `UNBROKEN_ROUNDS` and `UNBROKEN_KNOTS` are typed `Cap` and marked `construction`. `Cap` is the type a factor goes onto, so the type and the marker say opposite things, and only a `//` comment holds the line. With finding 1 the same place has two bare integers as well.
- **S3 (Q1, Q2, `likely`).** The class now has two homes in some places, since the doc still states it beside the marker: `end_root.rs:190` ("A cap:"), `pcurve_cache.rs:4938` ("a cap (`docs/DESIGN.md` …)"), `chart_singularity.rs:1048` ("a floor, and no cap"), `ruling.rs:116` ("that cap raised moves no claim"). The PR took out one such phrase and left the others, and nothing compares a doc's word with its marker.
- **S4 (Q1, `unsure`).** `CLOSE_DEPTH` is `2 * NARROW_DEPTH`, while its doc argues from an `f64`'s resolution of a cell each way. Someone who changes the narrowing also moves the closing, for no reason that either doc gives.
- **S5 (`unsure`).** Some reasons compare without saying with what: "it stands wider", "stands looser", "its bound looser". They are short and plain, but a reader has to know that it means wider than a larger count would leave it.
- **S6 (`sure`, small).** The reflowed doc of `line_patch.rs` `CELL_DEPTH` has one line far past the width of its neighbours.

The markers are otherwise good to read: one line, about the constant beside them, and mostly free of the program's own words.

## What I ran

- On the clean head: `work-bound-says-what-it-is.sh` and its `--selftest`, `from-f64-allowlist.sh`, `period-spelling.sh`, `from-computed-sites.sh`, `system-libm-calls.sh`, `work.py lint`. All pass. Counted by script, the markers match the PR's class counts.
- A temporary probe in `edge_wedge.rs`'s tests, with `QUOTIENT_WORK_MAX` read from the environment (findings 2 and 6).
- With that same build, limit at its default, 227 of `geom-brep`'s library tests: those matching `line_patch`, `conic_oracle`, `cone_cut`, `line_incidence`, `quartic`, `props::curved`, `edge_wedge`, `contact::`, `patch_bound`. All passed, 2 ignored.
- The probe is taken out, the worktree is clean at the frozen head, and the target directory is deleted.

**Not run:** the rest of `geom-brep`'s tests, any `topo` test, `scripts/run-gates.sh` as a whole, rustdoc, any whole body for findings 1 to 4, and any mutant.

## Deviations

- **Disclosed:** the three `construction` constants still typed `Cap`. The program row states it, but no unit is named to change it, so it owes one (S2).
- **Disclosed:** `props/curved.rs` spells its step with `T::integer`. Better than the brief, and the same number.
- **Disclosed:** `GAP_FINEST`'s doc corrected from a floor. Better.
- **Silent:** none found in the code.
