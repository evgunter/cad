# PR-9653: blind coding of A.md against B.md

Inputs read: `A.md`, `B.md`, rules 5-7 of `docs/SECOND-REVIEWER-PROTOCOL.md`, and rules 6-7 of `docs/DUAL-REVIEW-PROTOCOL.md`. Nothing else, apart from the format of an unrelated unit's coding.
This file records what the reports say. It does not judge whether a finding is correct.

Coding rules used here:
- Each row is one underlying defect. When one labelled finding covers several defects, it is split, and the row says so.
- A row is tallied at the higher of its two severities. The "Agree?" column says whether the two labels match.
- If one report gives a finding a severity label and the other raises it only as a style bullet, the row is BILATERAL (cross-tier). Sev for the style side is written "style", and the labelled side counts as higher.
- Evidence: DEM means DEMONSTRATED, INSP means BY-INSPECTION. When a report gives no label, the column describes the support it states, such as a measurement, a pushed row or a read. A split part of a labelled finding carries that finding's label unless the part is plainly a read, which the column says.
- CONTRADICTED marks a row where the two reports state incompatible facts about the same thing. Both are quoted.

## 1. Verdicts and self-labelled counts

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR | 1 (M1) | 0 ("None"; M1 "becomes one if a route exists") |
| MINOR | 8 (m1-m8) | 6 (M1-M6) |
| NOTE | 5 (n1-n5), plus a "Claim 8" measurement section | 5 bullets |
| Style bullets | 9 (Q1-Q8 exercised) | 10 (Q1-Q8 exercised) |
| Rubric: idiom / tests / doc honesty | 4 / 2 / 3 | 4 / 3 / 3 |
| Silent spec deviations | m5 (iterate places against E12 and the designers' rule); m7 (places outside the eight); no row above geom-core | "every arm, so each can be checked" with rows for three arms of ten; no row at any of the eight steps; `mint.rs`'s argument relied on and not re-checked |
| Rows pushed | 8 (7 geom-core lib rows + 1 integration row) | 5 (4 green; 1 RED at the head, for B M1) |

## 2. Findings at MAJOR / MINOR / NOTE, de-duplicated

| # | Finding | Raised as | Coding | Sev A | Sev B | A ev. | B ev. | Agree? |
|---|---|---|---|---|---|---|---|---|
| F1 | The first-order read of a place, the only route by which the junction's INVALID margin is decided (the unit's own subject), has no row: a mutant in which first order declines a place is green on every existing row. The PR's door row is red only when both door methods decline. | A M1 (also A style Q3; A rubric tests); B M2 (table row, and "The first survivor is the unit's own subject"; also B silent deviation "rows for three arms of ten"). Split from both. | BILATERAL | MAJOR | MINOR | DEM | DEM | No, A higher |
| F2 | `signed::enclose_form` ignoring `Session::places` (B: "reads no place / `places` never filled") is green on every existing row. | A M1 (second mutant); B M2 (table row). Split from both. | BILATERAL | MAJOR | MINOR | DEM | DEM | No, A higher |
| F3 | `Dual::from_place` with a unit tangent is seen by no existing row. | A m1; B M2 (table row). Split. | BILATERAL | MINOR | MINOR | DEM | DEM | Yes |
| F4 | The point reading declining (B: giving no value to) a place, `point.rs:151`, is seen by no existing row. A's pushed row reds it; B's rows do not ("survives"). | A m1; B M2. Split. | BILATERAL | MINOR | MINOR | DEM | DEM | Yes |
| F5 | `keeps_an_opaque_atom` not counting a place is seen by no existing row. A's pushed integration row reds it; B's rows do not. | A m1; B M2. Split. | BILATERAL | MINOR | MINOR | DEM | DEM | Yes |
| F6 | A place's number entered among the brackets the identity test's decision read encloses over (`Session::params`) proves `select(p-1, x, x+1) - x` zero through the number, and no existing row sees it. | A m1. Split. | UNILATERAL-A. B's table has an "identity test reads the number" mutant that the PR's rows see; see section 6. | MINOR | - | DEM | - | - |
| F7 | `Interval::from_place` widened to `[x-1, x+1]` is seen by no existing row. | A m1. Split. | UNILATERAL-A | MINOR | - | DEM | - | - |
| F8 | The display arm of a place is seen by no row, and A pushed none for it. | A m1. Split. | UNILATERAL-A | MINOR | - | DEM | - | - |
| F9 | A place step reverted to `from_computed` is red at the gate only, in no test. No row sits above geom-core or at any of the eight steps, so nothing pins "the slide's place is read by the door" or the measured 440/0. | A m2 (also A style Q6; A silent deviation "no row above geom-core"); B M2 (last sentence; also B silent deviation "no row at any of the eight steps") | BILATERAL | MINOR | MINOR | DEM | DEM | Yes |
| F10 | Gate hole: any fn named `from_place` is exempt anywhere (a free `pub fn from_place<T: Real>(x) -> T`). Planted, green. Not in KNOWN GAPS. | A m3 (a); B M3 (bullet 4). Split. | BILATERAL. A adds a blanket trait's default. B adds that the callers go red. | MINOR | MINOR | DEM | DEM | Yes |
| F11 | Gate hole: steps keyed `path:fn` admit a second same-named fn in a listed file (A: another impl, a nested mod, a second `fn split` in `spline_trim.rs`; B: a second private `fn split` in another impl in `spline_trim.rs`). | A m3 (b) (also A style "Fresh instance ... keyed by `path:fn`"); B M3 (bullet 3) (also B style `FROM_PLACE_STEPS`). Split. | BILATERAL | MINOR | MINOR | DEM | DEM | Yes |
| F12 | Gate hole: a module-level item written after a listed step inherits it (A: `pub static DOOR` after `anchor_step`; B: `pub static ENTER` after `anchor_step`, and a `#[macro_export]` macro after `at_place`). | A m3 (b); B M3 (bullets 1-2). Split. | BILATERAL. See section 6 on macros. | MINOR | MINOR | DEM | DEM | Yes |
| F13 | Gate hole: a `pub const fn` or `pub unsafe fn` step reads as private. | A m3 (c). Split. | UNILATERAL-A | MINOR | - | DEM | - | - |
| F14 | Gate hole: a listed step returning a closure over `from_place` is green. | A m3 (d). Split. | UNILATERAL-A | MINOR | - | DEM | - | - |
| F15 | Gate hole: `Sym::place(v, x)` (`pub(crate)`) called anywhere in geom-core is green. | B M3 (bullet 5). Split. | UNILATERAL-B | - | MINOR | - | DEM | - |
| F16 | `Cell::split_at` and `Patch::split` are `pub(crate)`: "crate-private", but not "private to its evaluator" as the PLACE message says. | A m3 (last sentence). Split. | UNILATERAL-A. B notes that a `pub(crate)` step is green and that "the rule says crate-private", and raises no defect. | MINOR | - | read | - | - |
| F17 | A public step prints a second, false line ("listed and calls from_place nowhere"). | B M3 ("Nit"). Split. | UNILATERAL-B | - | MINOR (nit) | - | DEM | - |
| F18 | The two door methods read a place from two sources. First order reads the node's payload, and the normal form reads `Session::places[name]`, keyed by name alone. A session or leaf that mints the same name at another number reads a foreign node at its own number, and the door answers **Positive** on a margin negative at every member. The PR's "has no entry there, so that method declines" rests on `mint.rs`'s argument, which was not re-checked for a node that carries a number. Both reviewers are unsure the route is reachable. | A m4 (also A n2 "Across sessions: m4"); B M1 (also B silent deviation on `mint.rs`; B M5 bullet 3 "by M1") | BILATERAL. B pushed a row that is RED at the head. A ran a probe and did not push it. | MINOR | MINOR | DEM | DEM | Yes |
| F19 | E12 ("gives none where the expression contains a value found by iteration") no longer matches the code: `spline_wall::at_place` (A, B) and `Schedule::station` (B) enter iterates as `Place` nodes that the door encloses. DL5.2 reconciles it, and E12 has no such clause. | A m5 (also A silent deviation); B M5 (bullet 4) | BILATERAL | MINOR | MINOR | INSP | INSP | Yes |
| F20 | DL5.2's row keeps "A place is never a `T`, so it has no tangent", while `Real::from_place` returns `Self` and `Dual::from_place` gives it a (zero) tangent. | A m6; B M5 (bullet 2) | BILATERAL | MINOR | MINOR | INSP | INSP | Yes |
| F21 | DL5.2's added sentence "a read over the box that chose it takes that number as its enclosure" against the code. B: it "says less and more than the code: first order reads the payload in any box or session, and by M1 the normal form can read another number". A's style Q2 says of the same phrase at `read.rs:675-677`: "'of the box that chose it' is asserted at first order and enforced nowhere there". | B M5 (bullet 3); A style Q2. A m6 calls the DL5.2 sentence faithful. | BILATERAL (cross-tier, A's side is style). **CONTRADICTED** on the DL5.2 sentence. A m6: "The re-wording is otherwise faithful: 'a read over the box that chose it takes that number as its enclosure' (first order, the form, the point reading)". B M5: "says less and more than the code". | style | MINOR | INSP | INSP | No, B higher |
| F22 | DL5.2's "they are the only callers of `Real::from_computed`" states the rule, not the tree: 116 owed sites call it. | A m6. Split. | UNILATERAL-A. See section 6 (F24). | MINOR | - | INSP | - | - |
| F23 | "All eight place steps" is the gate's list, not the places. Places still enter `Sym` as opaque (owed `from_computed`; A: 22 marker lines, about 30 sites) and as a literal (owed `from_f64`; A: 24 sites, where the identity test proves zeros through the number). | A m7 (also A silent deviation); B NOTE "Brief corrections" (c) (also B style "Three spellings of 'a place at `Sym`'") | BILATERAL | MINOR | NOTE | INSP | INSP (greps) | No, A higher |
| F24 | `work/readreach/log.md`'s "An opaque node now means only a value found by iteration" is false both ways: 116 owed `from_computed` sites remain, many labelled a place and opaque at `Sym`, and some `Place` nodes are found by iteration. | B M6 (bullet 1). Split. | UNILATERAL-B. See section 6. | - | MINOR | - | INSP (greps) | - |
| F25 | The premise of `a-place-entered-through-from-f64-reads-as-a-constant-at-sym`, "whose one step to the scalar is opaque at `Sym`", is now false, and the row got no note. A adds that the other three owed rows got none either. | A m7; B M6 (bullet 2) | BILATERAL | MINOR | MINOR | INSP | INSP | Yes |
| F26 | `part_distance.rs:317…971` marks nine places `from_f64: concrete`, owed to no row. | A m7. Split. | UNILATERAL-A | MINOR | - | INSP | - | - |
| F27 | The row's "main" column, "17 to 21 invalid", blends two counts. A: 21 invalid asks, of which 17 are a replay's first stop, and no Zero count for main. B: the "17 invalid" "is ... a count of replays, not of asks". | A m8 (also A Claim 8); B NOTE "Measurement" | BILATERAL | MINOR | NOTE | INSP (m8); measured (Claim 8) | measured | No, A higher |
| F28 | The body's "—" for the read-invalid prototype at ±0.05 should be 14 leaves, so 17 is slightly worse than the prototype there. | A m8. Split. | UNILATERAL-A | MINOR | - | INSP | - | - |
| F29 | 440 (all asks) and 152 (decided through a place) are different populations, and the row does not say so. | A m8. Split. | UNILATERAL-A | MINOR | - | INSP | - | - |
| F30 | The census row omits `eval_in_span_at` (`places.rs:190`). | A m8. Split. | UNILATERAL-A | MINOR | - | INSP | - | - |
| F31 | `the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point` is the same class and is not linked. | A m8. Split. | UNILATERAL-A | MINOR | - | INSP | - | - |
| F32 | Territory: `work.py territory` names owners for the touched files (A: SYM/DECIDE for `sym.rs`, CIW for the gate; B: also ONEROUND, ISOTAIL/SELECT, ATTEMPTS/SCALAR/VERDICT) that the PR's log lines do not cover. | A m8. Split. B M6 (bullet 3). | BILATERAL. See section 6 on SYM. | MINOR | MINOR | INSP | INSP | Yes |
| F33 | `dihedral_side::chart_point_normal_at` (~368) decides `\|chart(u, v) - p\|` with `(u, v)` entered by `at_place`, so the margin moves with the place. This decided reader is outside the census. A box-wide Positive returns `ChartPointRefusal::Apart`. Whether the door decides it through a place is unmeasured. | B M4 | UNILATERAL-B | - | MINOR | - | INSP | - |
| F34 | Other places that move with the member, A: `spline_wall` feet (`split_ring_path_wall_arrival`, `WallPath`); B: `spline_wall::at_place` and `Schedule::station`, "the next two to open". Neither reviewer ran whether the door decides one through a place. | A n1; B M4 (tail) | BILATERAL | NOTE | MINOR | INSP (not run) | INSP | No, B higher |
| F35 | `geom-core/README.md` EX2 lists five kinds of input leaf, and a place is now a sixth. | B M5 (bullet 1) | UNILATERAL-B | - | MINOR | - | INSP | - |
| F36 | The read door's module Soundness section (`read.rs:38-73` / `:63-65`) names every exception and has no sentence for a place. B adds that it calls an iterate opaque, beside `edge_nurbs.rs:3316`, which calls one a place node. | A style Q5 (also A rubric doc honesty); B M5 (bullet 5) | BILATERAL (cross-tier) | style | MINOR | INSP | INSP | No, B higher |
| F37 | Stale module docs: `signed.rs` header (the forms read through the session's brackets alone), `mint.rs` (only `Sym::opaque` mints), `deferred.rs:131-135` (`KeepsAnOpaqueAtom` says `SymOp::Opaque`). | A style Q4; B M5 (bullet 6) | BILATERAL (cross-tier) | style | MINOR | INSP | INSP | No, B higher |
| F38 | `KeepsAnOpaqueAtom` now also means a place, and `editor-core/src/coincide/replay.rs:456` maps it to `Recourse::Assert`. Is that the recourse for a chosen number (A), or a soundness failure reported as an assert (B, style)? Both are unsure. | A style Q4 ("the last unsure"); B M5 (bullet 6, the mapping named) and B style `keeps_an_opaque_atom` | BILATERAL (cross-tier) | style | MINOR | INSP | INSP | No, B higher |
| F39 | `extent.rs:225`, "the place is chosen and used here and nowhere else", conflicts with the PR's own question. | B M5 (bullet 6). Split. | UNILATERAL-B | - | MINOR | - | INSP | - |
| F40 | `extent.rs:4989` / a test named `…each_place_is_its_own_unknown` kept the "its own unknown" phrase that the sweep removed. | A style Q7; B M5 (bullet 6). Split. | BILATERAL (cross-tier) | style | MINOR | INSP | INSP | No, B higher |
| F41 | Claim 1, static census: the junction gap and the flux (`curved.rs:1669-1674`, `R²·A + origin·va`, dependence `δ·(â·va)`) are as the PR says. The door adds reach, not a new dependence (B: "this class predates the PR"). | A n1; B M4 (tail) | BILATERAL | NOTE | NOTE (inside M4) | INSP | INSP | Yes |
| F42 | Claim 3: names, not numbers, hold inside a session. The node id hashes the op/tag, the payload and the name slots. | A n2; B NOTE (last bullet) | BILATERAL | NOTE | NOTE | INSP | INSP | Yes |
| F43 | Claim 4: `Dual::from_place` is still, and only `spline_incidence::Cell::split_at` (`T: Decide`) reaches it. | A n3; B NOTE | BILATERAL | NOTE | NOTE | INSP | INSP | Yes |
| F44 | Claim 11's premise is wrong: CI runs 50615664968 and 50615664963 on the head both succeeded, and nothing is red. | A n4; B NOTE "Brief corrections" (b) | BILATERAL | NOTE | NOTE | read of hosted runs | read of hosted runs | Yes |
| F45 | Locally at the head, `certified_endpoint_census::every_production_endpoint_read…` is red (438/183 against a pin of 435/181). The diff touches neither file, the row is outside the hosted filter, and the red is main's. | A n4. Split. | UNILATERAL-A | NOTE | - | measured locally | - | - |
| F46 | The brief's log entry "2026-12-20 09:25" is not on the head or main. A: it is on `boxfinish/orchestrator`. B: it is not on `boxfinish/briefs` either, and B read the design-fork branch instead. | A n5; B NOTE "Brief corrections" (a) | BILATERAL | NOTE | NOTE | read | read | Yes |
| F47 | The row under test and `revalue_corpus` ran in no hosted job, so "stays red" and the three corpus reds are local claims. | A n5. Split. | UNILATERAL-A | NOTE | - | read | - | - |
| F48 | Claim 8 reproduces on both commits. The merge base gives 272 Zero and 21 `MarginDiag(Invalid)`, and the head gives 440 Zero and 0 invalid, with receipt certified 0 / refused 16 / splits 15 and the test red on both. | A Claim 8; B NOTE "Measurement" | BILATERAL | NOTE | NOTE | DEM | DEM | Yes |
| F49 | Turning the box arm off as the row describes also needs the two impls' `leaf_census` override dropped, which the PR does not say. | A Claim 8 | UNILATERAL-A. B's method states the same drop and does not raise it. | NOTE | - | measured | - | - |
| F50 | `props_chart_area_side` is undecided 19 times at `Interval` on the base and not asked on the head. Not chased. | A Claim 8 | UNILATERAL-A | NOTE | - | measured | - | - |
| F51 | In A's run, the flux was not decided through a place: `positive_volume_exact` never reached the `Sym` door. `props_meridian_on_surface` reached the door through a place 10 times and it declined each time. The door decided 214 margins through a place (junction 152, `loop_turns` 42, `props_face_extent` 20). | A Claim 8 | UNILATERAL-A | NOTE | - | measured | - | - |
| F52 | The door through a place agrees with every sampled member over 2,466 random asks: 87 were decided through a place, with 0 conflicts. | B verdict | UNILATERAL-B | - | NOTE (verdict) | - | measured | - |
| F53 | `Sym::from_place` outside a session mints a thread-token name and fills no map. First order reads it and the normal form declines. "Fine." | B NOTE | UNILATERAL-B. See section 6 on A's pushed row. | - | NOTE | - | INSP | - |
| F54 | Coverage of `Place` by the `match`es on a node's op. | A rubric (idiom); B NOTE | BILATERAL. **CONTRADICTED.** A: "`read::node`, `combine`, `arity`, `tag` and `number` name `Place`; the catch-alls it could fall into decline (`point::evaluate` → `number`) or print nothing (`report`)". B: "No `match` on `SymOp` swallows `Place`: `tag`, `arity`, `combine`, `number`, `read::node`, `point::evaluate`, `report` name it". | rubric (unlabelled) | NOTE | INSP ("I read every `match`") | INSP | - |

How the split labels map:
- A M1 is split into F1 and F2. B M2's table is split into F1-F5 and F9. Its rows that the PR's rows already redden (bits key, identity test / literal, both methods declining, re-valuation) report no defect. A m1 says the same of its own "seen" mutants, and calls the `indet_place` tag-word mutant equivalent.
- A m1 is split into F3-F8.
- A m3 is split into F10-F14 and F16. B M3 is split into F10-F12, F15 and F17. Both reports' RED-as-intended plants and self-test breaks report no defect.
- A m6 is split into F20 and F22. A m6 also states F21's sentence as faithful, which is the contradiction.
- A m7 is split into F23, F25 and F26. A m8 is split into F27-F32.
- B M4 is split into F33, F34 and F41. B M5 is split into F20, F21, F35-F40 and F19. B M6 is split into F24, F25 and F32. Its last bullet (the unit row's sentences, the P2 rows, SCALAR's notes and lint are right, and the NEARPOINT row belongs there) reports no defect.
- A n4 is split into F44 and F45. A n5 is split into F46 and F47. A's Claim 8 section is split into F27 (part), F48 and F49-F51.

## 3. Style findings

Bilateral:
- Opaque and place keep their name in two slot layouts. A Q1: four near-pairs, with the ordinal in the payload for opaque and in `kids[1]` for a place. B: `kids[1].0 as u64`, `sym.rs:1396`, is "two layouts for one name".
- `signed.rs:268` labels an unbracketed place "opaque" in the profile instrument (A Q1; B Q5).
- `enclose_form` clones `Session::params` and inserts every place of the session on each ask. Neither reviewer measured the cost (A Q7; B Q7).
- The per-scalar step body is repeated across crates. A Q1: three identical `at_place` bodies in three crates. B Q1/Q2: five hand-edited writings of the meaning. Both say SCALAR's row owns it. This is a partial match.

A-only:
- Q1, `scalar.rs:352`: `Sym::opaque` records its indeterminate with the profile instrument, and `Sym::place` does not.
- Q1: `spline_trim` enters the literal half of `quartered` as a place, where its twin `spline_incidence` enters `Half` as a constant. The twins drifted.

B-only:
- Q2, `sym.rs:2442-2446`: "`Session::places` read by the normal-form method alone, never by the identity test" is an invariant held only in a comment.
- Q1, `read.rs:674-677`: `read::node`'s `Lit` and `Place` arms are one body twice.
- Q6: `review_a_decision_over_the_box_is_every_members` ended in a vacuous `assert_ne!(Sign::Zero, Sign::Positive)`. It predates the PR, and B replaced it in its commit.

Absorbed into section 2, not counted here:
- A Q2 goes to F21, Q3 to F1/F2, Q4 to F37/F38, Q5 to F36, Q6 to F9, and Q7's test name to F40. A's "Fresh instance ... `path:fn`" goes to F11.
- B's "Three spellings" goes to F23, `keeps_an_opaque_atom` to F38, and `FROM_PLACE_STEPS` to F11.

## 4. Tally

| Level | Bilateral | Unilateral-A | Unilateral-B | Severity agreement |
|---|---|---|---|---|
| MAJOR | 2 (F1, F2) | 0 | 0 | 0 of 2 agree. A is higher on both (A MAJOR, B MINOR). |
| MINOR | 20 (F3, F4, F5, F9, F10, F11, F12, F18, F19, F20, F21, F23, F25, F27, F32, F34, F36, F37, F38, F40) | 12 (F6, F7, F8, F13, F14, F16, F22, F26, F28, F29, F30, F31) | 6 (F15, F17, F24, F33, F35, F39) | 12 of 20 agree. A is higher on 2 (F23, F27), and B is higher on 6 (F21, F34, F36, F37, F38, F40; five of them cross-tier against an A style bullet). |
| NOTE | 7 (F41, F42, F43, F44, F46, F48, F54) | 5 (F45, F47, F49, F50, F51) | 2 (F52, F53) | 6 of 6 labelled pairs agree. F54 is unlabelled on A's side. |
| Style | 4 | 2 | 3 | - |

Evidence on the MAJOR rows: both are DEM on both sides.

CONTRADICTED rows: F21 (MINOR, cross-tier) and F54 (NOTE).

## 5. Tally candidates

None. No row is UNILATERAL and raised as MAJOR. The only MAJOR rows (F1, F2) are bilateral: A labels them MAJOR and B labels them MINOR, and both are DEM.

B's M1 (F18) says it "becomes [MAJOR] if a route exists". B did not label it MAJOR, and it is bilateral in any case.

## 6. Alternative dedup readings

- **Keep A M1 whole.** If F1 and F2 are one "the door's two methods are each untested alone" finding, there is 1 bilateral MAJOR row (A MAJOR, B MINOR) instead of 2. There are still no tally candidates.
- **F2 below MAJOR.** A M1's heading and argument concern the first-order path (F1). The `enclose_form` mutant appears as its second sentence. If F2 is read as A's supporting evidence rather than a second MAJOR defect, MAJOR is 1 bilateral (F1), and F2 becomes a MINOR/MINOR bilateral row.
- **F22 with F24.** Both rest on the 116 owed `from_computed` sites that contradict an exclusivity sentence, though in different files (DL5.2 for A, `work/readreach/log.md` for B). Merged, they make one bilateral MINOR row, and each unilateral MINOR count drops by one.
- **F24 into F23.** B M6 bullet 1 also cites places labelled by their own markers that stay opaque at `Sym`, which is F23's substance. Folded, F23 becomes MINOR/MINOR (agree) and UNILATERAL-B MINOR drops to 5.
- **F33 with F34.** B M4 is one finding: "a decided reader whose real margin depends on the place, outside the census". A n1 says of the same class that "I found no decided reader I could show wrong", and raises `spline_wall`'s feet. Kept whole, B M4 is bilateral with A n1 (A NOTE, B MINOR), and F33 is no longer unilateral.
- **F37 and F38 merged.** Both reports list `deferred.rs` and `replay.rs:456` together, so this can be read as one stale-doc row (cross-tier, B higher).
- **F6 against B's table.** B's "identity test reads the number / place is a literal" mutant is red under the PR's rows. A's F6 mutant (the number entered among the decision read's brackets, `select`) is green. As described, the mutants differ. Read as the same mutant, F6 would be CONTRADICTED on evidence.
- **Macros in F12.** A lists "macro body, macro-passed ident" as RED as intended. B planted a `#[macro_export]` macro body after `at_place` in a listed file, and it was GREEN (B's RED case is "a macro in an unlisted file"). A does not say where its macro sat. Read as the same plant, F12 would be CONTRADICTED on the macro part.
- **SYM's log line in F32.** A: "territory names owners with no log line (SYM/DECIDE for `sym.rs`, CIW for the gate)". B: "The PR announces READREACH, SYM and NEARPOINT." If "announces" means a log line, the two state incompatible facts about SYM, and F32 would be CONTRADICTED on that point. The row stays BILATERAL here because A's parenthetical may refer to DECIDE alone.
- **F53 against A's pushed row.** A's `a_place_minted_outside_the_session_is_not_read` "pins both methods declining on a node the session holds no entry for". B says that for `Sym::from_place` outside a session, "first order reads it, the normal form declines". A's m4 agrees that first order decides on a node another session minted. The two scenarios are probably different (a node from another session against a node minted outside any session), so this is not coded CONTRADICTED.
- **F16 against B.** B: "`pub(crate)` on a step is green (the rule says crate-private)". A: "'crate-private' but not 'private to its evaluator' as the PLACE message says". These are compatible if the rule and the message differ. If B is read as answering A's point, F16 would be bilateral, disputed.
