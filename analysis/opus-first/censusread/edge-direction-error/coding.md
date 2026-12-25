# Blind coding of reviews A and B by rule 6

## 1. Defects

DEMO = DEMONSTRATED, INSP = BY-INSPECTION, "-" = not raised. "In M1" = stated inside that finding or in a claims section, with no severity of its own.

| # | Defect | Coding | Sev. A | Sev. B | Class | Evidence A / B |
|---|---|---|---|---|---|---|
| 1 | A touch at a corner with a spline edge beside a spline face goes from pass to undecided (`census.rs:13319`; B adds `half_edge_tangent`, `:13413`) | BILATERAL | MAJOR (M1) | MAJOR (M1) | code | DEMO / DEMO |
| 2 | That loss is undisclosed: the PR body, the README's *Not yet* and the filed P1 cover the wedge only | BILATERAL | in M1, claim 11 | in M1, claim 11, style Q5 | doc-claim | INSP / INSP |
| 3 | Three slow rod rows are red on the head, in the PR's own new tier 3′ check (`a_rod_crossing_…:701`) | UNILATERAL B | - | MAJOR (M2) | test-gap (broken pin), possibly code | - / DEMO (hosted run) |
| 4 | A fourth rod row is red (`:742`, `EndpointStart`), in minting; B thinks it is probably main's | UNILATERAL B | - | in M2, not laid on the PR | code | - / DEMO, cause unchecked |
| 5 | `1/sin θ` in the crossing arm's bound is unpinned, and the row's "Red with…" is untrue | BILATERAL | MINOR (m1) | MINOR (m1, style Q3) | test-gap | DEMO / DEMO |
| 6 | `turned_band`'s charge has no row | BILATERAL | MINOR (m2) | MINOR (m2) | test-gap | DEMO / DEMO |
| 7 | The arm-choice premise in `along_tangency` has no row | BILATERAL | MINOR (m2) | MINOR (m3, mutant 20) | test-gap | DEMO / DEMO |
| 8 | `meet`'s handling of rays with an error has no row | BILATERAL | MINOR (m2) | MINOR (m3, mutant 9) | test-gap | DEMO / DEMO |
| 9 | The error of a cut ray has no row | BILATERAL | MINOR (m2) | MINOR (m3, mutant 17) | test-gap | DEMO / DEMO |
| 10 | The drift of a chord (`of_chord`) has no row | UNILATERAL A | MINOR (m2) | - | test-gap | DEMO / - |
| 11 | The `shorter²` scaling of `slip` in `stray_over` has no row | UNILATERAL A | MINOR (m2) | - | test-gap | DEMO / - |
| 12 | The drift in `clears` and in `off_reach` has no row (mutants 15, 16) | UNILATERAL B | - | MINOR (m3) | test-gap | - / DEMO |
| 13 | `lean` set to 0 survives (19) | UNILATERAL B | - | MINOR (m3) | test-gap | - / DEMO |
| 14 | The planes' parting in a lens has no row (22) | UNILATERAL B | - | MINOR (m3) | test-gap | - / DEMO |
| 15 | A tangency taken as an edge's own direction survives (12) | UNILATERAL B | - | MINOR (m3) | test-gap | - / DEMO |
| 16 | Not halving the arm to the shortest stretch survives (8) | UNILATERAL B | - | MINOR (m3) | test-gap | - / DEMO |
| 17 | A face plane's own error is not charged against another sheet's ray: 38 of 4,028 rests read as crossings | UNILATERAL A | MINOR (m3) | - | code | DEMO (link level) / - |
| 18 | `turned_band` leaves out the first-order term in the normal's error | BILATERAL | MINOR (in m3, claim 7), **divergent** | NOTE (n1) | code | INSP / INSP |
| 19 | Spline edges between faces tangent along them, or with one surface on both sides, lose their reading | BILATERAL | MINOR (m4), **divergent** | NOTE (n2) | code | DEMO at `along_faces`, else INSP / INSP |
| 20 | `curved.rs:692` decides on the sign of a spline's end slope, and is unfiled | UNILATERAL A | MINOR (m5) | looked at, not called a defect (claim 8) | code | INSP / - |
| 21 | "The shortest stretch" in the README and `ground.rs:297` is only the shortest of the first unbroken run | UNILATERAL A | NOTE (n1) | - | doc-claim | INSP / - |
| 22 | Edges with small `sin θ · extent` have no direction, where main decided | UNILATERAL A | NOTE (n2) | - | code | DEMO (fuzz) / - |
| 23 | `nextest.toml:2408` says 19 s for a row that took 359 s | UNILATERAL B | - | MINOR (m4) | doc-claim | - / DEMO |
| 24 | `link/README.md` gains binding design text; Ev's agreement was not traced | UNILATERAL B | - | none (deviations) | doc-claim | - / INSP |
| 25 | `turned_band`: 40-odd lines of doc for about ten of code, arguing away the larger term | BILATERAL | style, sure | style, sure | structure-style | none / none |
| 26 | `no_bend` returns poison held by convention; use `Option` | BILATERAL | style, likely | style, likely | structure-style | none / none |
| 27 | Error combination written by hand at least six times | UNILATERAL A | style, sure | - | structure-style | none / - |
| 28 | `TangentFan::Edge.way: Option<bool>` carries a test's case | UNILATERAL A | style, sure | - | structure-style | none / - |
| 29 | `Stray::within` repeats `Error::Within` and is silently cleared | UNILATERAL A | style, likely | - | structure-style | none / - |
| 30 | The factor 3 in `strays` has no reason given | UNILATERAL A | style, likely | - | structure-style | none / - |
| 31 | `along_tangency` is long, with shadowing and an obscure loop | UNILATERAL A | style, likely | - | structure-style | none / - |
| 32 | `Link::tangent_of`'s doc is out of date | UNILATERAL A | style, sure | - | doc-claim | none / - |
| 33 | `link::Error` is too general a name | UNILATERAL A | style, unsure | - | structure-style | none / - |
| 34 | The cut torus row drops every `CensusUndecidable` before asserting | UNILATERAL A | style, unsure | - | test-gap | none / - |
| 35 | `splined` and `beside_a_spline` ask one question in two spellings | UNILATERAL B | - | style, sure | structure-style | - / none |
| 36 | One error passes through six carriers; `Corner` and `Edge` take it differently | UNILATERAL B | - | style, likely | structure-style | - / none |
| 37 | `Reading`'s `slack` beside `drift`; `drifted` replaces, so call order matters | UNILATERAL B | - | style, unsure | structure-style | - / none |
| 38 | `CurvedUnread::Unreadable` now covers four causes | UNILATERAL B | - | style, likely | contract-API | - / none |
| 39 | Zero by the key holds for line and conic edges too; the PR body speaks only of splines | UNILATERAL B | - | style, unsure | doc-claim | - / none |

