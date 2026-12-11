# PR 9004 — blind coding of reports A and B

Source: `A.md` and `B.md` only. Ids: `A-M1`/`A-m1`/`A-N1` = A's MAJOR/MINOR/NOTE; `B-M1`/`B-m1`/`B-N1` likewise; `A-st7`, `B-S7` = style items; `Cn` = a per-claim paragraph; "unlab." = mentioned without a severity label.
Both verdicts: NOT-MERGEABLE-AS-IS. Correctness of findings is not judged here.

## 1. Findings

| # | Id (severity) | Claim, one line | Coding |
| --- | --- | --- | --- |
| 1 | A-M1 (MAJOR), B-M1 (MAJOR) | `Tilt::read` is a caller closure returning datum and rate; the All door trusts both, so a false `AllZero`/`AllNonzero` is made | BILATERAL, same severity. Merged: A SILENT-1, B SILENT-1, A-st18, B-S6 (2nd half), B-S22 |
| 2 | A-M2 (MAJOR), B-M2 (MAJOR) | `Proved::holds` checks a ball about the tilt site, so `over` moves a tilt-proved claim onto a part not in the extent | BILATERAL, same severity. Merged: A-st7. Different counterexamples (A: strip vs cylinder, `Bound::Both`; B: cone ruling, `Bound::Tilt`) |
| 3 | A-M3 (MAJOR), B-m4 (MINOR) | `recourse_roster::every_decided_name_is_read` (slow set, not in the gate) gains three red lines on the head; base has `WALL_FRAME` only | BILATERAL, **severity diverges** MAJOR/MINOR. Identical output quoted. Merged: A SILENT-5, B SILENT-5 |
| 4 | A-M4 (MAJOR) | `gated_to!` in `claim/rows.rs` lists files other than `claim.rs`, so a `claim.rs`-only PR skips all six claim rows at the gate | UNILATERAL (A). B never mentions `gated_to!` or the CI filter; not contradicted. Merged: A-st8 |
| 5 | B-M3 (MAJOR), A-N2 (NOTE) | A claim holds no readable `against` and no band, so a consumer cannot check carrier or band | PARTIAL. Band half BILATERAL with A-N2, **severity diverges** MAJOR/NOTE. `against`-unreadable half UNILATERAL (B); A never raises it. Merged: B SILENT-3 |
| 6 | A-m1 (MINOR), B-m5 (MINOR) | `Reach::of_face_region` / `of_span` place any caller point as known; only the count gate fences it, and the gate sees names per file, not what is handed | BILATERAL, same severity. Merged: B-S12, A-st17, B-S13, B-S15, both C6. A adds a gate plant (new constructor, gate green) |
| 7 | A-m2 (MINOR), B-m2 (MINOR) | `not_below`/`within` decide metres on `Band::rounding()`: containment not exact, not monotone; "read exactly" is wrong | BILATERAL, same severity. Merged: A SILENT-4, both C10 |
| 8 | A-m3 (MINOR), B-M1 part (b) (inside MAJOR) | Disjoint range and tilt bounds give a reversed interval that is decided silently (`AllNonzero`, `Bound::Both`) | BILATERAL, **severity diverges**: A a separate MINOR, B folded into MAJOR M1. B adds: with range `[0,0]` it returns `InBand` |
| 9 | A-m4 (MINOR), B-m6 (MINOR) | `AllNonzero::margin` is the far row's margin, not the floor's, against its doc | BILATERAL, same severity. Merged: both SILENT entries |
| 10 | A-m5 (MINOR), B-N5 (NOTE) | `Reach::of_closed_face` places `eval(0,0)` on kinds with no boundaryless face; no production caller | BILATERAL, **severity diverges** MINOR/NOTE. Merged: A-st15, A SILENT-3. A: "no caller and no row"; B: "no caller outside tests", and adds `of_face_region` to that |
| 11 | A-m6 (MINOR), B-m7 (MINOR) | No row reaches `Bound::Tilt`/`Bound::Both`/tilt-`over` through the public door; `tilt_alone` goes through private `bounded` | BILATERAL on this core, same severity. Merged: A-st22, B-S21a, both C8. Spline arm unpinned also in both (A O5; B C7 table, unlab.). Unshared sub-parts in §3 |
| 12 | A-m7 (MINOR), B-m1 (MINOR) + B-N2 (NOTE) | `Against::Line` is a plane under another name; its doc contradicts itself; `dir` along `normal` gives `InBand` with invalid margin | BILATERAL, same severity for the main part; the along-`normal` part is inside A's MINOR and a NOTE in B. Merged: A-st3, B-S4, B SILENT-4 |
| 13 | A-m8 (MINOR), B SILENT-8 | Filed row `an-unsigned-carrier-…` cites `claim::range_of`, `claim::stand_off`, absent on the head | BILATERAL; A MINOR, B SILENT only (no severity). Documentation class |
| 14 | A-N1 (NOTE), B-m3 (MINOR) | `compile_fail,EXXXX` codes are not enforced on this toolchain; a swapped code still passes | BILATERAL, **severity diverges** NOTE/MINOR. Merged: B-S10, B SILENT-7 |
| 15 | A-N3 (NOTE), B-M2 remark + C5 (unlab.) | Range half of `over` is a re-proof by value, not a containment check; sound | BILATERAL; both say sound |
| 16 | A-N4 (NOTE), B C7 table row `SomeNonzero::over` (unlab.) | A point with the same coordinates on another reach counts as the claim's own | BILATERAL as an observation; A "sound", B "holds" |
| 17 | A-N5 (NOTE), B-C11 (unlab.) | Hosted "closure tests (outside the gate)" job is red on one sweep timing bar | BILATERAL. Figures differ: A "1.31 s scaled", B "1.094 s alone", both against 1.0 s |
| 18 | A-N6 (NOTE), B-C6 + B-S15 (unlab./style) | The PR 8965 table-retiring rule is not in any file on the head; `known-point-doors.counts` is such a table | BILATERAL |
| 19 | A-N7 (NOTE) | The tally's head is `2de257edf`, two commits before the frozen head | UNILATERAL (A) |
| 20 | A-N8 (NOTE), B-N3 (NOTE) | `DatumAt` site is the caller's choice; `Middle` is a site the approved text does not name | BILATERAL, same severity. Merged: B SILENT-2 |
| 21 | B-m8 (MINOR) | No row at any scalar but `f64`; CI `interval` job skipped | UNILATERAL (B); B marks it "unsure" |
| 22 | B-N1 (NOTE), A-C7 + style item list (unlab.) | `SomeRefused::Zero` means two things | BILATERAL; B NOTE, A unlabelled ("likely") |
| 23 | B-N4 (NOTE) | `of_face_region` lists each corner three times; `farthest` quadratic in known points | UNILATERAL (B). A-st19 touches only `farthest`'s per-point allocation |
| 24 | B-N6 (NOTE), A-st16 (style) | `of_span` now evaluates three times and allocates for every existing caller | BILATERAL; NOTE in B, style in A. B adds `Reach: Clone` deep copy |
| 25 | B-N7 (NOTE) | The "curved pair" probe makes its All claims on a line; no curved reach gets an All claim | UNILATERAL (B). A's C8 says the probes stand |

