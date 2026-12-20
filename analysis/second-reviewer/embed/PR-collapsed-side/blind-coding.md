# Blind coding of reviews A and B, PR 9654 at frozen head e989e91be6 (rule 6)

Sources read: `rules-5-6.md`, `format-example.md` (format only), `A.md`, `B.md` only. Both verdicts: APPROVE-WITH-FIXES. Both state "No MAJOR".

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it ("unlabelled" = stated without a severity; "in passing" = stated inside another item or a table). **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | Growing the cell to the collapsed side is pinned by no row; the "no growth" mutant is unsound and survives. Cause on both sides: every fixture is degree 1 across the side and every cell is `at_side` (A's S15 and B's style note on the blow-up row folded in) | BILATERAL | MINOR (m1, S15) | MINOR (1) | none | test-gap | exec: mutant survives 11,799 rows; own P2, P6 red | exec: mutant M9 survives rows and pins; own probe red, 96 false certificates |
| 2 | PR-body claim "a crossing through the loft door could not be reached" is wrong: lofts turning past a full turn pass the door and tier 3 and read `Crosses`; no door-level must-not-embed row | UNI-A (see J1) | MINOR (m2) | not raised as a defect; B lists the author's claim under "author-reported" uncontradicted, and reaches the gate with a crossing body only through a test-only surface setter | n/a | doc-or-claim + test-gap | exec: head and base runs | n/a |
| 3 | "The rows that waited on this: 9 of 11 pass" is no evidence for this diff; the gate they wait behind (`EmbeddingUncertified`) is in neither tree | BILATERAL | MINOR (m3) | MINOR (5) | none | doc-or-claim | exec: all nine pass on the merge base | partly exec: two rows green under M1; base and the 7 mesh rows not run ("would on the base") |
| 4 | Gale–Nikaido is cited outside its hypothesis: Φ is only piecewise C¹ across the C⁰ knots the fixtures have. Both believe the conclusion holds, by different repairs (A: a mean-value argument on `turn`; B: a nonsmooth P-matrix theorem cited from memory) (A's S3 folded in) | BILATERAL | MINOR (m4, part; S3) | MINOR (3) | none | doc-or-claim | insp | insp (plus probes: no bad hull across a crease certified) |
| 5 | "Determinant dropped" mutant survives every row and probe | BILATERAL | MINOR (m4, part): declared an **equivalent** mutant, the check implied by `turn` | MINOR (2): a **test gap**; "could not tell" whether a fixture exists | same label, opposite reading (see F1) | test-gap / code (redundant check) | exec: mutant; equivalence by insp | exec: mutant, plus a purpose-built wall |
| 6 | "Turn dropped" mutant survives every row | BILATERAL | unlabelled, in passing (mutant table, "equivalent on these checks") | MINOR (2, part) | in passing vs MINOR | test-gap | exec: mutant | exec: mutant M14 |
| 7 | The determinant's enclosure costs certificates (true one-to-one hulls left uncertified) | BILATERAL | MINOR (m4, part) | unlabelled, in passing (claim 8, against the row's "Flaw (d)" sentence) | MINOR vs in passing | code (liveness) / doc | exec: 325 hulls with it against 999 without; 1,204 against 1,863 | exec: 0 of 2796 against 124 under M5 |
| 8 | Stale comment at `injective.rs:1563–1566` ("Refused, never certified") over a branch that now certifies | BILATERAL | MINOR (m5; S1 `sure`) | style (`sure`) | MINOR vs style | doc-or-claim | insp | insp |
| 9 | A zero of `S_t` off a cell's middle never certifies and never refuses `CollapsedChart`; it ends at the budget, against `[topology.tiers]`. Author-disclosed, scheduled by no row | BILATERAL | MINOR (m6) | MINOR (6) | none | contract-API | exec: P4 | exec: own net, depths 2, 3, 5, 8 |
| 10 | "Zero check at the cell's corner" mutant survives every row | BILATERAL | unlabelled, in passing (mutant table: "only moves refuse against split") | MINOR (6, part) | in passing vs MINOR | test-gap | exec: mutant | exec: mutant M6 |
| 11 | The scope gate is two differing conditions in two functions; "a null edge's are read by none" (`CollapsedChart` doc, PR body) is untrue of the meet/hull arm. Sound either way on both sides | BILATERAL | style (S5, `likely`; "Not run") | MINOR (4), plus two style items | style vs MINOR | doc-or-claim (+ code structure) | insp | exec: `probe_the_scope_gate` (c) returns `Some(Certified)` |
| 12 | The no-shared-edge gate in `certify_self` dropped (M11) survives every row and pin; liveness/scope only | UNI-B | not raised | NOTE (7) | n/a | test-gap | n/a | exec: mutant |
| 13 | The Interval pin stops at its first refusing pose; "Embedded a hundred units out" and "refuses non-dyadic and mirrored" are reached by no row | BILATERAL | style (S9, `likely`; not re-measured) | NOTE (8); measured the three poses, as the PR says | style vs NOTE | test-gap / doc-or-claim | insp | exec |
| 14 | The live PR head is 08ed296f6a, a merge of main past the frozen head, not reviewed | BILATERAL | NOTE | NOTE (9) | none | observation | n/a (did not read hosted CI) | read hosted CI |
| 15 | Unlisted beneficiary: the imported spline dome reads `Embedded` whole on the head, `CollapsedChart` on base; no row pins it | UNI-A | NOTE | not raised | n/a | test-gap | exec: head and base | n/a |
| 16 | Bodies that still stop elsewhere take longer to say so (head against base timings of the three pins) | UNI-A | NOTE | not raised (B gives head timings only, no base) | n/a | code (cost) | exec: measured | n/a |
| 17 | `let d = st;` (`injective.rs:1766`): D and `S_t` are two quantities under one value | BILATERAL | style (S2, `likely`) | style (`likely`) | none | code (structure) | insp | insp |
| 18 | `unled_at_collapse`'s doc argues for the class; the code reads one point, the middle | BILATERAL | style (S4, `sure`) | style (`likely`) | none | doc-or-claim | insp | insp |
| 19 | The new arm's split is labelled `CertificateArm::Departure`, the same payload as EMBEDSMOOTH's open row | BILATERAL | style (S6, `likely`) | style (`likely`) | none | code (naming) | insp | insp |
| 20 | Doc says `None` "on an analytic chart"; the code turns away `Surface::Approx` too | UNI-A | style (S7, `sure`) | not raised | n/a | doc-or-claim | insp | n/a |
| 21 | A fourth reader of "the collapsed side this vertex is at" (`injective.rs:1615`) | UNI-A (see J3) | style (S8, `likely`) | not raised | n/a | code (duplication) | insp | n/a |
| 22 | "The side's line is `line.lo()` at a low side, `line.hi()` at a high one" written three times (`1717`, `1792`, `1648–1652`) | UNI-B (see J3) | not raised | style (`likely`) | n/a | code (duplication) | n/a | insp |
| 23 | EMBEDSMOOTH note: "the blow-up's plane would also part the pair (3, 6)" is a prediction nothing ran | BILATERAL | style (S10, `unsure`) | unlabelled (claim 8) | style vs unlabelled | doc-or-claim | insp | insp |
| 24 | EMBEDCHART's note cites an env-gated probe with no branch or commit | UNI-A | style (S10, part, `unsure`) | not raised | n/a | doc-or-claim | insp | n/a |
| 25 | Test module adds a second `hull_of` shadowing `injective.rs:5784`; `clearance.rs` spells it a third time (B adds: `blown_net` repeats `spline_fan`'s bookkeeping) | BILATERAL | style (S11, `sure`) | style (`likely`) | none | test code | insp | insp |
| 26 | `.config/nextest.toml:1141–1143`: timings renamed in place, taken when the rows refused | BILATERAL | style (S12, `sure`) | style (`sure`) | none | doc-or-claim (config) | exec: re-timed | exec: re-timed |
| 27 | `step-import` test header still says the body's question ends at `CollapsedChart`; on the head the dome is `Embedded` | UNI-A | style (S13, `sure`) | not raised | n/a | doc-or-claim | exec (dome run) | n/a |
| 28 | `monotone_at_collapse` rebuilds `collapsed()` and re-reads `singular_ends` per failing pair; no cost measured | UNI-A | style (S14, `unsure`) | not raised | n/a | code (cost) | insp | n/a |
| 29 | Doc and audit doc say `D·c`, turn and determinant are "each scaled by `(D·c)²`"; `D·c` is not | UNI-B | not raised | style (`sure`, nit) | n/a | doc-or-claim | n/a | insp |
| 30 | The fix leaves the two-face reading of the same blow-up as a sentence in another program's row | UNI-B | not raised | style (`unsure`) | n/a | observation | n/a | insp |
| 31 | Taste: one "blow-up over this rectangle" value carrying `D`, `S_t`, `D_r` as distinct fields | UNI-B | not raised | style (`unsure`) | n/a | code (structure) | n/a | insp |
| 32 | The same two `tilted_cap_rows` are red on the head (11,797 / 11,799), not from this diff | BILATERAL | claim note (6) | claim note (6) | none | observation | exec: head and base | exec: head only; base not built |
| 33 | Mutants "either definite sign" (10) and "grown to the far bound" (11) survive; declared equivalent | UNI-A | unlabelled (mutant table) | not raised | n/a | observation | exec | n/a |

## Counts

- Total distinct findings: **33**.
- BILATERAL: **19** (1, 3–11, 13, 14, 17–19, 23, 25, 26, 32).
- UNI-A: **9** (2, 15, 16, 20, 21, 24, 27, 28, 33).
- UNI-B: **5** (12, 22, 29, 30, 31).

## Tally (rule 6)

No finding on either side is raised as MAJOR, so gate (a) admits nothing.

| Side | Unilateral MAJOR | of which demonstrated and of a counted class | **Tally** |
|------|------------------|----------------------------------------------|-----------|
| A | 0 | 0 | **0** |
| B | 0 | 0 | **0** |

Unilateral MINORs (recorded both directions): A **1** (#2, demonstrated, doc-or-claim + test-gap); B **0**.
Unilateral NOTEs: A 2 (#15, #16); B 1 (#12). The rest of the unilaterals are style or unlabelled.

Severity divergence on bilateral findings: #8 (A MINOR, B style), #11 (A style, B MINOR), #13 (A style, B NOTE), #6 and #10 (A in passing, B MINOR), #7 (A MINOR, B in passing), #23 (A style, B unlabelled). None reaches MAJOR on either side.

Fair pair (6e): neither report reads as interrupted or truncated; both end with a full "executed against read" section. Each declares work not done: A the tour walk ("ran out of time and disk"), clippy, hosted CI, Q8; B the base build, the mesh rows, the tour walk, clippy, Q8. I could not check item 4 of the rules (not in the files given).

## Judgement calls

- **J1 (#2), the one call that moves a count.** Coded UNI-A. B does say "a crossing body does reach the gate", but through `set_face_surface_unvouched_for_tests`, and B repeats the author's "no crossing reached through the loft door" without contradicting it. A's defect is that the claim is false and a door-level row is missing; B never states that. Coded BILATERAL instead, A's unilateral MINOR count becomes 0 and the counts become 20 / 8 / 5. The tally is 0 / 0 either way.
- **J2 (#4–#7).** A's m4 and B's MINOR 2, MINOR 3 and claim 8 overlap. I split them into four defects (hypothesis of the theorem; determinant mutant; turn mutant; cost of the determinant's enclosure), all bilateral. Merged into one, the total falls by three.
- **J3 (#21, #22).** Both are duplication near `collapse_end` and both name `present_chart_in` as where to look next, but they cite different lines and different repeated things, so I kept them as two unilaterals. Merged, they are one bilateral style finding.
- **J4 (#9, #10).** The corner-zero-check mutant is kept apart from the budget finding: A lists it only in the mutant table, B puts it inside MINOR 6.
- **J5 (#11).** B's two style items on the gate and the `CollapsedChart` doc list are folded into B's MINOR 4 and A's S5: one defect, described three ways.
- **J6.** Not coded as findings: the tour walk and Q8 not done (both, limits of the review, not defects of the PR); mutants each side reports as killed; rubric scores (identical: 4 / 3 / 3).

## Factual disagreements between A and B

- **F1. Is the determinant check redundant?** A: yes; pointwise `det·(D·c)² = (D·c)·(S_t × D_r)`, so `turn` implies it and the mutant is equivalent. B: derives `det·(D·c)² = (S_t·c)·turn − (D_r·c)·lean`, treats the survivor as a test gap, and "could not tell" whether a fixture exists that only the determinant catches. The two agree that neither found a fold certified without it.
- **F2. Is "turn dropped" a gap?** A: equivalent on these checks. B: unpinned (MINOR 2). A's own m4 makes `turn` the one check that carries the proof, which sits oddly with "equivalent".
- **F3. Can a crossing reach the gate through the loft door?** A: yes, shown with three lofts, and the PR's claim is wrong. B: reaches the gate only by a test-only setter and lets the author's claim stand. Not a direct contradiction; B did not try A's lofts.
- **F4. The two red rows.** A: red on the head and on its emulated base alike. B: did not build the base; says main has since closed them (PR 9649). Compatible.
- **F5. Measurements differ, not contradictory.** Pin timings (A 0.22 / 0.13 / 2.9 s; B 0.29 / 0.17 / 4.7 s); mutant numbering and counts (A numbers to 13; B "12 mutants", "5 of 12 survive"); probe sizes (A ~14,800 pairs and ~1,300 hulls; B ~190k asked pairs).
- **F6. Hosted CI.** A did not read it. B reports one check run on the frozen head and green rows on the unreviewed live head.