Not coded, because neither report calls them defects: the disclosed uncharged cubic term, fuzz outliers, and each report's "not checked" list.

## 2. Headline

- **39 defects: 11 bilateral, 14 unilateral A, 14 unilateral B.**
- **Not every MAJOR is bilateral.** Two distinct defects were raised as MAJOR: #1 is bilateral at MAJOR, #3 is unilateral B.
- Unilateral A: 0 MAJOR, 4 MINOR (#10, 11, 17, 20), 2 NOTE (#21, 22), 8 style (#27 to 34).
- Unilateral B: 1 MAJOR (#3), 6 MINOR (#12 to 16, 23), 0 NOTE, 5 style (#35 to 39), and 2 with no severity of their own (#4, inside M2; #24).
- Severity divergences: #18 and #19, both MINOR in A and NOTE in B.
- The MINOR counts are of split defects. A's m2 holds six mutants and B's m3 nine, so they exceed the reports' own numbering.

## 3. Tally: 1 (#3, found by B, missed by A)

| Condition | #1 spline-face corner | #3 red rod rows |
|---|---|---|
| (a) unilateral and MAJOR | **No**: both, MAJOR | Yes |
| (b) class | code | Yes: test-gap or code, both eligible |
| (c) dedup | one defect with #2 | Yes: three rows, one check, counted once |
| (d) by execution | yes, both | Yes: red rows in a hosted run |
| (e) fair pair | see below | Yes on the reports' text; item 4 not checkable |
| Enters | **No** | **Yes** |

Close calls:
- **#3, (a).** A names the same run (51806902108), but only as "slow rows not back" and "not checked". It never says that a row is red, so it did not raise the defect. If naming the unread run counted as a mention, the tally would be 0.
- **#3, (b).** B suspects the new pin rather than the kernel, without rebuilding a body. Either way it is a failing row and not a doc finding.
- **#3, (d).** B read the log of the PR's own run and did not run the rows. The rule names "a red CI row". The run was cancelled after 3 h, but these rows had finished. The failing line is a check that this PR adds, so main's state does not matter to it.
- **#4.** It is under B's M2 heading but has another cause, and B says that it is probably main's. B did not raise it as a blocking defect of this change, so it is not a second candidate.
- **(e).** Neither review reads as interrupted: both have a verdict, all 13 claims and a style section. Single runs were cancelled, killed or timed out in both. The rule file does not give "item 4", so I could not check the pair against it.
- **Independence.** Each report discloses a glimpse of the other lane. A saw the name of B's loft test, and says that its own loft probe already had its result on main. That bears on #1 being bilateral, and not on #3. If #1 were instead coded unilateral, it would meet (b) to (d).
- **Splits with no effect on the tally.** #17 and #18 share a cause (`κρ`) but are two sites, and B raised only the wedge. #20 is unilateral because B dismissed it. #10 and #12 are drift at different functions. #27 and #36 are duplicated arithmetic against too many carriers.

## 4. The reports

| | A | B |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |
| MAJOR | 1 | 2 |
| MINOR | 5 | 4 |
| NOTE | 2 | 2 |
| Style | 10 | 9 |
| Executed | Yes: local builds, link and direction fuzz, 60 random pockets, 16 mutants, loft probe on head and merge base, one hosted probe | Yes: lib rows at three ε, four fuzz probes, 23 mutants, loft probe on head and merge base; read a hosted run's log |
