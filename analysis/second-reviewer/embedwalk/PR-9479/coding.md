# Blind coding, PR 9479

Read: `rules-6-7.md`, `A.md`, `B.md`, nothing else. Neither report was checked against the code.

Key: `A2` is a numbered finding, `A-S2` a style finding. DEM = DEMONSTRATED, INSP = BY INSPECTION. "unlabelled" means the report gave no evidence label; style findings carry a confidence (sure / likely / unsure) and no severity, shown as "style". A finding that bundles several defects is split into one row per defect; the same defect raised twice in one report is one row.

## Correspondence table

| # | Finding | Review A | Review B | Coding |
|---|---|---|---|---|
| 1 | Closed-end fallback turns `a_revolved_ball_holds_only_after_it_splits` (closure) red at the head; the PR body does not disclose it; the test must be re-pointed | A1 MAJOR DEM; A4 (nondisclosure); A-S7 (the `splits > 0` class) | B1 MAJOR DEM; B6 | BILATERAL |
| 2 | The body says the unit sets and census cover the fallback, which went in after the slow sets; they do not cover it | A1 (within the MAJOR); A-S9 style, likely | B1 (within the MAJOR); B6 | BILATERAL |
| 3 | Consecutive-links-must-meet check has no pin | A2 MINOR DEM | B2 `meet`, `ordermeet` MINOR DEM | BILATERAL |
| 4 | Halving order has no pin | A2 MINOR DEM | B2 `order` MINOR DEM | BILATERAL |
| 5 | Halving / the closed-form row path has no pin (`CHAIN_HALVINGS` included) | A2 MINOR DEM; A-S9 | B2 `halv0` MINOR DEM | BILATERAL |
| 6 | Westmost run's strict-apart check has no pin | A2 MINOR DEM | B2 `apart` MINOR DEM | BILATERAL |
| 7 | Box whose top edge is the station's latitude read as Below: mutant survives | A2 MINOR DEM | B2 `vedge` MINOR DEM ("harmlessly") | BILATERAL |
| 8 | `winding.abs() <= 1` has no pin | A2 MINOR DEM | not raised | A ONLY |
| 9 | Declining on a net-zero run has no pin | A2 MINOR DEM | not raised (see 36) | A ONLY |
| 10 | Pole-band check on the station has no pin | A2 MINOR DEM | not raised (see 39) | A ONLY |
| 11 | `row.reverse()` for a backward use has no pin | A2 MINOR DEM | not raised | A ONLY |
| 12 | `closes` check has no pin | A2 MINOR DEM | not raised | A ONLY |
| 13 | Consulting the other face's chain survives; the witness-analog pin cannot say which face's chart placed the column | A2 MINOR DEM; A-S6 style, sure | not raised | A ONLY |
| 14 | Fallback's `lo` arm has no pin; its pin was added and then deleted on the branch | A2 MINOR DEM; A-S11 style, likely | not raised (see 37) | A ONLY |
| 15 | `CHAIN_VISITS` is a work bound no row guards | A-S9 style, likely | not raised | A ONLY |
| 16 | The reading assumes more than 9355's P (face on its sense's side of its loop, simple lifted loop); the text calls this P and contradicts P's own docs; "left of C" holds for one sense only | A3 MINOR INSP; A-S10 style, likely | not raised (B4 has the same headline on another ground, see 17) | A ONLY |
| 17 | The rows' chart overrides the door at a shared edge (`OnEdge`/`OnVertex`), so points on or beside the edge can be placed off the face, within P's concession | A7 NOTE DEM; A9 NOTE unlabelled | B4 NOTE INSP | BILATERAL |
| 18 | "Only a test changed since `6fb4c3c58b`" is untrue: `57d6bcaca0` changes production code | A4 MINOR DEM | B5 NOTE INSP | BILATERAL |
| 19 | Unit-set runs are on `081168ce88`, not the head | A4 MINOR DEM | B5 NOTE INSP | BILATERAL |
| 20 | Base sweep failures are 24, not the body's 23 | A4 MINOR DEM | B6, unlabelled, in passing | BILATERAL |
| 21 | The first four mutants ran on `af56488064`, not the head | not raised | B5 NOTE INSP | B ONLY |
| 22 | Stale "placement is the point door's" text (`injective.rs` ~218, `clearance.rs` ~135) | A5 MINOR INSP; A-S8 | B4 MINOR (inside a NOTE) INSP | BILATERAL |
| 23 | `chain_parity.rs` still calls itself the one loop both readers run | A5 MINOR INSP; A-S8 | B-S1 style, sure | BILATERAL |
| 24 | `a_station_outside_its_column_or_band_refuses` is misnamed: its column half now reads | A5 MINOR INSP; A-S11 | B-S5 style, sure | BILATERAL |
| 25 | Undocumented limit: a station at a latitude the loop never crosses is never placed | A8 NOTE DEM | not raised | A ONLY |
| 26 | Undocumented limit: beside a curved row nothing closer than about 1e-9 is placed | A8 NOTE DEM | not raised | A ONLY |
| 27 | New P1 row omits that a suite body (`two_lunes`) reaches the reading | A11 NOTE unlabelled | not raised | A ONLY |
| 28 | New P1 row could say the requirement came in as a side effect of 9355's fix pass, falsifying that body's claim | not raised | B7 unlabelled | B ONLY |
| 29 | `SphereChain::winding` is a further ray-parity reader with its own work bounds | A-S1 style, sure | B-S1 style, sure | BILATERAL |
| 30 | `sphere_chain` is a third copy of the row-kind dispatch and re-spells `pieces_of` | A-S2 style, sure | B-S2 style, sure | BILATERAL |
| 31 | `RowPiece` holds indices into a `Boundary` nothing ties to the chain | A-S3 style, likely | not raised | A ONLY |
| 32 | A run's side is read from its last link; the dependency on the meet check is not stated | A-S4 style, likely | not raised | A ONLY |
| 33 | Box-edge pin is negative-only; the rest face has no positive assertion | A-S5 style, likely | not raised | A ONLY |
| 34 | Both chains are built before any station needs one | A-S12 style, unsure | B-S4 style, likely | BILATERAL |
| 35 | Inline copy of `Candidate::station_door`'s closure (pre-existing) | A-S13 style, unsure | not raised | A ONLY |
| 36 | `runs_ccw` declining on any net-zero run is over-conservative | not raised (see 9) | B-S3 style, likely | B ONLY |
| 37 | Fallback row's check is one-sided: a station west of its column would pass | not raised (see 14) | B-S6 style, likely | B ONLY |
| 38 | Column row cites `clearance::station_off`, renamed by this PR | not raised | B-S7 style, likely | B ONLY |
| 39 | `places_off`'s band check is redundant on the composed path | not raised (see 10) | B-S8 style, unsure | B ONLY |
| 40 | Parent lunes row's 2026-12-14 table is stale on main, with no pointer to the new P1 | not raised | B-S9 style, likely | B ONLY |

