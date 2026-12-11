# PR 8930 — blind correspondence coding (rule 6), reports A and B

Sources read: A.md, B.md, `docs/DUAL-REVIEW-PROTOCOL.md` rules 6–7, `docs/SECOND-REVIEWER-PROTOCOL.md`. Nothing else.
Abbreviations: DEM = DEMONSTRATED, INSP = BY-INSPECTION.

## Verdicts and what each review executed
- **A: APPROVE-WITH-FIXES** (no MAJOR). Ran 7 hosted `probe.yml` runs over sweep/topo/editor-core plus the slow set, all at the **default ε only**: base, inst (uneven-cut / chain instrument), zerospan, loose, peraxis and fallback mutants, and an apex oracle. Also compared per-test CI timings against a near-main run. Did not run the parent-floor mutant (covered by inspection) or the mesh rows.
- **B: NOT-MERGEABLE-AS-IS** (2 MAJOR). Ran base plus 7 mutants (noslack, zerospan, nofloorprobe, loose, parent, peraxis, nodepthprobe), the fallback mutant at default ε and 1e-12, a Crosses oracle, a floor/chain trace, function-level `halves` probes, and a **main-vs-head differential at ε = 1e-6 and 1e-12**. No oracle on the Embedded rows. Mesh, editor-core and the rest of sweep were not run off the default ε.

## BILATERAL (A item ↔ B item: severities; class; evidence A / B)
1. Unnamed slow-row cost on the notch rows: A MINOR-1 ↔ B MINOR 5. MINOR/MINOR; cost; DEM / DEM.
2. `below_floor`'s zero-span branch has no test, so wrong floors survive: A MINOR-2 ↔ B MINOR 4. MINOR/MINOR; test-gap; DEM / DEM. B goes further: noslack and nofloorprobe also survive. B's Style Q3 point (the new pins are monotone the wrong way) matches A's "the new pins pass under both" inside MINOR-2.
3. An uneven or corner cut refuses `Floor`/`Depth` above the floor, with a false Display: A MINOR-3 ↔ B MINOR 3. MINOR/MINOR; code; **INSP / DEM** (B shows it at the function only). Neither found it reachable from a real ask.
4. `halves` checks Grid before Floor, so a refusal reports `Pairs`/`Resolution` rather than `Depth`: A NOTE-4 ↔ B NOTE 6 (first half). NOTE/NOTE; code; INSP / INSP.
5. Probe declined with `BoxDependent` on the upper side: A Style Q6/Q7 ("only ever ADDS" comment) ↔ B NOTE 7. Style/NOTE; code/doc; INSP / INSP. Both judge it harmless.
6. Notch pin weakened from `Depth([P,T])` to `Pairs(P)`: A Style Q3 ↔ B NOTE 8. Style/NOTE; test-gap; INSP / INSP.
7. `share` vs `Cell::relative` count a zero-span axis differently (1.0 vs 0.0): A Style Q1 ↔ B Style Q1. Style/Style; code; INSP / INSP.
8. "At the floor" is spelled twice, by `at_floor` (h-1) and by `halves` (h): A Style Q1 ↔ B Style Q1. Style/Style; code; INSP / INSP. B ties it to its demonstrated NOTE 6 chains.
9. `max_cell_depth` doc says a chain is "at most 2d long": A Style Q2 ↔ B Style Q5. Style/Style; doc; INSP / INSP.
10. The `Depth` Display text is false for a sliver refusal: A Style Q2 ↔ B Style Q5. Style/Style; doc; INSP / INSP. This is the same defect as item 3, seen from its prose.
11. The walk doc near line 1739 still says "root and depth floor": A Style Q4 ↔ B Style Q4. Style/Style; doc; INSP / INSP.
12. Stale `.config/nextest.toml` (notch timings, hollow "depth budget"): A Style Q4 ↔ B Style Q6. Style/Style; doc; INSP / INSP.
13. `LEAN` doc ("1.5 reaches the depth floor") is false and no work row is filed: A Style Q6 ↔ B Style Q4/Q6. Style/Style; doc; INSP / INSP.
14. **(weak)** `a_body_that_does_not_pass_is_told_one_finding_or_another…`: A Style Q5 says the test name is stale, B Style Q3 says its `Refused` arm is dead. Style/Style; test-gap/doc; INSP / INSP. Same test and same cause, different symptom.
15. **(weak)** Near the f64 grid a chain ends `Floor` early and unprobed: B NOTE 6 (second half, NOTE, code, **DEM**) ↔ A Style Q1 (`at_floor` and `halves` "agree only for midpoint cuts", INSP). A did not name the near-grid case.

## UNILATERAL — A only
- NOTE-5: "falls back to the other cell" really means "the larger cell" (`split_by`). NOTE; doc/claim; INSP.
- Style Q1/Q7: a pair's split count is compared against a dial documented as per-cell area, so one dial is read in two currencies. Style; contract-API; INSP.
- Style Q7: `split_by`'s `Floor` ignores the partner cell, so with `LEAN` one cell can sit at 2^-40 while the other is near root size. Style; code; INSP (unsure).
- Observation, not a finding: a seed-dependent flake in `square_search::the_square_wall_arm…`, outside the PR.

## UNILATERAL — B only
- **MAJOR 1**: the PR's new cone-top pin is red at ε = 1e-12: all 30 f64 legs are `Refused(Uncertified{Departure})`. Class test-gap; **DEM** (runs 48708051759 and 48703920067).
- **MAJOR 2**: three sweep rows move at ε = 1e-6 and are not re-pinned (two coaxial-seam rows go from refusal to refusal, and a rounded-cylinder row gains `Embedded`). Class test-gap; **DEM** (main 48707201572 green vs head 48707208261 red).
- Style "Class": the pins were measured at one ε only. This is the root of MAJORs 1–2 and is not a separate finding.
- Style Q2/Q5: the "twelve decimal digits" rationale in `DEFAULT_MAX_CELL_DEPTH`'s doc belongs to the old per-axis reading. Style; doc; INSP.
- Style Q1: the `split_axis` bool-to-`Axis` translation is duplicated. Style; code; INSP.
- Style Q7: `max_cell_depth` is threaded through closures, `below_floor` takes `i64` only for h-1 = -1, and a guard sits between enum arms. Style; code; INSP (unsure).

## Tally (rule 6 (a)–(d); (e) noted)
- A raised no MAJOR, so A contributes no candidate.
- B MAJOR 1 and MAJOR 2:
  - (a) Unilateral MAJOR: met. A never mentions any ε other than the default, at any severity.
  - (b) Class test-gap (pins red in the nightly ε rows): met.
  - (c) Both trace to one underlying defect, re-pins measured only at the default ε, which B's own "Class" Style item names. **They count once.**
  - (d) Demonstrated by red probe runs against a green main: met.
- **Tallied: 1** (B MAJOR 1 and 2, merged under (c)).
  - If (c) were read as two defects (one new pin red, versus existing rows not re-pinned), the count would be 2. I code it as 1.
- (e) Neither report states an interruption or truncation. Rule 4 compliance and the fair-pair status are not visible from the reports and are left to the orchestrator.
- Severity divergence on the bilateral items: none at MAJOR. The one evidence divergence is item 3 (A INSP, B DEM).
