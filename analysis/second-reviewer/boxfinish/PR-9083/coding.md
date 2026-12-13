# Correspondence coding — PR 9083, frozen head 91d3c3707f

Blind coding of `A.md` against `B.md` under DUAL-REVIEW-PROTOCOL rules 5, 6, 7.
Inputs read: those three and nothing else. No code, PR, or git history consulted,
so every statement below is about what the reports say, not about the tree.

## 1. Verdicts and self-labelled counts

| | Verdict (rule 5 ladder) | MAJOR | MINOR | NOTE | Style bullets | Rubric (idiom / tests / doc honesty) |
|---|---|---|---|---|---|---|
| A | NOT-MERGEABLE-AS-IS | 2 (M1, M2) | 6 (m1–m6) | 9 (n1–n9) | 9 (8 findings + 1 class pointer) | 3 / 3 / 2 |
| B | NOT-MERGEABLE-AS-IS | 2 (M1, M2) | 7 (m1–m7) | 8 (n1–n8) | 10 (9 findings + 1 coverage statement) | 3 / 3 / 2 |

Verdicts agree. Both reports end "Holding for a delta read", both carry an
Executed section and a pushed-rows section; neither shows truncation.

## 2. Findings at MAJOR / MINOR / NOTE, de-duplicated

Unit of counting: one underlying defect (rule 6c). Where one labelled finding
spans several defects, or overlaps only part of the other report's finding, it
is split and the split is stated in the row. "Sev" is each report's own label;
"—" means not raised. DEM = DEMONSTRATED (executed), INSP = BY-INSPECTION.
Where a report gives no DEM/INSP label I coded from what it says it ran.

