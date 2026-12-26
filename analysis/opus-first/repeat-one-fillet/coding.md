# Correspondence of reports A and B

"ungraded" = raised in a claims, mutant or style section, with no severity. Nothing here judges who is right.

## 1. Substantive findings

| # | Defect | A | B | Match | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | Mutant: `pend_junction` in `leave_self_aimed` can be removed with the suite green | 1, MINOR | - (listed as **killed**) | UNILATERAL-A | test-gap | DEMONSTRATED. **Reports disagree, C1** |
| 2 | Mutant: `positive_radius` can be removed with the suite green | 1, MINOR | F4, MINOR | BILATERAL | test-gap | DEMONSTRATED (both). Effect agrees: refusals differ |
| 3 | Mutant: first `departure_check` can be removed with the suite green | claims 5 and 9, ungraded | F4 and S2, MINOR | BILATERAL | test-gap | DEMONSTRATED. **Reports disagree on the effect, C2** |
| 4 | Mutant: `Checked` → `Supplied` for `Arc::center(.., Start.arrives_tangent())` | - | F4, MINOR | UNILATERAL-B | test-gap | DEMONSTRATED. A ran the opposite swap ("`Supplied` read as `Checked`", no change seen), so not the same mutant |
| 5 | Mutant: written radius of the arrival arc is dropped | claim 9 (effect not measured) and S6, ungraded | F4, MINOR | BILATERAL | test-gap | DEMONSTRATED by B (681 chains differ); A shows survival only. Assumes A's "written radius of `Arc::radius`" is B's `ArrivingRadius` |
| 6 | Mutant: the closing `FilletOne` arms in `path/prefix.rs` are not pinned in `profile` | - | F4, MINOR | UNILATERAL-B | test-gap | DEMONSTRATED. Borderline row: B lists it as unmeasured, but says a probe shows the two closing arms "do work" |
| 7 | The "continue with ..." refusal offers `FilletOne`; the PR body says such sentences omit it | 2, MINOR | F7, NOTE | BILATERAL | code (also claim) | DEMONSTRATED (both) |
| 8 | A trim past `Arc::via`'s through-point `q` draws without refusing | 3, MINOR | - (claim 4: not every kind of written point tried) | UNILATERAL-A | code (A: code or doc must change) | DEMONSTRATED |
| 9 | Text says the point of `along` has no say, but it levers the turn between two lines | 4 and S3, MINOR | F2 and S3, MINOR | BILATERAL | doc | DEMONSTRATED (both) |
| 10 | PR body: "All the differences are `along(pose)`'s" omits the first-step `ClosesWithNothingDrawn` class | 5, NOTE | F3, MINOR | BILATERAL | claim | DEMONSTRATED (both) |
| 11 | Ellipse arc as first side: the walk closes, validation always refuses `EllipsePairUnbuilt` | 6, NOTE | F6, NOTE | BILATERAL | claim (inherited limit) | DEMONSTRATED (both) |
| 12 | The radius that a refusal advises does not always build | 7, NOTE | end of Claims, ungraded | BILATERAL | code | DEMONSTRATED (both). Rates differ, C4 |
| 13 | At ε = 1.37e-12 some arc arrivals refuse "this is a kernel defect" (`PathArcStartOnCarrier`) | 8, NOTE | - | UNILATERAL-A | code (inherited) | DEMONSTRATED |
| 14 | Leftovers for the next unit are not in a tracker row | 9, NOTE | S14, ungraded | BILATERAL (partial: only the `arc-onto` duplicates are common) | doc | BY-INSPECTION (both) |
| 15 | Orphaned `#[doc(hidden)]` hides the next `pub use` from the docs | - | F1, MINOR | UNILATERAL-B | doc | DEMONSTRATED |
| 16 | `along(Start)` onto an arc: exact fit missing by about 0.78-0.98 ε is accepted by the walk, escalated by validation | - (claim 3 has 9 untraced undecided `along(Start)` loops at 1e-6; possibly related) | F5, NOTE | UNILATERAL-B | code | DEMONSTRATED |
| 17 | `Bulge` with b = 0: `arc_to` draws, `fillet_one` refuses | - | F8, NOTE | UNILATERAL-B | contract-API | BY-INSPECTION |
| 18 | No test that `from_recorded` refuses a `FilletOne` step | - | F9, NOTE | UNILATERAL-B | test-gap | BY-INSPECTION |

Outside the rows, both reports observe that the hosted jobs were skipped (draft), so no hosted run supports the head.

### Survivors that neither report shows to change behaviour (not rows, not counted)

| Mutant | A | B |
|---|---|---|
| `along`'s run forgotten / tip built fresh | no change in 100,000 chains | not measured (and S18) |
| `end_at` shortened | no change (half; without the radius) | no change (0.3) |
| `Via`'s through-point dropped | not measured | no change seen |
| arm on `along`'s tip | not measured | not measured |
| arrival and incoming sides not recorded | not measured | not measured |
| `is_offered` always true | not measured | not measured |
| radius alone as first check's arm; `Supplied` as `Checked` | no change | - |
| `on_its_rays` swapped; `StepForm::roles` narrowing | not measured | - |
| seam line by its chord; `Close::at` `None`; third prefix arm | - | not measured |

## 2. Style findings

