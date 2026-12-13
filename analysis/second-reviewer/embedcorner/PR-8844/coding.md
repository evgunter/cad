Read: `docs/DUAL-REVIEW-PROTOCOL.md` rules 6 and 7 only, `PR-8844/A.md` and `PR-8844/B.md`. Not read: any source code, git history, GitHub, PR-8844.md, any other file under analysis/, or the rest of the protocol (including rule 4, so the fair-pair test (e) is judged only on what the reports themselves show). No builds run.

# PR 8844: how review A and review B correspond (blinded coding, rules 6–7)

Both reports: **APPROVE-WITH-FIXES, MAJOR 0**. A gives MINOR 3 · NOTE 6, B gives MINOR 5 · NOTE 5. Severity words are each report's own; "style" means a Style-section item; "unrated" means the report raised the point in its body text with no severity.

How I coded:
- A's MINOR-3 bundles four separate test shapes with four separate underlying defects, so I coded them as 3a–3d.
- A point a report raises in two places counts once. Folded together:
  - A MINOR-1 + A claim 7 (M10 pair) + A Style Q6;
  - A MINOR-3c + A claim 7 (M4/M8 do not red the unit row);
  - A Style Q5 + A Style Q7 (courier);
  - B MINOR 3 + B claim 7 (M10 pin);
  - B Style 1 + B Style 2 (courier);
  - B MINOR 2 + B claim 2/4 mentions.
- "DEMONSTRATED" means a report shows an executed result for the finding (a probe, a trace, a mutant run or a red run). It does not have to use the label. Everything else is BY-INSPECTION.

## Bilateral findings (10)

