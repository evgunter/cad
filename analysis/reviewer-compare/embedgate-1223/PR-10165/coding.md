# Correspondence coding, frozen commit 55b166ba9a

Coded blind from A.md and B.md under protocol rules 5 to 7. Verdicts agree: both APPROVE-WITH-FIXES. Items marked (checked) were compared against the code at the commit. "Style" means the report listed the item in its style section with no severity.

## Findings

| # | Finding | Held by | Severity, confidence: A | Severity, confidence: B | Basis | Divergence |
|---|---|---|---|---|---|---|
| 1 | Claim 7 is false on a cone: `outside` is `None`, so an edge with a good tie AND a side fact, held before by its tie, is now refused (`injective.rs:22456-22457`) (checked) | **Bilateral** (A MAJOR 1, B MINOR 1) | MAJOR, sure | MINOR, sure of the mechanism, likely reachable | Demonstrated by both. A: unit reading and two STEP bodies. B: unit scratch row only | **Severity: MAJOR / MINOR.** Fact: A reached it with a body, where tier 3' refuses anyway; B built none and calls it a pair that "certified". Both agree it is fail-closed. A adds that no test row covers the case |
| 2 | The `TangencyUnread` user-facing sentence is stale: "does not read how an edge parts from a face there" (`clearance.rs:1929-1930`, pinned in `clearance_refusals_say_what_they_found.rs`) (checked) | **Bilateral** (A MINOR 2, B MINOR 2) | MINOR, sure | MINOR, sure | Inspection, both | None in severity. A also names the shell message (`shell.rs:922`) and its pin |
| 3 | The refused-dip rows accept any `EmbeddingUncertified` but `TangencyUnread`, so cannot tell a budget or floor refusal from another cause (checked) | **Bilateral** (A MINOR 3, B S7) | MINOR, sure | Style, unsure | Inspection, both | **Severity: MINOR / style**, and sure / unsure. A cites the lines and the stricter horn row |
| 4 | Stale module prose after the new facts: `:1179` "one reader"; `:23054` "held to tier 3's ties" (checked) | **Bilateral** (A NOTE 4, B NOTE 8) | NOTE, sure | NOTE, sure | Inspection, both | None in severity. B adds a third instance, the `Tangent` doc near `:21961` |
| 5 | `outside`'s doc promises `None` for a separator that is no face's carrier, but `Psi::Carrier` is also built for such surfaces and would get a side; latent (checked: the function matches on kind alone) | **Bilateral** (A NOTE 4 third bullet, B S2) | NOTE, sure | Style, sure | Inspection, both | **Severity: NOTE / style.** A names a sphere, B spheres and cylinders; both say unreachable today |
| 6 | The tracker row asks for blades at `f64` and `Interval`; no Interval lane, and the Fixed section does not say so | **Bilateral** (A NOTE 5, B NOTE 7) | NOTE, likely | NOTE, likely | Inspection, both | None |
| 7 | `held_to_ties` now holds edges to sides too; its name says only ties | **Bilateral** (A style 3, B S4) | Style, likely | Style, sure | Inspection, both | Confidence only |
| 8 | `KeptAlong` nearly repeats `EdgeAlongFace` | **Bilateral** (A style 1, B S6 first half) | Style, matters most, sure | Style, likely | Inspection, both | Weight: A's top style item, a minor one for B. A says no crossing is needed; B notes `Tie` sets the precedent |
| 9 | The two step-import files duplicate the quartic blade and its helpers (checked) | **Bilateral** (A style 4, B S6 second half) | Style, likely | Style, likely | Inspection, both | None |
| 10 | An in-band dip on a plane floor used to refuse at once and now walks to the budget (43 to 84 s); the PR body does not state the cost | **Unilateral A** (NOTE 6) | NOTE, sure of the times | - | Demonstrated (measured) | - |
| 11 | `turned` in the sign row rewrites `flip` (checked: identical match) | **Unilateral A** (style 2) | Style, sure | - | Inspection | - |
| 12 | The sign row builds its cone `psi` by hand, so the real `implicit_of` nappe is never set against `outside` | **Unilateral A** (style 5) | Style, unsure | - | Inspection | - |
| 13 | "The chart's normal, which its bend was read against" is not what tier 3 does (it reads the implicit gradient turned by the sense); repeated in the sign row, `outside`'s doc and the PR body; the conclusion still holds | **Unilateral B** (MINOR 3) | - | MINOR, sure | Inspection | - |
| 14 | A sphere or torus separator rests on the sign row alone; no body runs tier 3 into the question for either | **Unilateral B** (MINOR 4) | - (see unsure pairings) | MINOR, sure | Demonstrated in part: mutants go red only on the unit literal | - |
| 15 | Crossing blades are refused as `WitnessUnverified`, `Uncertified` or `BoundaryMeetsItself`, not told `Crosses` | **Unilateral B** (NOTE 5) | - (see unsure pairings) | NOTE, no confidence given | Demonstrated (bodies run) | No conflict: both say no `Crosses` was lost in what they ran |
| 16 | An unrelated `## Spec` in another tracker file rides in the diff, unmentioned in the body | **Unilateral B** (NOTE 6) | - | NOTE, sure | Inspection | - |
| 17 | `outside` and `turn_read` answer one question (which side of `psi` is outward) two ways in one loop body | **Unilateral B** (S1) | - | Style, matters most, sure | Inspection | - |
| 18 | "Has a fact" is spelt twice (`:22456`, `:22513`), kept in step by hand (checked) | **Unilateral B** (S3) | - | Style, likely | Inspection | - |
| 19 | The `peekable` pair with `&& all && all` reads awkwardly | **Unilateral B** (S5) | - | Style, unsure | Inspection | - |
| 20 | The body's "which ends must be asked is its own unit" names no tracker file | **Unilateral B** (S8) | - | Style, likely | Inspection | - |