| # | Finding | Raised as | Coding | Sev A | Sev B | A evidence | B evidence | Severities agree? |
|---|---|---|---|---|---|---|---|---|
| 1 | Stated leg after a fillet resolved angle-then-`at` records a length that does not reach its end: `at_kernel` leaves `pen_off_head` unset, validation keeps the `Some`, `extrude` refuses `DescriptionUncertified{EndpointEnd, margin 0.75}`; green on merge base | A: M1, B: M1 | BILATERAL | MAJOR | MAJOR | DEM (red rows, measured 0.75) | DEM (red rows, measured 0.75) | yes |
| 2 | `closure.yml` run 49054484311 red on this PR: `Stride` exported, façade neither carries nor lists it; unreported by author | A: M2, B: M2 | BILATERAL | MAJOR | MAJOR | DEM (hosted red row) | DEM (hosted red row) | yes |
| 3 | Test gap: author's rows do not hold the path layer's stride sites (surviving profile mutants). Shared: trimmed hop keeps hop's stride; seam retrim keeps stale stride. A-only sub-items: y-arm length from norm, y-arm sense dropped, closing hop. B-only sub-item: `pen_off_head` never set (red only in a non-author hairpin row). Counted once. | A: m3, B: m1 | BILATERAL (partial overlap of sub-items) | MINOR | MINOR | DEM | DEM | yes |
| 4 | Re-cut pin comments state causes the bisection does not support. A: `sym_9` (retried 11→2 not the carrier's; "twenty identities" mechanism is a hypothesis), `m10_5` (edge carrier, not walls), `m10_p_fence` (cause unchecked). B: `sym_9` only — n2 reports the same arm numbers (1510 / 1843 / retried 2 / frozen 58, "not main's receipt") without calling it a defect; Style Q2 says the bisection supports location, not mechanism. `m10_5`, `m10_p_fence` are A-only sub-items. Counted once, as bilateral. | A: m1 (+Style), B: n2 + Style Q2 | BILATERAL (partial; B covers `sym_9` only) | MINOR | NOTE / style | DEM (arm run) | DEM for the arm numbers; the comment judgement is "unsure" | no (A MINOR, B NOTE/style) |
| 5 | Ruling 2's row absent / half delivered: nothing holds the carrier's end against `b` on the axis arm at Sym or Interval (B adds f64); endpoint authority before/after not stated | A: m2, B: m5 | BILATERAL | MINOR | MINOR | DEM (carrier-span mutant survives 23 sweep rows) | INSP ("sure"; cites M1 as a door where the spellings differ) | yes |
| 6 | `revolve/axis.rs:681-682` `dr`/`dz`: cone half-angle `atan(|dr|/|dz|)` is a direction read off the two points; the hit list's "stays: positions" label is wrong for it and the gate cannot see it | A: m4(a), B: m4 (second half) | BILATERAL | MINOR | MINOR | INSP | DEM for gate-green mutants on that file; the half-angle reading is read ("likely") | yes |
| 7 | Gate has undisclosed blind spots (reversed operands, `distance`, placed-point / component forms stay green) | A: n5 (mutant half), B: m4 (first half) | BILATERAL | NOTE | MINOR | DEM (5 gate spellings) | DEM (4 gate mutants) | no (A NOTE, B MINOR) |
| 8 | `path.rs:3536-3539` `first_leg_arm`: seam-junction arm of a line first leg read off the two points; matches the author's own second-pass pattern, absent from the hit list | A: m4(b) | UNILATERAL-A (sub-item of A m4) | MINOR | — | INSP | — | — |
| 9 | Tracker text: description row filed P2 (ruled P1), lacks derives / only-interpolates marks, does not quote the final-state sentence; Closed section's "every sweep door … read it" and "closing tests … are in the PR" untrue. **B looked at the same rows and reports the opposite** (n8: Closed section "true apart from m2's sentences", description row "filed, P2, and its text is accurate") | A: m5 (first two sentences); B: n8 contradicts | UNILATERAL-A, CONTRADICTED by B | MINOR | — (B: no defect) | INSP | INSP | — |
| 10 | Inherited slow-set red `each_arc_verbs_slab…` is red on the merge base with the same three lines and is filed nowhere (pcert row only names the test; nothing under `work/green`) | A: m5 (last sentence) + n4, B: m6 (+n7) | BILATERAL | MINOR | MINOR | DEM (ran on base, 164 s); unfiled by reading | DEM (ran on base); unfiled by reading | yes |
| 11a | Hosted run skipped `demos (tour + wild)` on this head; tour only run locally by the author (A: 62/115) | A: m6 (first clause), B: n7 | BILATERAL (partial of A m6) | MINOR | NOTE | INSP (CI steps read) | INSP (CI steps read) | no (A MINOR, B NOTE) |
| 11b | The row's slow-set 1e-6 / 1e-12 rows ran nowhere on this head; the author's "kernel shards ran them" is the fast set only. **B states the opposite** (n7: "the kernel job ran the 1e-6 and 1e-12 rows (step 15, green)") | A: m6 (remainder); B: n7 contradicts | UNILATERAL-A, CONTRADICTED by B | MINOR | — (B: no defect) | INSP (CI steps read; A did not run them) | INSP (CI steps read) | — |
| 12 | Two README sentences the PR says it "made true" are false on head: "the mint is the one place that divides…" (`ChordFrame::of`, `chord_director` also divide) and "a hop … given its director by the one mint, which that hop's junction checks read too" (trimmed hop) | B: m2 | UNILATERAL-B | — | MINOR | — | INSP | — |
| 13 | `Stride` doc claim "a director without its length, or a length beside another segment's director, cannot be written" is false: `continued` and `part` are `pub` | B: m3 | UNILATERAL-B (kin: A Style S3/S4, see §6) | — | MINOR | — | INSP (expression given, no run claimed) | — |
| 14 | `PlanarChain::of`'s refusal of a strideless line leg is a typed refusal no input reaches (one caller, always `Some`) | A: n6, B: m7 | BILATERAL | NOTE | MINOR | INSP | INSP ("likely") | no (A NOTE, B MINOR) |
| 15 | Quotient arm's `end_from` proves zero with `SymRules::none()`; the "through √X² = X" sentence (`stride.rs:25-27`, ruling 4's premise) is not what happens | A: n1 | UNILATERAL-A | NOTE | — | DEM | — | — |
| 16 | Arm counts: axis arm needs `expression()`, mints nothing at f64 / Interval (B adds Dual, Probe); corpus mints are all quotient. Confirmatory. Different corpora (A: three editor-core tests; B: M2 corpus at Probe, did not re-take editor-core) | A: n2, B: n3 | BILATERAL | NOTE | NOTE | DEM (counted at the mint) | DEM (instrumented) | yes |
| 17 | Differential re-taken base vs head, row-aligned, 0 flips. Confirmatory. A: 1,672,566 rows, 1 margin moved; B: 33,225 decisions, 0 margins moved (different scope); neither re-took the tour half | A: n3, B: n3 | BILATERAL | NOTE | NOTE | DEM | DEM | yes |
| 18 | Gate is red on the merge base's tree at exactly the five sites the author names. Confirmatory. (B-only caveat: script scans the repo it lives in) | A: n5 (first clause), B: n1 | BILATERAL | NOTE | NOTE | DEM | DEM | yes |
| 19 | Claim 4 / ruling 3 holds by rows: re-minting a stated side at validation goes red in `a_stated_side_holds…` plus `recorded_directions` rows. Confirmatory. (A says six `recorded_directions` rows, B says five) | A: n6 (last sentence), B: m7 (first sentence) + m1 (P3) | BILATERAL | NOTE | (inside MINOR-labelled items, as a confirmation) | DEM | DEM | yes (as a confirmation) |
| 20 | Claim 5: `Stride::continued` sums lengths whatever the senses, so an opposite-sense or zero-length pair would be wrong; both believe validation never hands one over | A: n7, B: n4 | BILATERAL | NOTE | NOTE | INSP for the opposite-sense case ("read, not executed"); run mutant DEM | INSP for the opposite-sense case; near-collinear row DEM green | yes |
| 21 | `Probe` is a fifth admitted `Real` (`k_stats.rs:2316`) with no sentence in `Stride`'s doc and no bound excluding it | A: n8, B: n5 | BILATERAL | NOTE | NOTE | INSP | INSP | yes |
| 22 | Accepted deviation: a trimmed hop records the trimmed chord's mint; scheduled on the (re-opened) fillet row | A: n9 (+m1 last bullet), B: n2 (tail) + n8 | BILATERAL | NOTE | NOTE | INSP | INSP | yes |
| 23 | Other deviations checked and accepted: third closing test unrepresentable by the types; two rows moved to the slow set by the timing rule; seam retrim re-mint necessary | A: n9 (remainder) | UNILATERAL-A (confirmatory, no defect) | NOTE | — | INSP | — | — |
| 24 | `a_driven_leaf_holds_its_members_wall_normals`: the row's own named mutant was not re-run (B); its containment assertions were shown red only under a mutant that no longer exists (A). Neither report re-ran it. | A: Style bullet 7, B: n6 | BILATERAL (cross-lane) | style ("likely") | NOTE | INSP | INSP | no (lane differs) |
| 25 | Tracker housekeeping confirmed: each residue is a file, the switch row's blocker pruned and logged | B: n8 (remainder) | UNILATERAL-B (confirmatory, no defect) | — | NOTE | — | INSP | — |

