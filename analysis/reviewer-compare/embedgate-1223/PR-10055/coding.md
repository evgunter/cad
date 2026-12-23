# Correspondence coding, PR 10055, frozen commit `2ac286466bc`

Coded blind from reports A and B under rules 6 and 7. Severity and confidence are each report's own words; "n/s" is not stated. "Demonstrated" means by execution. The code was read (not run) only to settle pairings.

## Findings

| # | Finding | Held by | Coding | A: severity, confidence, basis | B: severity, confidence, basis | Divergence |
|---|---|---|---|---|---|---|
| 1 | "Concedes no more" (issue row line 15, PR body) is false: the bound is unchanged, but head certifies near-pole pairs main refuses (boundary up to about 50 floats short of the pole), so the fixed-angle concession is newly reachable and passes ε on large spheres | A MAJOR 1 and the line-15 half of A MINOR 2; B F1 (and claim 4) | BILATERAL | MAJOR, likely; demonstrated at reader level | MINOR, sure; demonstrated on hand-stated frontiers | **Severity: MAJOR / MINOR.** B adds "treat it as MAJOR" if spheres over R ≈ 45 at 1e-12 are in scope. Fact: no conflict on the mechanism or the ~50-float limit. A also ran valid tilted bodies that only head certifies; B built none. Neither has a wrong certificate on a body. Remedy: A offers a gate on `R·slack` or a text correction; B asks for the sentence |
| 2 | Issue row line 46 ("no body ... stand near the whole slack") is contradicted by bodies whose vertices stand at 0.45 to 0.9 slack | A MINOR 2, second half | UNILATERAL A | MINOR, sure; demonstrated | - | Claim-only. B says it built no such body, which does not dispute it |
| 3 | `pole_band`'s doc, "the key adds nothing", holds only while `R·slack < ε` | A MINOR 3 | UNILATERAL A | MINOR, sure; inspection plus #1's run | - | B's claim 5 passes "not using the key" by inspection, without this limit. Doc-only |
| 4 | `crates/topo/README.md:679-680` says a pole is read from the verdict; step 2 decides it by chart slack | A NOTE 4 | UNILATERAL A | NOTE, likely; inspection | - | Doc-only |
| 5 | The slack's width is loosely pinned by the rows (between the few-float cases and 2×), so `a_shared_vertex_near_the_pole_is_not_at_it`'s "*Breaks if*" holds only from 2× up | A NOTE 7 (slack halved), last style bullet; B F4 | BILATERAL | NOTE, n/s for the 0.5× mutant, demonstrated; the upper side a style item, sure, by inspection | NOTE, sure; demonstrated (0.5× and 1.9× survive) | None |
| 6 | `<` for `<=` at the slack survives: boundary unpinned | A NOTE 7 | UNILATERAL A | NOTE, n/s; demonstrated | - | Test gap |
| 7 | "First box at a pole" for "farthest" survives: no row has two boxes at different short distances | A NOTE 7 | UNILATERAL A | NOTE, n/s; demonstrated | - | Test gap |
| 8 | A joint taken by its nearer end in step 2 survives (pre-existing condition; every joint mark is a point) | A NOTE 7 | UNILATERAL A | NOTE, n/s; demonstrated | - | Test gap, pre-existing |
| 9 | `POLE_REACH_SLACKS` is pinned by no row (cost only) | A NOTE 7 (halved); B claim 7 (set to 0) | BILATERAL | NOTE, n/s; demonstrated | unlabelled, n/s; demonstrated | None; both call it harmless |
| 10 | "Two copies of one face are not read" is asserted only for faces that leave the strip | A, test-quality rating | UNILATERAL A | unlabelled, n/s; inspection | - | Test gap |
| 11 | The refusal inside the strip without a shared vertex is guarded by no row: step 2 asked at the pole's latitude instead of `south`/`north` leaves 42 rows green, and the "strip" cells run a float past the pole | B F2 (also B style Q3) | UNILATERAL B | - | MINOR, sure; demonstrated (surviving mutant) | A says step 2 gates every such pair (true of the code) and lists "shared vertex not asked" as killed, a different mutant. The code confirms the strip cell's far end is a float past the pole |
| 12 | Issue row lines 47 and 59: "about 1e-15·R, far inside the bound" is ε itself at R = 1000, so the owed remedy might decline that ball | B F3 | UNILATERAL B | - | NOTE, sure on the arithmetic; inspection | A calls the row's 45 / 90 / 1.12e-14 arithmetic right, which are other figures. Doc-only |
| 13 | Step 1's comment says the band ends at "the joints' own latitudes"; the code ends it at any boundary box, rows included | B F5 (also B style Q4) | UNILATERAL B | - | NOTE, sure; inspection | A NOTE 5 states the same fact about the code but not the text defect. Doc-only |