Observations inside the claim-by-claim sections that neither report raised as a finding are not numbered. The nearest to one: both ran a valid blade clearing by 10 ε and saw it refused; only A adds that the PR body gives just 3 ε and 30 ε. No factual conflict was found there. Topo red counts differ (A 2, B 9), but the two ran different partial sets and both report them as pre-existing.

## Unsure pairings

- **3 (A MINOR 3 with B S7).** B names no line or file. Paired because "any `EmbeddingUncertified` but `TangencyUnread`" is exactly the assertion at A's two sites. Fairly sure.
- **5 (A NOTE 4 third bullet with B S2).** A files it as a stale doc, B as a convention where a type would do. Paired as one defect: the doc's `None` claim is not enforced by the code. Split off from 4 because the fix differs. If kept inside 4, the bilateral total falls by one.
- **8 and 9 (B S6).** B puts both in one bullet; A has two. Split, as they are two duplications in different crates. Counting B's bullet once would lower the bilateral total by one.
- **14 (B MINOR 4).** A says of sphere and torus "the PR's unit row, my mutants of it, and the formulas only; no body", and lists those bodies as not checked. That states the limit of A's own evidence and never faults the PR's tests, so it is coded unilateral. On a strict reading of "never mentioned it" it would be bilateral.
- **15 (B NOTE 5).** A records that bent-through edges "were refused in every mode" without remarking that they are not told `Crosses`. Coded unilateral; the same caveat applies.
- **1, A's "no row covers cone + tie + side".** Kept inside 1 as the test side of the same defect (dedup), not a separate unilateral.

## Totals

- Distinct findings: **20**
- Bilateral: **9** (1 to 9)
- Only A: **3** (10 to 12): 1 NOTE, 2 style
- Only B: **8** (13 to 20): 2 MINOR, 2 NOTE, 4 style
- Severity divergences: **3** (1: MAJOR/MINOR; 3: MINOR/style; 5: NOTE/style). Only 1 is between two assigned severities.

## Tally (rule 6)

**Nothing qualifies.** The only MAJOR, finding 1, is bilateral, so it fails 6(a), although it is a code/contract defect (b) demonstrated by execution (d). No unilateral finding was raised as MAJOR. Unilateral MINORs: A 0, B 2.

6(e): neither report discloses an interruption, a glimpse of the other lane or a relaxed method. B capped its topo run at 40 minutes and A left the same set incomplete. The briefs were not seen, so the fair-pair test is the orchestrator's to confirm; it does not affect the empty tally.
