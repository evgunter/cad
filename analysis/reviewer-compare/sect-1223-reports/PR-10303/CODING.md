# Blind coding, PR 10303 (A.md, B.md; rules 5 and 6 of the dual-review protocol)

"st." = raised in Style or Rubric only, "cl." = raised in the claims or spec-deviation section only; neither carries a severity. EXEC = DEMONSTRATED BY EXECUTION, INSP = BY INSPECTION. Class "doc" = doc/claim.

## 1. Correspondence

| # | Finding | A | B | Correspondence | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | No suite has run on the frozen head; the green list predates a merge of main | 1, MINOR | 1, MAJOR | BILATERAL | process | INSP (check runs and diff stat looked up; both label it demonstrated) |
| 2 | Rod×cone boolean about 1.5× slower: readers rebuild per whole stored net (`length_upper_bound`); undisclosed, no row holds the cost | 2, MINOR; st. 2 | not raised (timing not run) | UNILATERAL A | code | EXEC (timings, stack samples) |
| 3 | `of_edge` duplicates `read_or_derive`; module doc, `Certified`, `counts` still say one rule serves both | 3, MINOR; st. 1 | not raised | UNILATERAL A | doc (with a structural half) | INSP |
| 4 | Three docs still state the old "support is the edge's" rule (`certify.rs`, `euler.rs`) | 4, MINOR; st. 4 | not raised | UNILATERAL A | doc | INSP |
| 5 | `CarriedComponent` doc false: `seat` gives another span and keeps the certificate | 5, NOTE | 8, MINOR; st. Q2/Q5 | BILATERAL | doc | INSP |
| 6 | PR body's "fields are private" reads wider than the code (`shape`, `winds`, … public) | 5 (second half), NOTE | not raised (claim 6 says "fields private") | UNILATERAL A | doc | INSP |
| 7 | At `f64`, `covers` says yes to intervals no view can be cut over (over a turn, reversed); its doc misses them | 6, NOTE; st. 7 | not raised | UNILATERAL A | contract-API | EXEC |
| 8 | "Run back twice it is `carrier` again" false by bits at `-0.0`; effect is a missed read | 7, NOTE | 3, MINOR; st. Q5 | BILATERAL | doc | EXEC |
| 9 | `work/ssiarith/log.md` names `span()`, the method is `params()` | 8, NOTE | not raised | UNILATERAL A | doc | INSP |
| 10 | "Loses nothing but time" (cones) also fails because a chord can stop where the march did not (the PR's own row says so) | cl. 5 | not raised | UNILATERAL A | doc | INSP |
| 11 | README C2 ("the proof at rest is the proof first made") not reconciled with held march certificates over a slab | not raised as a defect (see note i) | 2, MINOR; st. Q4 | UNILATERAL B | doc | INSP |
| 12 | "Exact for every kind" overstates: `f64` evaluation of a net and its run-back differ by up to 1.3e-15 | not raised | 4, NOTE; st. Q5 | UNILATERAL B | doc | EXEC |
| 13 | Row `a_split_child_reads_…_records_alike…` stays green with the replay removed; its name promises more | not raised (cl. 8 names only the row that goes red) | 5, MINOR; st. Q3 | UNILATERAL B | test-gap | EXEC (surviving fault; another row catches it) |
| 14 | `door_limbs` cuts the view again beside `reading_of`, with a different, apparently unreachable refusal | st. 3 | 6, MINOR; st. Q1 | BILATERAL | code | INSP |
| 15 | Several spellings of "clamped view of a carrier over a span" (`certified_net`, `net_over`, …) | st. 3; Rubric | st. Q1; Rubric | BILATERAL | code | INSP |
| 16 | Dead `Lane::AtRest` arm in `searched`, error arm in `prove_again` | not raised | 7, MINOR; st. Q6 | UNILATERAL B | code | INSP |
| 17 | `Proved` / `CarriedComponent` hold a second copy of the certificate's carrier and span | st. 5 | st. Q1 | BILATERAL | code | INSP |
| 18 | `ProvedBy`: `PhantomData` twice and a cfg'd fn pointer | st. 6 | st. Q2; Rubric | BILATERAL | code | INSP |
| 19 | One re-import gap differs from base in the 9th digit | not raised | 9, NOTE | UNILATERAL B | note | EXEC |
| 20 | `f64` reads past the base turn where a box derives; logs not compared through a body | not raised (box exclusion probed, not this consequence) | 10, NOTE | UNILATERAL B | note | EXEC |
| 21 | STEP export or re-import fails on many results, the same at base | cl. 9 | 11, NOTE | BILATERAL | note (pre-existing) | EXEC |
| 22 | Lofted-cylinder: `VolumeUncomputable`, and union volume differs by operand order in the 7th digit, same at base | not raised | 11 (second half), NOTE | UNILATERAL B | note (pre-existing) | EXEC |
| 23 | One refusal changed kind against base: rod×cone (A−B)∪(A∩B) | cl. 11 | not raised (reports the same refusals on its own pairs) | UNILATERAL A | note | EXEC |
| 24 | `carried_far` compares by `==`, `covers` by bits | not raised | cl. 10; st. Q4 | UNILATERAL B | note | INSP |
| 25 | Loosened dual-copy row: compares the locus otherwise, and was only read, not shown to go red | cl. 12 (judged still to catch) | cl. 12; st. Q3 (could not show it) | BILATERAL | note | INSP |
| 26 | With the cone exclusion removed, no end-to-end result changed; only the unit tests show the need | not raised | cl. 5; st. Q6 | UNILATERAL B | note | EXEC |
| 27 | Alternative design: make the search's certificate a door certificate once | not raised | st. Q7 | UNILATERAL B | note | INSP |

Notes on judgement calls:
- (i) Line 11: A's claim 2 states the underlying fact (a marched proof is unique only inside the slab, so "the two are not the same claim") but calls the claim held and never mentions README C2. The defect B raises is the unreconciled clause, so it is coded unilateral. Coding it bilateral would drop B's unilateral MINORs to 2 and leave the tally as it is.
- (ii) Line 3 joins A's finding 3 and Style 1, which A cross-references. Split, the structural half is an unranked style point; no count changes.
- (iii) Lines 14 and 15 are separate because B ranks one and only styles the other; A's Style 3 covers both.
- (iv) Plain "not run" statements, and deviations the PR itself reports and the reviewer accepts, are not coded as findings.

## 2. Severity divergences among the bilateral findings

- Line 1 (no suite on the head): A MINOR, B MAJOR. Both make it a condition of merging.
- Line 5 (`CarriedComponent` doc): A NOTE, B MINOR.
- Line 8 (`-0.0` run-back): A NOTE, B MINOR.
- Line 14 (`door_limbs`): A unranked (style), B MINOR.
- Line 21 (STEP): A unranked (claims), B NOTE.
- Lines 15, 17, 18, 25: unranked by both, no divergence.

## 3. Tally (rule 6)

The only finding raised as MAJOR by either reviewer is line 1:
- (a) unilateral and MAJOR: **FAILS**. B raised it as MAJOR, but A raised it too, as MINOR.
- (b) code / test-gap / contract-API: **FAILS**. It is process.
- (c) dedup: passes, one defect counted once.
- (d) demonstrated by execution: **FAILS**. It rests on looked-up check runs and a diff stat, with no red probe, mutant, row or wrong value.
- (e) fair pair: passes on the face of the reports. Neither reports an interruption of the review, a method relaxation or a glimpse. B says one stream of planted faults stopped early, a disclosed limit of its battery. The briefs were not seen, so the orchestrator confirms this one.

Every other finding fails (a), since none was raised as MAJOR. That includes the unilateral ones that pass (b) and (d): line 2 (A, MINOR), line 7 (A, NOTE) and line 13 (B, MINOR).

**Tally: 0.**

## 4. Unilateral MINORs

- **A only: 3.** Line 2 (rod×cone slowdown), line 3 (one rule no longer serves both), line 4 (three stale docs).
- **B only: 3.** Line 11 (README C2 unreconciled), line 13 (row stays green without the replay), line 16 (dead `Lane::AtRest` arm).

Totals: 27 distinct findings: 9 bilateral, 8 unilateral A, 10 unilateral B.

## 5. Headline

Both reviews say APPROVE-WITH-FIXES, find no unsound read, and agree on the one merge condition, that no suite has run on the frozen head (A MINOR, B MAJOR). No finding meets rule 6, so the tally is zero, with three unilateral MINORs in each direction.