### Style

| # | Finding | Held by | Coding | A | B | Divergence |
|---|---|---|---|---|---|---|
| 14 | The strip contract ("each reader accounts for it") is prose; nothing enforces it | A style 1; B style Q2 | BILATERAL | marks most, likely; inspection | matters most, likely; inspection, citing #11's mutant | None |
| 15 | The concession is a geometric tolerance stated as a bare angle, with no R or ε in the function | A style 2; B second Q7 | BILATERAL | marks most, sure; inspection | unsure; inspection | Weight and confidence: A marks it most, B unsure. A adds that `chart_slack` carries two meanings |
| 16 | `pole_band(boundary, cells)`: two same-typed arguments, a swap compiles | A, idiom rating; B first Q7 | BILATERAL | unlabelled, n/s; inspection | unsure; inspection | None. B adds that two of three calls pass `[]` |
| 17 | "Move n floats" is written several times | A style 4; B style Q1 | BILATERAL | sure; inspection | sure; inspection | Count: A four places, B three (it groups the in-row folds) |
| 18 | `pole_band`'s doc is far longer than its body | A style 5; B style Q2 | BILATERAL | sure; inspection | likely, matters most (shared with #14); inspection | Weight only |
| 19 | `on_sheet` returning the slack couples two tolerances, for a value that never varies | A style 3 | UNILATERAL A | likely; inspection | - | **Opposite judgement**: B's idiom rating praises the return as avoiding a recompute |
| 20 | `pole_band`'s south and north halves are mirrored by hand | A style 5, second half | UNILATERAL A | sure; inspection | - | - |
| 21 | Stale wording at `clearance.rs:7438` ("at most that pole") | A style 6 | UNILATERAL A | likely; inspection | - | - |
| 22 | Sweep: `chart_regular` compares with the pole's latitude strictly and one-sidedly; may be the same class | A style 7 | UNILATERAL A | unsure; inspection | - | - |

Not coded as findings: each report's confirmations of the claims, its unrun lists, B's remark that head refuses some cells main reads at function level (offered as no regression on any body), and B's slow test that is red with main's `pole_band` too.

## Unsure pairings

- **A MAJOR 1 with B F1 (#1): sure of the pairing.** Same sentence, same mechanism, same limit.
- **#2 split from #1.** A MINOR 2 covers two sentences. Line 15 is #1's; line 46 is a separate claim B never faults. Folding it into #1 gives one fewer A-only.
- **#3 split from #1.** Both come from the slack not knowing R. Kept apart because it is a different sentence with its own correction. Folding it gives one fewer A-only.
- **#10 against #11.** Both say the strip is under-tested. A's gap is overlapping faces inside the strip (a station question, vertex shared); B's is cells inside the strip with no shared vertex (step 2's condition). One row need not close both, so unpaired.
- **#13 against A NOTE 5.** A states the fact, as a confirmation, and faults no text. Unpaired.
- **#15.** A leads with `chart_slack`'s double meaning, B with the missing R. Paired on the shared part, "no R in it".
- **#5.** A splits it over a mutant and a style bullet, B has one finding; coded once.

## Totals

- Distinct findings: 22 (13 substantive, 9 style)
- Bilateral: 8 (#1, 5, 9, 14, 15, 16, 17, 18)
- Only A: 11 (#2, 3, 4, 6, 7, 8, 10, 19, 20, 21, 22), of which MINOR: 2 (#2, 3)
- Only B: 3 (#11, 12, 13), of which MINOR: 1 (#11)
- Severity divergences: 1 (#1, MAJOR / MINOR). #15 and #18 differ in weight or confidence only.

## Tally (rule 6)

**Nothing qualifies.**

- The only MAJOR in either report is #1. It is bilateral, so it fails (a) whatever its class or demonstration.
- #11 is the strongest unilateral finding: test-gap, demonstrated. It was raised as MINOR, so it fails (a).
- Every other unilateral finding is MINOR or below.

(e) was not needed for this result. Neither report shows an interruption or a glimpse of the other. They name different baselines (A the merge-base `2c673e2a6d`, B main `96df2b587a`); whether the briefs were equal is not visible from the reports.