Style (second table; duplicates of rows above already merged there):

| Id | Claim | Coding |
| --- | --- | --- |
| A-st1, B-S1 | "least \|x\| on an interval" spelled 3–4 times; floor recomputed apart from `near` | BILATERAL |
| A-st4, B-S2 | `AllZero::over` / `AllNonzero::over` and accessors written twice | BILATERAL |
| A-st9, B-S21b | `slack = 1e-12·(1+scale)` (A: too loose; B: no reason at the site) | BILATERAL |
| A-st10, B-S7 | The fuzz's `AllZero` arm probably never executes | BILATERAL |
| A-st19, B-S16 | `Against::at` builds a `Vec` and a `Cover` per point | BILATERAL |
| A-st18, B-S18 | `Tilt` as a `&dyn Fn` (A: unnamed pair; B: claim cannot say its tilt later) | BILATERAL, loose |
| B-S5 | Comment invariants nothing enforces | BILATERAL in part (A-m7, A-m5, A-st7 name three of the four) |
| B-S14, A spec deviations | Disclosed-but-unscheduled choices | BILATERAL; classification differs (§4) |
| A-st6 | "made by two doors and nothing else" is false: four things make a claim | UNILATERAL (A), CONTRADICTED BY THE OTHER: B-S6 "the first is true of the types" (B's C7 table still calls `farthest` "a third public maker") |
| A-st2 | One-point `stand_off_range` is a second spelling of a point's distance; plane/sphere/cylinder copies unfiled | UNILATERAL (A) |
| A-st5 | "Every other deciding door returns a `Sign`" is untrue and unenforced | UNILATERAL (A) |
| A-st11 | Row helper `known` matches within 1e-12, the code by exact coordinates | UNILATERAL (A); B-S17 cites the helper for another point |
| A-st12 | `Reach`'s doc and `extent.rs` header do not say a reach holds known points | UNILATERAL (A) |
| A-st13 | Approved text vs `Ball`/`Measured`/`Face` variants holding no cover | UNILATERAL (A) |
| A-st14 | `Reach::Region` / `Region` / `region()` naming; `held()` | UNILATERAL (A) |
| A-st20 | `Against::Surface` doc is a hand-kept second copy of the signed/unsigned split | UNILATERAL (A) |
| A-st21 | PR body's "row filed" for the spline may not be the row meant | UNILATERAL (A) |
| B-S3 | `Sign` → `NonzeroSign` matched by hand four times | UNILATERAL (B) |
| B-S8 | Floor check one-sided; "Exact on a point" has no row | UNILATERAL (B) |
| B-S11 | `replace_face.rs:2622`, `intersect.rs:539` describe `Reach::Region` stalely | UNILATERAL (B) |
| B-S17 | `Reach::known()` is a bare list; no door for "this vertex's known point" | UNILATERAL (B) |
| B-S19 | `AllRefused::InBand` for a definite crossing reads oddly | UNILATERAL (B) |
| B-S20 | `decided` computes `mid_param` twice, interval to swing and back | UNILATERAL (B) |

Counts (rows of the first table): BILATERAL 20 (row 5 partial); UNILATERAL A 2 (rows 4, 19); UNILATERAL B 3 (rows 21, 23, 25).
Bilateral by label pair (A/B): MAJOR/MAJOR 2; MAJOR/MINOR 1; NOTE/MAJOR 1; MINOR/inside-MAJOR 1; MINOR/MINOR 5; MINOR/NOTE 1; MINOR/SILENT 1; NOTE/MINOR 1; NOTE/NOTE 1; NOTE/unlab. 4; unlab./NOTE 1; style/NOTE 1.
Style: bilateral 8, unilateral A 9 (one contradicted), unilateral B 6.

## 2. The tally

| MAJOR | (a) unilateral and MAJOR | (b) class | (c) dedup | (d) demonstrated by execution in the text | Enters |
| --- | --- | --- | --- | --- | --- |
| A-M1 | NO: B-M1 is the same defect | code/contract | with A-st18, SILENT-1 | yes: probes P1, P2, command and output shown | NO |
| A-M2 | NO: B-M2 is the same defect | code | with A-st7 | yes: probe P3 output | NO |
| A-M3 | NO: B-m4 raises it (as MINOR) | code (census names) | with SILENT-5 | yes: red roster row, head against base, command shown | NO |
| A-M4 | YES: nothing in B on `gated_to!` or `ci-filter.py` | test-gap (rows not run at the gate) | with A-st8 | yes, with a caveat: `echo crates/geom-brep/src/claim.rs \| python3 scripts/ci-filter.py --files - --notices n.txt`, output shows `TEST_FILTER=not (… claim::rows …)` and the "gated: … skipped" notice | **YES** |
| B-M1 | NO: A-M1 (and A-m3 for part (b)) | code/contract | — | yes: `rp2` output (a), (b) | NO |
| B-M2 | NO: A-M2 | code | — | yes: `rp1` output | NO |
| B-M3 | IN PART: band half is A-N2; `against` half is B only | contract/API | with SILENT-3 | NO: the report labels it "BY-INSPECTION (read …), likely" | NO |

**Tally: A 1 (A-M4), B 0.**
Caveat on A-M4 (d): the evidence is an executed CI-filter query with its output, the nearest listed kind being "a measured wrong value, with the command or output shown"; it is not a red probe, a mutant, a compile-fail pin or a red CI row. Its corollary ("every mutant in the PR's own table … would be green at the gate") is stated, not run. If (d) is read strictly as the five named kinds, the tally is A 0, B 0.
B's C11 says the six `claim::rows` were in the PR's own default-ε run (A says the same), which does not contradict A-M4: A-M4 is about a diff that edits only `claim.rs`.

## 3. Unilateral MINORs

No whole MINOR id in A is unilateral; one in B is. Split out of bilateral ids, the unshared parts are:

A only (0 whole ids; 3 sub-parts, all inside A-m6, each with a surviving mutant in A's table):
1. `farthest`'s comparison is unpinned (O6 "keeping the nearest" survives). B's C7 table marks `farthest` "hold".
2. `Region::holding` without its hull is unpinned (O7 survives).
3. `DatumAt::Along` and `DatumAt::Fixed` are never built by a row (O9 survives).

B only (1 whole id; 1 sub-part):
1. B-m8: no row at any scalar but `f64` (marked "unsure").
2. Inside B-m7 / B-S9: `within` checked at the low end only; `over`'s high end unpinned (B's O4 survives). A's containment mutant R3 ("always passing") is red and A says nothing of the high end.

## 4. Severity and classification divergences on bilateral findings

1. Roster reds (row 3): A MAJOR, B MINOR.
2. Claim does not hold its band (row 5): A NOTE ("the tree's convention"), B MAJOR ("wrong shape rebuilt under all of them").
3. Disjoint bounds decided (row 8): A separate MINOR, B part of MAJOR M1.
4. `of_closed_face` (row 10): A MINOR, B NOTE.
5. Compile-fail codes unenforced (row 14): A NOTE, B MINOR.
6. `Against::Line` with `dir` along `normal` (row 12): inside A's MINOR, a NOTE in B.
7. Filed row citing absent items (row 13): A MINOR, B a SILENT bullet only.
8. `of_span` cost (row 24): A style, B NOTE. `SomeRefused::Zero` (row 22): A unlabelled, B NOTE.
9. Per-claim verdict on C6, same finding (row 6): A "stands as the row words it", B "falsified as worded".
10. Spec-deviation class: "a ball refused" is "an improvement" in A and "a narrowing, unscheduled" in B; the signed line form is under "Reported" in A ("a choice left to the unit") and under SILENT in B.

## 5. Interruption, truncation, or sight of the other's work

- Neither report is cut off: both end with a complete "What I executed, and what I only read" section.
- Both disclaim contact. A: "I read no other review of this PR, no review branch and no PR comment", and knows the hosted job "closure red reported on the PR" "only by its name and conclusion". B: "I saw no other review of this PR."
- Declared incompleteness, A: one slow row stopped at 300 s ("not a result"); Q8 "not fully exercised" (`extent.rs` read whole only 1500–2070); C1 tallies not re-run; N5 not timed on the base; mutant ids skip O13 ("21 mutants planted, 20 valid").
- Declared incompleteness, B: Q2 "not the `git blame` half"; `extent.rs` "not the whole file"; no full local suites, nothing at the interval scalar; `AllNonzero::at`'s mutant not re-planted; three of the PR's mutants re-planted against A's five.
- Shared scaffolding (C1–C11, Q1–Q8, the rubric, DEMONSTRATED, SILENT, the verdict string, a probe file named `review_probes.rs`) reads as a common brief; nothing in either text quotes or cites the other.
- One label worth a look: B cites "R1" three times (C3, C8) for the far-distance mutant without defining R-numbers anywhere in its text; A's mutant table defines R1 as exactly that mutant. The texts do not say whether the label comes from the PR's own table. B is also inconsistent on it: C8 "R1 two" rows, C9 "(fuzz, slab, strip)".
- Wording in B's C11, "8081 passed / 1698 skipped (the six `claim::rows` among them)", is ambiguous as to which group the rows were in; A says they "ran at all three ε".