| Subject | A | B | Match |
|---|---|---|---|
| One arrival spelled several times, converted by hand | S1, S2 | S1 | BILATERAL |
| Absolute sentence about `along`'s point (row 9) | S3 | S3 | BILATERAL |
| Old-against-new comparison made once, not kept | S6 | S19 | BILATERAL |
| `end_at`: comment says 2R + r, code 2(R + r), untested | S11 | S8 | BILATERAL |
| `Arc`, `Line`, `Pose` too general as crate exports | S12 | S13 | BILATERAL |
| `along`'s written-line run is not pinned by a test | claim 9 | S18 | BILATERAL |
| Bearing test does not pin the first departure check (row 3) | claims 5, 9 | S2 | BILATERAL |
| Duplicates with `arc-onto` untracked (row 14) | 9 | S14 | BILATERAL |
| Written-point test accepts `Outgoing` or `Both` | S4 | - | UNILATERAL-A |
| Pair test compares to 1e-9 at every ε | S5 | - | UNILATERAL-A |
| `TargetKind::StartArriving` has two meanings | S7 | - | UNILATERAL-A |
| `arc_fillet.rs` "Order of operations" step 2 stale | S8 | - | UNILATERAL-A |
| README "but for a seam fillet's close" ambiguous | S9 | - | UNILATERAL-A |
| `is_offered` hard-codes one verb | S10 | - | UNILATERAL-A |
| Admission lattice written twice | - | S4 | UNILATERAL-B |
| `closed_on_start` early return for `Via` | - | S5 | UNILATERAL-B |
| Prefix "no target" comment stretched | - | S6 | UNILATERAL-B |
| `RoleList::of` against `StepForm::roles` | - | S7 | UNILATERAL-B |
| `Through` given an invented far end | - | S9 | UNILATERAL-B |
| "No end" handled two ways in the two fits | - | S10 | UNILATERAL-B |
| `len2.unwrap_or(setback)` | - | S11 | UNILATERAL-B |
| `resolver` pointer never varies for the new verb | - | S12 | UNILATERAL-B |
| One-verb branches in `words.rs` sentences | - | S15 | UNILATERAL-B |
| `path.rs`, `family.rs` module docs omit `fillet_one` | - | S16 | UNILATERAL-B |
| Viewer arms that no menu reaches | - | S17 | UNILATERAL-B |

## 3. Counts

- Per report, MAJOR/MINOR/NOTE: **A 0/4/5; B 0/4/5**.
- Substantive rows: 18. **BILATERAL 9** (2, 3, 5, 7, 9, 10, 11, 12, 14).
- **UNILATERAL-A 3**: 0 MAJOR, 2 MINOR (1, 8), 1 NOTE (13).
- **UNILATERAL-B 6**: 0 MAJOR, 3 MINOR (4, 6, 15), 3 NOTE (16, 17, 18).
- **Severity divergences 2**: row 7 (A MINOR, B NOTE), row 10 (A NOTE, B MINOR). In four more bilateral rows one side is ungraded: 3 and 5 (B MINOR), 12 and 14 (A NOTE).
- **Tally candidates: 0** (neither report raises a MAJOR).
- Style rows: 25. 8 bilateral, 6 unilateral-A, 11 unilateral-B.

## 4. Factual contradictions

**C1. Is the `pend_junction` mutant killed?** Direct contradiction, if it is the same site.
- A, finding 1: "Two gates of the new verb can be deleted with `profile`'s integration suite still green", the first being "`leave_self_aimed`'s `pend_junction` for a self-aimed spec at a leg end".
- B, F4: "Killed: second departure check, `pend_junction`, `construct_seam`, ..."
- A ran `--test all` only ("not the lib tests or doctests"); B ran "`--lib` and `--test all`". B gives no site. Either could account for it; the reports do not settle it.

**C2. Does dropping the first `departure_check` change behaviour?** Direct contradiction about the effect; both say it survives.
- A, claim 9: "Survive and changed no outcome class in 100,000 chains, so perhaps equivalent: dropping the first `departure_check` ..."
- B, F4: "programs that `arc_to` refuses `DepartureOffDirection` now draw, 31 of them validating; so do 1,235 that `arc_to` escalates and that validate".

**C3. How many (from, to) pairs are there, and do all draw?** The counting units may differ.
- A, claim 6: "I typed all 110 (from, to) pairs. Each replays to the same loop"; Ratings: "All 110 pairs are drawn and validated".
- B, claim 6: "71 of the 72 (from, to) pairs drew ... The missing one is `Ahead` with one of the nine arrivals; I did not find out which or why it never drew." B's Ratings also speak of "The 110-cell grid".

**C4. How often does the advised radius fail?** Scopes differ (A: any refusal, ε not stated; B: `along` only), so tension rather than strict contradiction.
- A, finding 7: "1,730 then built and 61 refused again, `along(Start)` among them".
- B, Claims: "worked in 7,831 of 7,831 cases at 1e-9. At the least ε it failed in 249 of 7,768".

**C5. Is the PR body's disclosure of the lever right?**
- A, finding 4: "The PR body discloses this; the README and rustdoc do not."
- B, F2: the body "says it matters 'only for lines that are parallel to within about 1e-4 rad' ... here it is 1e-3"; Deviations: "with a wrong bound".

**C6. Which arrivals, and which old words, are in row 10?** A's account is narrower.
- A, finding 5: "`Arc::via(q, Start.arrives_tangent())` as a first step", where "the old verb said 'the two carriers touch tangentially'".
- B, F3: "`Arc::center` or `Arc::via` with `Start.arrives_tangent()`"; "The old verb gave a corner, tangency or seam reason."

Not contradictions, but different scope:
- Written points: A, "broken for `Via`'s `q`"; B, "Held where tried ... I did not try every kind of written point separately".
- Joints at `along(Start)`: A's random chains "gave no joint refusal from validation"; B's aimed cases escalate `ContactAtSharedVertex` in "11 or 12 of 60,000".