Not coded as findings: statements that something was checked and holds (A6, A9's and A10's confirmations, B3), scope disclosures (Q8), and the reviewers' own process notes (A12's co-author line, B's scratchpad accident).

## Counts

- Bilateral: **17** (1-7, 17-20, 22-24, 29, 30, 34)
- A only: **16** (8-16, 25-27, 31-33, 35)
- B only: **7** (21, 28, 36-40)
- Total: 40

Unilateral findings by top severity: A only has 0 MAJOR, 8 MINOR (8-14, 16), 3 NOTE, 5 style. B only has 0 MAJOR, 0 MINOR, 1 NOTE (21), 1 with no severity given (28), 5 style.

**Severity divergence across the MAJOR line: none.** Row 1 is the only MAJOR in either report and both raise it as MAJOR. Below the line: rows 18 and 19 are MINOR in A and NOTE in B; row 20 is MINOR in A and a passing remark in B; rows 23 and 24 are MINOR in A and style only in B.

## Tally (rule 6)

**Tally: 0** (A only 0, B only 0). No finding stands behind any point.

| Condition | Working |
|---|---|
| (a) unilateral and raised as MAJOR | The only MAJOR is row 1 (A1, B1), and it is bilateral. None of the 23 unilateral findings is a MAJOR. No candidate passes. |
| (b) defect class | Not reached. Row 1 would be code / test. |
| (c) dedup | Not reached. Row 1's parts (red test, nondisclosure) are one defect, counted once in the table. |
| (d) demonstrated by execution | Not reached. Both reports cite red and green CI runs for row 1. |
| (e) fair pair | Cannot be settled from these files; see below. |

Not checkable here:

- **(e), "fail item 4":** item 4 is not in the rules file I was given.
- **(e), interruption or truncation:** both reports read as complete, with verdict, style section and run ids. B finished with its two slow-set runs still going, which it discloses. Whether either session was interrupted has to come from the orchestrator's records.
- **(d):** the run ids are taken as reported; I opened none.

If (e) failed, the pair would be excluded and its tally would be missing data, not zero. Nothing else could change the 0.

## Contradictions

1. **Cut points (row 30).** A-S2 says `cut` and `pieces_of` agree bit for bit, because `PIECES` is a power of two (likely). B-S2 says the different formula gives chain and frontier pieces different cut points (sure). Both cannot hold; the code settles it.
2. **Sense of the face (row 16).** A3 says the face lying on its sense's side of its loop is assumed. B3 says `of_face` comes from the face's sense bit, "so it is observed and not assumed". They may mean different things: B the bit, A the invariant that the bit is right.
3. **Weight of the `vedge` mutant (row 7).** A lists it among "soundness-bearing checks"; B says it survives harmlessly, with 0 bad in its fuzz.
4. **Band check (rows 10, 39).** A lists it as soundness-bearing; B says it never decides on the composed path. Tension rather than contradiction, since A mutated direct callers and B speaks of the composed path.

The reports agree on the verdict, the cause of the red, that the new `Holds` is most likely right, and that no wrong placement was found.

## Close calls

- **Rows 16 and 17 (premise P).** Both reports say P is leaned on further than in 9355. The grounds differ: A3 names unstated assumptions about side and simplicity, B4 names membership at an edge now being decided by the rows. I coded by defect: B4 matches A7/A9, and A3 stands alone. Coding by headline would make row 16 bilateral (18 / 15 / 7).
- **Rows 9/36, 10/39, 14/37.** Each pair concerns the same check but a different complaint: unpinned against over-conservative, unpinned against redundant, and a missing pin for one arm against a one-sided assertion in the fallback's row. Coded separately. Merging all three would give 20 / 13 / 4.
- **Row 20.** B gives the 24 against 23 count only as a comparison note. Counted as raised, since rule 6 asks for mention at any severity.
- **Row 2.** Kept apart from row 1 as a wrong coverage claim. Folding it into row 1 would drop bilateral to 16.
- **Rows 3-14 split per check.** Each report files these under one MINOR. Coded as one finding they would be a single bilateral row, hiding that A named seven unpinned checks B did not.

None of these touches the tally: every finding involved is below MAJOR or belongs to the bilateral MAJOR.