Unlabelled, outside the totals: A's Executed section records
`raw_door_census::no_production_source_writes_a_vertex_table` red in A's own
worktree on the unmutated head and green on hosted, not chased. B has no
counterpart.

Factual divergences between the reports inside bilateral rows (recorded, not
adjudicated): row 3 — A says no author row sees the y-arm length / sense
mutants, B says "axis length = chord norm" and "drop the sense" are caught by
`a_stride_reaches_its_end_as_a_form` (A notes that row exercises only −x̂, so
these may be different arms); row 17 — margins moved 1 vs 0 on different
corpora; row 19 — six vs five `recorded_directions` rows; profile suite size
804 tests (A) vs 792 rows (B).

## 3. Style-lane findings

| # | Finding | A | B | Coding | Counted in style totals? |
|---|---|---|---|---|---|
| S1 | `pen_off_head` (`path.rs:3343`): a mode flag in chain state consumed by a later verb, set at one of two sites; "the fix minting the defect it closes" | bullet 1 (sure) | bullet 8 (sure) | BILATERAL | yes |
| S2 | `Option<Stride>` is always `Some` once stored, held by `unreachable!` (`path.rs:3591…`, `:4550…`; A adds `open.rs:63-66`) | bullet 2 (likely) | bullet 1 (likely) | BILATERAL | yes |
| S3 | `validate.rs:872-878`: `ValidatedSegment`'s public fields let a stride sit beside another segment's points outside the crate; the type doc says it cannot | bullet 3 (unsure) | — | A-only (kin of row 13) | yes |
| S4 | `stride.rs:31-33` "its one constructor is crate-private" beside `fixture_chord` and `lifted` | bullet 4 (likely) | — | A-only (kin of row 13) | yes |
| S5 | `unit_vec2.rs:192-199` `right_normal` beside `quarter_turn`: the same map negated, kept for the old bits | bullet 5 (likely) | — | A-only | yes |
| S6 | `swept.rs:423-427`: run's end documented to miss the stored last endpoint; nothing says which a reader should take | bullet 8 (unsure) | — | A-only | yes |
| S7 | `path.rs:5649-5657` `hop_stride` spells the quotient twice | — | bullet 2 (likely) | B-only | yes |
| S8 | `seg.rs:849-851` `mint_stride` computes `UnitVec2::chord` even when the axis wins (a √ node per axis side at Sym) | — | bullet 3 (unsure) | B-only | yes |
| S9 | `seg.rs:729-731` `axis_or` is a thin twin of `axis_of` | — | bullet 4 (unsure) | B-only | yes |
| S10 | `swept.rs:463-484` `Traversed::part` / `line_part`: two `unreachable!` half-functions keyed on kind | — | bullet 5 (likely) | B-only | yes |
| S11 | `path.rs:4544-4556` `emit_straight_leg_at` re-derives `k` and reads back the stride it was handed | — | bullet 6 (unsure) | B-only | yes |
| S12 | `validate.rs:1328-1337` value channel re-mints the whole stride from points on any NaN component | — | bullet 7 (unsure) | B-only | yes |
| S13 | Causal stories in pin comments | bullet 6 (sure, "m1") | bullet 9 (unsure, `sym_9` only) | BILATERAL (partial) | no — counted as row 4 |
| S14 | Driven-leaf rows' mutant evidence stale | bullet 7 (likely) | (n6) | cross-lane | no — counted as row 24 |
| — | Class pointer: look at every resolve-a-fillet-then-state-a-side order (A also: every site that moves a vertex after its segment is stored) | bullet 9 | in M1's text | both; not a finding | no |
| — | Q8 coverage statement (`seg.rs` not read end to end) | (in Style header) | bullet 10 | not a finding | no |

