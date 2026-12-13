# Blind coding: PR 9120, reports A and B, under DUAL-REVIEW-PROTOCOL rule 6

Inputs read: `A.md`, `B.md`, and rules 5 and 6 of `docs/DUAL-REVIEW-PROTOCOL.md`. The first 40 lines of `PR-8359/blind-coding.md` were read for format only. Nothing else was read; the code was not consulted.

Coding conventions used here:

- A finding is one underlying defect (rule 6c). Where one report spreads a defect over several labels (a MINOR and a Style bullet, say), it is one row, carried at the highest severity that report gave it.
- A numbered item that bundles separate defects (A MINOR 3, MINOR 4 and MINOR 5; B MINOR 4; A's "PR body" Style bullet) is split into one row per defect, each inheriting the item's severity.
- "In passing" means the other report states the same fact but does not label it a finding; rule 6 codes that BILATERAL.
- Demonstration: EXEC = a red probe, a surviving or red mutant, or a measured value; INSP = by inspection.
- Style bullets are findings at severity "style"; the report's own confidence word (`sure` / `likely` / `unsure`) is quoted.
- Verdicts (rule 5): both reports read "APPROVE-WITH-FIXES. No MAJOR."
- Rule 6(e), the fair pair, cannot be assessed from the reports alone. Both reports are complete, both give a wall clock (A "about 55 minutes", B "about 2 h"), and neither reports an interruption.

## 1. Findings table

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| F1 | The PR's one "newly certifies" pair (`2v1`×`9v1`, "Refused at edge `21v1` → Embedded") is already `Embedded` on the base `c5f57c3545`; only the body's receipt moves (505/57 → 490/52) | MINOR 1; Style "PR body" bullet (fillet story); Spec deviations | MINOR 1; Spec deviations | BILATERAL, no divergence | doc-or-claim-only (both label it so) | EXEC (probe on main, head and eight mutants) | EXEC (probe on main in a worktree, and head) |
| F2 | Docs still describe the removed lever: `PIECES`, `SELF_INTERSECTION_COLUMN`, `SELF_INTERSECTION_CORNER_DEPARTS`, `SELF_INTERSECTION_MONOTONE` in `injective.rs` (claim 10 falsified) | MINOR 2; adds `docs/predicate-dimension-audit.md:820, 821, 832` (and 825), which B does not cite | MINOR 2 (the four in-file sites); Style "Class" remark | BILATERAL, no divergence. A's ledger site is extra; see judgement calls | doc-or-claim-only | INSP ("BY-INSPECTION, sure") | INSP ("BY-INSPECTION") |
| F3 | `a_cap_lean_inside_the_band_is_read_by_its_side`: the new must-refuse leg does not pin the cap's sign; green under `cap:zero` and `cap:abs` | MINOR 3 (first bullet); Style bullet `:26017`, `sure` | not raised. Claim 5 says the opposite of the row: it "keep[s] real must-refuse halves (flip and lever each red)"; B built no `abs` kind | UNILATERAL-A, MINOR | test-gap | EXEC (two mutants green on the row) | n/a |
| F4 | `an_end_narrower_than_the_band_is_read_by_its_corners_side`: doc "or its sign is not read" is not pinned; green under `stripend:abs` | MINOR 3 (second bullet); Style bullet `:25989`, `sure` | not raised; claim 5 as in F3 | UNILATERAL-A, MINOR | test-gap | EXEC (mutant green on the row) | n/a |
| F5 | The surviving `monotone:mid` mutant is told from the head by a fixture (sphere cells), and the PR's reason for its survival ("only at a fold" / "at a rounding") is wrong for this site | MINOR 4 | MINOR 4 (lead paragraph) | BILATERAL, no divergence | test-gap, with a claim component | EXEC (two cells: head `false`, mutant `true`) | EXEC (five pole cells: head `false`, mutant `true`) |
| F6 | `monotone:abs` is green: no row has a least eigenvalue decided negative, so the row doc at `:48559` ("Red if … its sign is not read") names a red condition nothing produces | MINOR 4 (last sentence); Style bullet `:48559`, `sure` | not raised (B's kinds are flip / mid / zero / lever) | UNILATERAL-A, MINOR | test-gap | EXEC (surviving mutant) | n/a |
| F7 | `ray:mid` survives every row; no row tells it from the head | in passing, claim 7 (a green cell; "Not told: … `ray:mid` over 96 spike legs") | MINOR 4, second bullet ("Killable by a row on the name; none exists") | BILATERAL (A in passing; they disagree on whether it can be told: B tells it by a refusal's name at two angles) | test-gap | EXEC (surviving mutant, 96 probe legs) | EXEC (surviving mutant; probe scan) |
| F8 | The strip end's `mid` and `zero` mutants survive every row and neither reviewer could build a fixture that tells them | in passing, claim 7 ("Not told: strip end at widths 0, ±5e-324, ±1e-300, ±1e-17, ±1e-12") | MINOR 4, third bullet ("None built") | BILATERAL (A in passing) | test-gap (a coverage limit) | EXEC (surviving mutants; probe) | EXEC (surviving mutants; probe) |
| F9 | `present_vertex_corner` (`pvc` / `vcorner`): `mid`, `zero` and `lever` mutants all green; only `flip` pins the site | in passing, claim 7 (green cells "`pvc:mid/zero/lever`"; "`pvc` not attempted") | MINOR 4, fourth bullet ("nothing tells its sign from its lever") | BILATERAL (A in passing) | test-gap | EXEC (surviving mutants) | EXEC (surviving mutants) |
| F10 | The filed `in_quadrant` issue's sentence "moves cells between two sound readings rather than refusing" is wrong: `in_quadrant`'s band is what refuses thin spikes | MINOR 5 (first bullet) | MINOR 3 (last bullet); claim 11 ("One sentence wrong") | BILATERAL, no divergence | doc-or-claim-only | EXEC (measured `Structural` / `Pair` by reach) | EXEC (scan; `quadrant:sign` mutant) |
| F11 | Both new issues are filed `cost: E` though each owes the work this unit priced `M` | MINOR 5 (second bullet) | in passing, claim 11 ("Both issues P2/E; I would not dispute it") | BILATERAL (B in passing; the two judge it oppositely) | doc-or-claim-only | INSP | INSP |
| F12 | The strip-middle filing says "measured that no buildable body puts a face narrower than the band on these leans' path"; the unit built five candidates | MINOR 5 (third bullet) | not raised | UNILATERAL-A, MINOR | doc-or-claim-only | INSP | n/a |
| F13 | The unit row cites the note as 2026-11-24; the note is headed 2026-11-23 | MINOR 5 (fourth bullet) | NOTE 10 | BILATERAL, **MINOR vs NOTE** | doc-or-claim-only | INSP | INSP |
| F14 | The spike rows' "at a rounding" reading (`1e-17` → `Structural`) is a property of the normals'-sum ray on a corner the still-levered `in_quadrant` does not decide acute (`1−cos θ`), not of the enclosure; the comment at `:7717-7721` says "the sine's sign" | claim 5 ("Mostly held"); Style bullet `:7717-7721`, `:7734`, `sure` | MINOR 3; Style bullet `:24852, :24882, :24934`, `sure` | BILATERAL, **style vs MINOR** | test-gap, with a claim component (B's label "test gap + claim") | EXEC (`1e-9` rad measured the same as `1e-17`) | EXEC (scan over angles and rims; `quadrant:sign` mutant red on three rows) |
| F15 | Three acute rows' in-band legs were loosened from `== Structural` to `Local \| Structural`; nothing pins which | Style bullet `:24335-24342`, `:24485-24491`, `:24519-24525`, `likely`; Spec deviations (as reported by the author) | MINOR 6 | BILATERAL, **style vs MINOR** | test-gap (B's label "test quality") | INSP (notes what moved at θ=1e-7) | EXEC (all three green under `ray:lever` at ε 1e-6) |
| F16 | In-band narrow faces are refused by the pair budget (`Refused(Budget{Pairs 65536})`), not by a distance; `narrow_faces_rows` pins `0.5ε` only | NOTE b | MINOR 5 | BILATERAL, **NOTE vs MINOR** | doc-or-claim-only (B's label "claim/doc"), with a coverage component | EXEC (measured, head and main) | EXEC (measured, head and main) |
| F17 | Contract question: the cap over the base and the strip end's far ends are positions, not rates; read as signs, an end `1e-17` wide at `x=10` is presented | NOTE a ("not a finding against the ruling") | not raised (Style bullet on `enclosure_sign_as`'s doc, F34, is adjacent but is a doc point) | UNILATERAL-A, NOTE | contract-API | EXEC (`END w 1e-17: Ok(true)`) | n/a |
| F18 | Rotation dependence on main and head: sliver and spike at `2Kε` are `Embedded` axis-aligned, `Refused(Budget)` turned or mirrored-turned | NOTE c ("not this unit's") | not raised | UNILATERAL-A, NOTE | code (pre-existing) | EXEC | n/a |
| F19 | Two sweep rows are red on main and head alike, one a must-refuse body reading `Embedded`; the PR does not name its six sweep reds | NOTE d | not raised | UNILATERAL-A, NOTE | observational (pre-existing), with a claim component | EXEC | n/a |
| F20 | A body does tell `leaves_line`'s `mid` and `zero` mutants (`2v1×12v1` turns `Embedded` on the fillet corner) | NOTE e; Style "PR body" bullet ("no body does") | not raised | UNILATERAL-A, NOTE | observational | EXEC | n/a |
| F21 | The PR's row filter gives 675 rows now, not the PR's 534 | claim 7; Style "PR body" bullet, `sure`; Spec deviations | NOTE 7 | BILATERAL, **style vs NOTE** | doc-or-claim-only | EXEC (count measured) | EXEC (count measured) |
| F22 | At ε 1e-12 `ray:lever` is green (the spike row's doc discloses it) | not raised | NOTE 8 | UNILATERAL-B, NOTE | observational | n/a | EXEC |
| F23 | PR item 2 for `present_vertex_corner` names what the band held and not what stands now | not raised | NOTE 9 | UNILATERAL-B, NOTE | doc-or-claim-only | n/a | INSP |
| F24 | One sweep row splits slightly more on the head than on main (994 → 998), no verdict move | not raised (A: "Receipts not compared") | NOTE 11 | UNILATERAL-B, NOTE | observational | n/a | EXEC |
| F25 | `enclosure_sign_as` is the eighth spelling of one reading; seven older sites still write it longhand | Style bullet 1, `sure` | Style bullet 1, `sure` | BILATERAL, no divergence (style) | code (idiom) | INSP | INSP |
| F26 | Under the one name `SELF_INTERSECTION_CORNER`, `present_plane` reads some leans by sign and others at the band, through two closures | Style bullet 2, `likely` | Style bullet 2, `likely` | BILATERAL, no divergence (style) | code (structure) | INSP | INSP |
| F27 | Present-tense docs carry the removed design's rebuttal ("as before", arguments against multiplying by a lever) | Style bullet 7, `likely` | Style bullet 3, `sure` | BILATERAL, no divergence (style) | doc-or-claim-only | INSP | INSP |
| F28 | `injective.rs:7721`, `:10260`: comment lines left unwrapped by the edit | Style bullet 8, `sure` | Style bullet 7, `sure` | BILATERAL, no divergence (style) | doc-or-claim-only | INSP | INSP |
| F29 | `narrow_faces_rows.rs:1-7`: "No body built here puts the narrow face on the leans' own path" is asserted by nothing | Style bullet 9, `likely` (adds that three builder refusals have no row) | Style bullet 5, `sure` (adds that `half_a_band` is half of ε) | BILATERAL, no divergence (style) | test-gap | INSP | INSP |
| F30 | The six "however small" rows each test one magnitude; no row at the subnormal edge the PR body says is left undecided | Style bullet 6, `unsure` | not raised | UNILATERAL-A, style | test-gap | EXEC in part (strip end `Local` at `1e-300`, presented at `1e-17`) | n/a |
| F31 | `leaving` no longer returns `None` on a degenerate scale; it returns `Leaves::Undecided` and `graph_read` may type `Structural` where main returned nothing | Style bullet 11, `unsure` ("I could not build a case") | not raised | UNILATERAL-A, style | code | INSP | n/a |
| F32 | A strictly negative enclosure of any size now types `Structural` where main split until depth | Style bullet 12, `unsure` ("Same verdict in everything I ran") | not raised | UNILATERAL-A, style | code | INSP | n/a |
| F33 | `injective.rs:12645-12650`: two comments merged into one run, hard to parse | not raised | Style bullet 6, `likely` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |
| F34 | `enclosure_sign_as` is documented as "a rate's sign" and also reads sides of lines and an eigenvalue | not raised | Style bullet 8, `unsure` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |
| F35 | `injective.rs:41736`: the row title says a cell "1e-12 across"; it is ±1e-12 | not raised | Style bullet 9, `sure` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |

Judgement calls:

- F2: A's ledger sites (`docs/predicate-dimension-audit.md`) are kept in the same row as the four in-file docs both reports cite, as one defect (lever docs not swept). Coded as a separate row it would be one more UNILATERAL-A MINOR, doc-or-claim-only, INSP.
- F3 and F4: A's MINOR 3 names two rows at two sites killed by different mutants, so it is split. B names both rows in claim 5 but states a different fact (flip and lever red) and reaches the opposite conclusion, so this is coded UNILATERAL-A and not "in passing". Coded as one row, the unilateral-A MINOR count drops by one.
- F7 to F9: A lists the same surviving cells in its claims but labels none a finding; coded BILATERAL "in passing". Read strictly as findings only B raised, they would be three UNILATERAL-B MINORs.
- F11: B states the same fact and declines to dispute it; coded BILATERAL on the convention, though the reports disagree.
- F15: A records the loosening as reported by the author; B's Spec deviations section does not list it among the reported ones.

Not coded (no defect asserted): A MINOR 5 "The germ seed line: not re-run"; A claim 6 on the three acute rows printing `SKIPPED` at ε=1e-6; the `column` lever mutant not built (both reports).

## 2. Counts

- Distinct findings: 35.
- BILATERAL: 18 (F1, F2, F5, F7, F8, F9, F10, F11, F13, F14, F15, F16, F21, F25, F26, F27, F28, F29).
  - Same severity: 9 (MINOR/MINOR: F1, F2, F5, F10; style/style: F25 to F29).
  - Severity divergence: 5 (F13 MINOR vs NOTE; F14 and F15 style vs MINOR; F16 NOTE vs MINOR; F21 style vs NOTE).
  - One side in passing: 4 (A in passing against B's MINOR: F7, F8, F9; B in passing against A's MINOR: F11).
- UNILATERAL-A: 11. MAJOR 0; MINOR 4 (F3, F4, F6, F12); NOTE 4 (F17, F18, F19, F20); style 3 (F30, F31, F32).
- UNILATERAL-B: 6. MAJOR 0; MINOR 0; NOTE 3 (F22, F23, F24); style 3 (F33, F34, F35).

## 3. Tally under rule 6

- (a) UNILATERAL and raised as MAJOR: none. Neither report raises a MAJOR ("No MAJOR" in both verdicts).
- (b), (c), (d): not reached.
- **Tally: 0 for A, 0 for B.**
- Near misses: none at (a). The unilateral findings that would pass (b) and (d) but fail (a) are F3, F4 and F6 (UNILATERAL-A, MINOR, test-gap, EXEC by surviving mutant). F5 is the only finding either report weighs against MAJOR, and it is bilateral: B writes "I built no invalid body the mutant embeds … so not a MAJOR by your rule", and A found "no cell that is not one-to-one that the mutant certifies … and no body".
- Rule 6(e): not assessable from the reports. Both are complete and give a wall clock; neither reports an interruption or truncation. Scope limits each report declares, which are not interruptions: A did not run the tour or compare sweep receipts and notes main's build once replaced the head's in a shared target dir (worked around); B ran 48 of 84 tour bodies under a 7-minute cap and not against real main. Whether the pair meets rule 4 cannot be told from the reports.