| # | finding | A: id · severity · evidence | B: id · severity · evidence | diverge? |
|---|---|---|---|---|
| 1 | `Settled::SubBand` is not only the sub-band / undecided-sense pair: a decided-sense, in-band-angle straight pair takes it and finishes `Ok(Tier3)`. The PR body, the variant name and the open short-arm row describe it too narrowly. Both built the M10 pin (it goes red under M10). | MINOR-1 · MINOR · DEMONSTRATED (probe D, η table, M10 column) | MINOR 3 (+ claim 7 pin) · MINOR · DEMONSTRATED (15ε/30°, 30ε/15°, 100ε/4° corners, M10 red) | No |
| 2 | Endpoint census red on head merged with main `e7c122d35b` (`injective.rs` 366 vs 364); both attribute it to main | MINOR-2 · MINOR · DEMONSTRATED (merge run) | NOTE 1 (+ claim 8) · NOTE · DEMONSTRATED (merge run, claim 8; NOTE 1 itself carries no label) | **Severity: MINOR vs NOTE** |
| 3 | The standalone tier-3 doors (`validate_geometric`, `geometric()`, pncad-py's `validate_geometric`, etc.) drop the hand-off. A curved coincidence main refused `CurveAlike` now passes, and the table and the docs do not say so. | NOTE-3 · NOTE · BY-INSPECTION ("the dimple rows in the table show it"; no probe of its own) | MINOR 2 · MINOR · DEMONSTRATED (`Ok(())` at head vs `TiedVertexUnread{CurveAlike}` "on main" via M1) | **Severity: NOTE vs MINOR; evidence: inspection vs demonstrated** |
| 4 | The `⊔` gate drops the handed-on list. Its census finds the overlap but refuses nothing, so an unrecorded tied coincidence ends at `Bar::Tier3` with a finding. | NOTE-4 · NOTE · DEMONSTRATED (probe C, `finish_assembled(Assembled::of_solids(..))`, slit and reverted slit both `Ok` at `Tier3`) | NOTE 2 · NOTE · BY-INSPECTION (B "could not construct one") | **Evidence: demonstrated vs inspection** (A built the arrival B said it could not) |
| 5 | p10's pin (`review_4831_probes.rs:623-634`) admits the `UnrecordedContact` refusal at every `h`, including 1e-2/1e-3 where it builds today | MINOR-3a · MINOR · BY-INSPECTION | MINOR 4 · MINOR · BY-INSPECTION (B's own label) | No |
| 6 | `bool5r2_wedge_reach.rs:163-168` assertion weakened to "no `TiedVertexUnread`", satisfied by `Ok` and any other error | MINOR-3b · MINOR · BY-INSPECTION | Style 7 (+ rubric) · style · BY-INSPECTION (notes M4 does red it) | **Severity: MINOR vs style** |
| 7 | `census::line_overlap` alone over-reads ε-scale edges at any angle as overlapping; it is meaningful only beside `same_way` | NOTE-5 (+ claim 3) · NOTE · BY-INSPECTION as a doc point, with the over-read shown by M9 in claim 3 | claim 3 body ("does over-read at the band… `same_way` is what keeps these off"), echoed in Style 4 · unrated · DEMONSTRATED as an observation (K-probe trace) | **Severity: NOTE vs unrated.** A's finding is the missing doc caveat; B records the behaviour and does not ask for a fix. |
| 8 | Tier 3 now hands on a list of pairs ("the handed-on list"; A calls the struct its "courier"). That list rides in `Tier3Facts` and each gate empties it by hand, one of them with `drop(..)` and a comment. "No finished body holds it" holds only because the constructors remember to take it. Both would return the list beside the facts. | Style Q7 (courier) + Q5 · style · BY-INSPECTION | Style 1 + Style 2 (+ rubric) · style · BY-INSPECTION | No (B's Style 2 ties it to NOTE 2) |
| 9 | `line_overlap`'s doc calls itself "the line twin of `curved_overlap`" and the twin claim does not hold | Style Q1 · style · BY-INSPECTION | Style 4 · style · BY-INSPECTION | No on severity. The reasons differ: A says there are two twin claims over three readers (duplication); B says the twins differ in return type and in the `same_way` pairing. |
| 10 | `SubBand`'s doc cites a work row by path and carries history | Style Q2 · style · BY-INSPECTION (`unsure`) | Style 5 · style · BY-INSPECTION (`sure`) | No on severity. The angle differs: A objects to the length, B to status scaffolding / tense. |

## Unilateral findings: A only (9)

Tally criteria: (a) unilateral and MAJOR · (b) defect class is code, test-gap or contract-API · (c) dedup · (d) demonstrated by execution · (e) fair pair.

| id | finding | severity | evidence | (a) | (b) | (c) | (d) | (e) | tally |
|---|---|---|---|---|---|---|---|---|---|
| MINOR-3c (+ claim 7) | `tied_vertex::rows::a_pair_along_one_carrier_is_handed_on_and_two_curves_refuse` hands `settle` a constant closure, so it cannot red on what `tied_vertex_errors` composes. A's M4/M8 do not red it, although the PR lists it for them. | MINOR | BY-INSPECTION, corroborated by A's executed M4/M8 leaving it green (a surviving mutant with no new red) | ✗ | ✓ test-gap | ✓ | ✗ | ✓ | no |
| MINOR-3d | `a_curved_keel_closed_at_both_ends_records_its_ring` is a refused → built row that checks no volume | MINOR | BY-INSPECTION | ✗ | ✓ test-gap | ✓ | ✗ | ✓ | no |
| NOTE-1 | sweep `offer_rows::every_sphere_offer_passes_just_below_it` (slow) red at head and at merge base `7f7d3e3258`. The PR body's list of reds on base omits it. | NOTE | DEMONSTRATED (run) | ✗ | ✗ main's red; a process / claim observation | ✓ | ✓ | ✓ | no (**not coded as a PR defect**) |
| NOTE-2 | `census::unbacked` accepts only an edge–edge record. A confirmed coplanar face pair that the census lets answer for the meeting would still refuse at the gate where tier 3′ accepts. | NOTE | BY-INSPECTION (`unsure`; "no ci row does this") | ✗ | ✓ code | ✓ (distinct from B NOTE 5: the opposite failure, see below) | ✗ | ✓ | no |
| NOTE-6 | The pair ordering is normalised three ways (by hand at `tied_vertex.rs:612-616`, `census::ordered`, `unbacked` testing both orders) | NOTE | BY-INSPECTION | ✗ | ✓ code (structure) | ✓ | ✗ | ✓ | no |
| Style Q4 (`Bar`) | `validate.rs:11704` doc "No gate yet searches a body…" is now stale | style | BY-INSPECTION | ✗ | ✗ doc | ✓ | ✗ | ✓ | no |
| Style Q4 (heldrecords) | The gate-search work row's "It searches for no meeting" is stale; the PR sends the untied case to it | style | BY-INSPECTION | ✗ | ✗ doc | ✓ | ✗ | ✓ | no |
| Style Q7 (witness) | `confirm_only.rs:119-121`: an unresolved vertex key yields `String::new()` silently instead of failing loud | style | BY-INSPECTION | ✗ | ✓ code | ✓ | ✗ | ✓ | no |
| Style Q3 | `a_doubled_line_does_not_revert.rs:913` `expect_err` message states the failure as the expectation | style | BY-INSPECTION | ✗ | ✗ test text | ✓ | ✗ | ✓ | no |

## Unilateral findings: B only (10)

| id | finding | severity | evidence | (a) | (b) | (c) | (d) | (e) | tally |
|---|---|---|---|---|---|---|---|---|---|
| MINOR 1 | A hand-built prism with a sliver corner (zero-band angle) built `Ok(Tier3)` on main (via M1) and now refuses `UnrecordedContact{EdgeEdgeOverlap}`. It is a mover outside the PR's table and wants a row and a pin. | MINOR | DEMONSTRATED (several arm/angle pairs, head vs M1) | ✗ | ✓ test-gap / table completeness | ✓ | ✓ | ✓ | no |
| MINOR 5 | `work/embedcorner/tier-3-hands-a-coincident-tie-to-the-gate.md` "Closed" section states the first design ("two straight sides that curve alike"), not rule (a) | MINOR | BY-INSPECTION | ✗ | ✗ doc-only | ✓ | ✗ | ✓ | no |
| NOTE 3 | `line_overlap` answers differently for pairs whose printed lengths and angle are identical (K-probe: true at 2 of 8 same-way corners) | NOTE | DEMONSTRATED (trace; cause unsure) | ✗ | ✓ code | ✓ | ✓ | ✓ | no |
| NOTE 4 | For arcs, rule (a) has no `same_way` half: two arcs of one circle leaving in opposite senses would be handed on as one carrier. The gate reads them right; the name is loose. | NOTE | BY-INSPECTION | ✗ | ✓ code / contract | ✓ | ✗ | ✓ | no |
| NOTE 5 | `unbacked` counts a pair as backed if an edge–edge record names it, even if `confirm_only` puts that record in `no_lane`. The wedges then go unread and the bar is `Tier3`. | NOTE | BY-INSPECTION | ✗ | ✓ code | ✓ (distinct from A NOTE-2) | ✗ | ✓ | no |
| Style 3 | `unbacked` and the census's unrecorded-overlap finding are two spellings of one error (witness at the vertex, `margin: None`, vs on the run with a margin) | style | BY-INSPECTION, seen side by side in B's curved probe | ✗ | ✓ code | ✓ | ✗ | ✓ | no |
| Style 6 | Stale module header `bool5r1_probes.rs:10` (still says tier 3 refuses `CurveAlike`), which the PR's own prose sweep pattern matches | style | BY-INSPECTION | ✗ | ✗ doc | ✓ | ✗ | ✓ | no |
| Style 8 | The test-gap sweep fixed the moved instances and left the class: 307 `finished(.., Body::clone ..)` sites in 181 files, incl. `a_curved_keel_in_the_plane.rs:84`; `halves_at_rest` still strips records | style | BY-INSPECTION (count measured with `rg`; no red) | ✗ | ✓ test-gap | ✓ | ✗ | ✓ | no |
| Style 9 | The refusal's recourse text ("move the geometry so the faces…") is unusable for a body's own sliver corner or a kernel recording gap | style | BY-INSPECTION | ✗ | ✗ message text | ✓ | ✗ | ✓ | no |
| Style 10 | `settle` asks `one_carrier()` inside the arm for straights but in the guard for curves: two shapes for one question | style | BY-INSPECTION | ✗ | ✓ code (taste) | ✓ | ✗ | ✓ | no |

## Tally

- **Unilateral A qualifying: 0.**
- **Unilateral B qualifying: 0.**

Neither report raises a MAJOR, so every unilateral finding fails (a). Without (a), the next filter is (d), and only one unilateral finding in each direction would pass it: A NOTE-1 (main's red, which also fails (b)), and B MINOR 1 and NOTE 3. Both reviews were also complete (full verdict, claims, findings, rubric, style), with no sign of an interruption or truncation.

### Fair pair (e)

From the reports, the pair looks fair: same frozen head `313c60c87b`, both probe branches declared, both scopes stated. Each review also discloses what it did not run:
- A did not run the slow set whole, editor-core or pncad.
- B did not run editor-core, the closure, the gates, clippy, M3 or M6.

I did not read rule 4, so whether the pair passes item 4 is not checked here.

## Unilateral MINORs, recorded both directions (rule 6's variance signal)

- **A only:**
  - MINOR-3c: the unit row with the constant closure.
  - MINOR-3d: the closed-ring row with no volume.
- **B only:**
  - MINOR 1: the sliver-corner mover outside the table.
  - MINOR 5: the unit row's stale "Closed" section.

## Not coded as defects, and borderline calls

Not coded as defects of the PR:
- **Main's own reds.** These are process observations about main, not defects of this change:
  - A NOTE-1: the slow-set `offer_rows` red at head and base.
  - Bilateral #2 (A MINOR-2 / B NOTE 1): the endpoint census red on the merge. Both reviewers put the move on main. I kept #2 as a bilateral correspondence so the MINOR/NOTE divergence is on record. It would fail (b) and (a) for the tally anyway.
- **Claim-section and rubric text with no severity.** I coded these only where they are the other report's sole mention of a rated finding (bilateral #7).
  - A claim 1 says it looked for a sliver-corner class and found the profile door refuses it first.
  - B claim 5 says the new wrong-side row covers lines only (a curved pair refuses `UnrecordedContact`). A's claim 4 says the PR's reversed-keel row covers curves, so this is an unresolved factual disagreement, but neither raised it as a finding.
  - The verdict, spec-deviations and rubric sections restate findings already coded.
- **The lane's own disclosures** (M10 unpinned, ruling (a), p10, the stale shared-bounds premise) are reported by the PR, not found by either review.

Borderline calls:
- **B MINOR 1 coded UNILATERAL.** A's probe D row at η = 5e-10 is the same body refusing at head, but A never says it built on main. A also states "I found no mover outside the table", looking at sliver corners only through the extrude door. A therefore saw the refusing body but did not raise the main→head move.
- **A NOTE-2 and B NOTE 5 coded as two unilaterals.** Both start from `unbacked` asking only for an edge–edge record, but they describe opposite failures:
  - A NOTE-2 is a false refusal: a face-pair record the census honours does not back the pair.
  - B NOTE 5 is a false acceptance: an edge–edge record no lane reads backs the pair with its sides unread.

  If they were treated as one defect they would be a bilateral NOTE/NOTE pair, and the counts would be 11 / 8 / 9. The tally would not change.
- **Bilateral #7 rests on B's unrated claim-3 text** (plus Style 4's `same_way` remark). Under a stricter rule that only rated items count as "raised", it would be unilateral A (NOTE, fails (a)), and the counts would be 9 / 10 / 10. The tally would not change.

## Counts

- Bilateral: 10. Of these, 7 have at least one MINOR/NOTE-rated side and 3 are style-on-style.
- Unilateral A: 9 (MINOR 2 · NOTE 3 · style 4).
- Unilateral B: 10 (MINOR 2 · NOTE 3 · style 5).

Divergences:
- Severity: 4, at #2, #3, #6 and #7.
- Evidence only: #4.
- #3 diverges on evidence as well as severity.

Tally: A 0, B 0.