## 4. Totals

Severity is the higher of the two labels where they differ (rows 4, 7, 11a, 14
are counted MINOR; row 24 is counted NOTE).

| Level | BILATERAL | UNILATERAL-A | UNILATERAL-B | Total |
|---|---|---|---|---|
| MAJOR | 2 (rows 1, 2) | 0 | 0 | 2 |
| MINOR | 8 (rows 3, 4, 5, 6, 7, 10, 11a, 14) | 3 (rows 8, 9, 11b) | 2 (rows 12, 13) | 13 |
| NOTE | 8 (rows 16–22, 24) | 2 (rows 15, 23) | 1 (row 25) | 11 |
| All | 18 | 5 | 3 | 26 |
| Style | 2 (S1, S2) | 4 (S3–S6) | 6 (S7–S12) | 12 |

Of the 8 bilateral MINOR-level rows, severities agree in 4 (rows 3, 5, 6, 10)
and diverge in 4 (A higher in rows 4, 11a; B higher in rows 7, 14). Both
bilateral MAJORs agree. Two of the three unilateral-A MINORs (rows 9, 11b) are
not silence on B's side: B examined the same thing and reported no defect.

Demonstration of the unilateral items: row 15 (A, NOTE) is DEMONSTRATED; rows
8, 9, 11b, 23 (A) and 12, 13, 25 (B) are BY-INSPECTION.

## 5. Bilateral headline and tally candidates

**Headline.** Both reports reach NOT-MERGEABLE-AS-IS on the same two
demonstrated MAJORs — a stated leg after a fillet resolved angle-then-`at`
keeps a stride measured from the wrong point (`pen_off_head` unset in
`at_kernel`), so a profile that extrudes on the merge base is refused on the
head with margin 0.75, and the `closure.yml` red on the uncarried `Stride`
export that the author did not report.

**Tally candidates (rule 6): none.** Criterion (a) requires UNILATERAL and
MAJOR; both MAJORs in each report are bilateral, and no unilateral finding is
labelled above MINOR in either report. For the record, the unilateral MINORs
and why each would also fail other criteria:

| Row | Report | Severity | Demonstrated? | Class | Fails |
|---|---|---|---|---|---|
| 8 `first_leg_arm` | A | MINOR | no (INSP) | code / contract | (a), (d) |
| 9 tracker text | A | MINOR | no (INSP) | doc / claim only | (a), (b), (d); contradicted by B |
| 11b tolerance rows unrun | A | MINOR | no (CI steps read) | test-gap / claim | (a), (d); contradicted by B |
| 12 README sentences | B | MINOR | no (INSP) | doc / claim only | (a), (b), (d) |
| 13 `Stride` doc vs `pub` `continued` / `part` | B | MINOR | no (INSP) | contract-API / doc | (a), (d) |

Criterion (e), fair pair: neither report is visibly interrupted or truncated.
Whether the pair passes the protocol's item 4 I cannot say — I was limited to
rules 5–7 and did not read it.

## 6. Judgement calls, and counts under the other reading

1. **Splitting labelled findings (rows 6/7/8, 9/10, 11a/11b, 22/23, 25).** B's
   m4 is one finding covering what A files as m4(a) and n5; A's m4, m5, m6 each
   hold a part B shares and a part B does not. I split to the defect. If
   instead every labelled finding is kept whole and coded bilateral whenever the
   other report mentions any part: unilateral-A MINOR 3 → 0, unilateral-A NOTE
   2 → 1, unilateral-B NOTE 1 → 0; MINOR total 13 → 10; the only unilateral
   items left are A n1 (NOTE) and B m2, m3 (MINOR).
2. **Contradicted rows (9, 11b).** Rule 6 defines UNILATERAL as "the other
   never mentioned it at any severity". B did mention both subjects, but as
   no-defect, so no defect was raised twice; I coded them UNILATERAL-A and
   flagged them. If "mentioned" is read literally and they are set aside as
   disputed: unilateral-A MINOR 3 → 1, with 2 in a separate disputed bucket.
3. **Row 4 (pin comments) as bilateral.** B's NOTE n2 reports the same arm
   numbers but calls the movement "scheduled"; only B's style bullet ("unsure")
   questions the comment, and only for `sym_9`. If B's side is judged not to
   raise the defect: bilateral MINOR 8 → 7, unilateral-A MINOR 3 → 4. If row 4
   is split by pin instead (`sym_9` bilateral; `m10_5` + `m10_p_fence` A-only):
   bilateral MINOR stays 8, unilateral-A MINOR 3 → 4.
4. **Row 13 against A's style bullets S3 / S4.** All three say a sealing claim
   in the type's doc is false, but through different holes at different sites
   (B: `pub` `continued` / `part`; A: public fields of `ValidatedSegment`, and
   `fixture_chord` / `lifted`). I coded them distinct. If read as one defect
   ("the type doc's cannot-be-written claims are false"): bilateral MINOR 8 → 9
   (B MINOR, A style), unilateral-B MINOR 2 → 1, style A-only 4 → 2.
5. **Cross-lane rows (4, 24).** Each is counted once in the main table and not
   in the style totals. If counted in the style lane instead: style bilateral
   2 → 4, bilateral MINOR 8 → 7, bilateral NOTE 8 → 7.
6. **Confirmatory notes.** Rows 16, 17, 18, 19, 22, 23, 25 report a check that
   came back clean, not a defect. Excluding them: NOTE bilateral 8 → 3 (rows
   20, 21, 24), unilateral-A 2 → 1 (row 15), unilateral-B 1 → 0.
7. **Row 3 counted once** although the mutant lists overlap on two sites out of
   six named across both reports; the defect (the author's rows do not drive
   the path layer's stride sites) is the same.
8. **DEM / INSP where a report gives no label** (A m5, m6, n2–n9; B m3, m5, m7,
   all B notes): coded from what the report says it ran. Row 6's B side is
   labelled DEMONSTRATED by B for the gate mutants; the half-angle reading
   itself is by reading in both reports.

None of these readings changes the MAJOR line or produces a tally candidate.
