# Blind coding of the two reviews of PR 9597

Sources read: `A.md` and `B.md` in this directory, nothing else. Style
sections (A "Style", B "Style", and B's spec-deviation item on
`Star::cut_reach` re-deriving `Dir::drawn`, which repeats its Style Q1)
are set aside.

Verdicts as given: A NOT-MERGEABLE-AS-IS; B APPROVE-WITH-FIXES.

## 1. Every finding, coded

| id | review's label and subject | class | evidence | code | pairs with | notes |
|---|---|---|---|---|---|---|
| A-M1 | MAJOR 1: `Dir::of_bound` `Conic` and `Bisector` arms pinned by no test; 9 of 13 mutants survive (a1-a4 at `of_bound`; a8, a12 one-sided `cut_reach`; a9, a10, a14 one-sided reach at `vtxfac` query edge, `recl` flanker, `recl` line) | test-gap | executed: mutants survive fast set (5358) and slow rows of touched files (359); A's probe distinguishes a1/a2 from the head (table of A-M3); the candidate row itself was not run with its assertions | BILATERAL | B-M2 (MAJOR) | same severity. Site overlap: `of_bound` Conic (a1/a2 = B's F2/F), query edge (a9 ~ J), flanker (a10 ~ K), recl line (a14 ~ L). A-only sites: `of_bound` Bisector arm (a3/a4), one-sided `cut_reach` (a8/a12); B covers the divider's one-sided reach at the producer instead (C/C2) |
| A-M2 | MAJOR 2: gate red on frozen head (`every_withdrawn_tolerance_stays_withdrawn`); PR body says slow rows of edited files pass, but its filter cannot select the row | claim-only (the code failure is pre-existing, red on the merge base, filed on main) | executed: red CI row (run 50440653741), red on head and base locally | BILATERAL | B-m1 (MINOR) | **severity divergence**: MAJOR in A, MINOR in B. No contradiction on the facts (both: red on base, same message, filter mismatch) |
| A-M3 | MAJOR 3: the differential could not see a move; a decided-to-refused class exists and is not reported to Ev as the unit's row requires | contract (the unit's reporting obligation) / claim | executed: reach logger (4634 + 54,009 bounds, no curved bound at a length different from the old lever); hand-built probe at `cone_classes` | BILATERAL | B-M1 (MAJOR) | same severity. Mild divergence: A says the move's "direction is toward a refusal"; B shows both directions (Out -> refusal, and refusal -> On). Not a contradiction of A's measured cells, but A's direction sentence is incomplete against B's table |
| A-m4 | MINOR 4: the loud refusal is not only the apex's (second `None` source in `cut_reach`); none of its five arms has a row | test-gap + claim | by inspection | BILATERAL | B-m2 (MINOR) | same severity. B demonstrates the "no row" half by execution (mutant N survives); A by reading only |
| A-m5 | MINOR 5: two-cubes row gives every face arm 1e-6 | test (fixture honesty) | executed: row passes with the corrected arm and still kills least-of-cone | BILATERAL | B-N2 (NOTE) | **severity divergence**: MINOR in A, NOTE in B. Both agree the kill does not rest on it |
| A-m6 | MINOR 6: reflex-bisector and refine-cut rows hold exact reaches only; a8, a12 survive | test-gap | executed (surviving mutants from A-M1) | BILATERAL (same defect as A-M1) | B-M2 (its C/C2 part, MAJOR) | **severity divergence on this part**: A MINOR, B MAJOR. Within A it duplicates A-M1's defect; deduped into D1 |
| A-N7 | NOTE 7: M2 row's doc says the bisector runs past half a turn from each edge; it is the corner that is | doc-only | by inspection | UNILATERAL A | - | B-m3 concerns "at or past half a turn" too, but a different defect (straight rung under half a turn), so not a pair |
| A-N8 | NOTE 8: a curved query edge's given sides read at extent from below while the cone reads it at its reach | code (deferred to part B) | by inspection | BILATERAL | B-N1 (NOTE) | same severity |
| A-N9 | NOTE 9: the tie's over-charge claim not tested | test-gap (untested claim) | not tested | BILATERAL | B-N3 (NOTE) | same severity |
| A-SD | spec deviation (unlabelled): the two-cubes body is said to be "a row under both lever functions"; the least-of-cone result is not rowed | claim | by inspection | UNILATERAL A | - | not a labelled finding; recorded only |
| B-M1 | MAJOR 1: a class of verdicts moves outside the suites, part to a new refusal; body says none moves | contract / claim | executed: same probe on base and head, table of readings; verdict logger 14,752 verdicts equal | BILATERAL | A-M3 (MAJOR) | see A-M3 |
| B-M2 | MAJOR 2: reach can be undone or read one-sided at its consumer (`of_bound`, `cone_classes`, `recl`, `line_fans`) and at the corner divider; 10 of 16 mutants survive (F2, F, B, C, C2, J, K, L, I, I2) | test-gap | executed: mutants survive topo gate suite; two candidate rows written, run green on head and red under F, F2, J, A, B; no row for C, C2, K, L, I, I2 | BILATERAL | A-M1 (MAJOR), A-m6 (MINOR) | B-only sub-sites: mutant B (divider read at `next`'s reach, survives because the reflex row walks one orbit order) and I/I2 (which ray `line_fans` mirrors). See caveat 2 |
| B-m1 | MINOR 1: hosted gate red on a main-red row; body does not say so | claim-only (pre-existing) | executed: red CI row, red on both trees | BILATERAL | A-M2 (MAJOR) | severity divergence, see A-M2 |
| B-m2 | MINOR 2: "refuses loudly, and only there" pinned by no row; the `None` has a second source | test-gap + claim | first half executed (mutant N survives), second by inspection | BILATERAL | A-m4 (MINOR) | same severity |
| B-m3 | MINOR 3: a corner's divider is not always at or past half a turn (`sector_shape` straight rung); the filed open point does not name this site | contract (reading vs the README rule) / doc | by inspection | UNILATERAL B | - | MINOR |
| B-m4 | MINOR 4: `line_fans` `Across` line read at the line's own reach, where the row's cut sentence has the wedge mint it | contract (reading vs the rule) | by inspection; I/I2 (from B-M2) show no row holds the site | UNILATERAL B | - | MINOR. A touches `line_fans`' use of `opposite` only for unit reversal (A's a5, killed) and never raises this |
| B-N1 | NOTE 1: one edge read at two levers in `cone_classes` | code (deferred) | probe observation | BILATERAL | A-N8 (NOTE) | - |
| B-N2 | NOTE 2: two-cubes fixture arm always 1e-6 | test (fixture honesty) | executed | BILATERAL | A-m5 (MINOR) | severity divergence |
| B-N3 | NOTE 3: tie argued, not tested | test-gap (untested claim) | by argument | BILATERAL | A-N9 (NOTE) | - |

## 2. Counts after dedup

Underlying defects (each counted once):

**Bilateral: 7**

| defect | A | B | severity |
|---|---|---|---|
| D1 the cone's use of the new reach is unpinned (mutants survive) | M1 (+ m6) | M2 | MAJOR / MAJOR; partial divergence: the walk-divider "exact reaches only" part is MINOR in A (m6), MAJOR in B |
| D2 a decided-to-refused class moves and is not reported; the differential was blind | M3 | M1 | MAJOR / MAJOR |
| D3 gate red on a pre-existing main-red row; body's slow-row claim does not hold | M2 | m1 | **MAJOR / MINOR** |
| D4 loud refusal unpinned and not only the apex's | m4 | m2 | MINOR / MINOR |
| D5 two-cubes fixture arm always 1e-6 | m5 | N2 | **MINOR / NOTE** |
| D6 one edge read at two levers in `cone_classes` | N8 | N1 | NOTE / NOTE |
| D7 the tie untested | N9 | N3 | NOTE / NOTE |

Severity divergences: 2 outright (D3, D5), 1 partial (D1's walk-divider part).
Contradictions: none on facts. The direction-of-move sentence in A-M3 is
incomplete against B-M1's table; and A's C2/C6 read the corner divider's
"lesser" as pinned (its a6 killed), where B's mutant B shows it pinned for
one orbit order only (tension, not contradiction: different mutants).

**Unilateral A: MAJOR 0, MINOR 0, NOTE 1** (A-N7, doc-only). Plus one
unlabelled spec-deviation item (A-SD, claim).

**Unilateral B: MAJOR 0, MINOR 2, NOTE 0** (B-m3, B-m4).

## 3. Tally

**Tally: 0 for A, 0 for B.**

No finding is both UNILATERAL and MAJOR: every MAJOR in either review
(A-M1, A-M2, A-M3, B-M1, B-M2) pairs with a finding in the other review
at some severity, so (a) fails for all of them before (b)-(d) are reached.

## 4. Edge-case rulings

- **MAJOR in one, MINOR or NOTE in the other.** Bilateral, by the
  instrument's words "the other never mentions it at any severity". Applies
  to D3 (A-M2 MAJOR, B-m1 MINOR) and to D1's walk-divider part (A-m6 MINOR,
  B-M2 MAJOR). Neither enters the tally. (D5 diverges MINOR/NOTE but has no
  MAJOR side.)
- **Not caused by the PR.** D3: both reviews ran the red row on the merge
  base and found it red with the same message; it is filed open on main.
  The failing code is not the PR's. What the PR contributes is a body claim
  ("slow rows of the edited files pass") whose filter could not select the
  row, so the finding's class is **claim-only** and it **cannot count under
  (b)**. Even read as a red-CI-row code finding it would be excluded by (a),
  being bilateral. (B also names a second pre-existing red,
  `the_square_wall_arm_agrees_with_the_traced_section`, only in its
  executed list, not as a finding.)

## 5. Caveats

1. **Fair pair.** Neither review says it was interrupted or truncated. Both
   report runs they stopped on their own: A stopped sweep's slow rows after
   about twenty minutes (6 of 4514 rows); B stopped topo's slow rows at 199
   of 428 after about 80 minutes (all `boolean::`, `link`, `star`,
   `bound_side` rows ran; none of `topo::all`). A ran the 359 slow rows of
   the touched files to completion. Neither ran sweep, verbs or pncad.
   Neither excluded on this ground.
2. **Granularity of D1.** I coded A-M1 and B-M2 as one defect: both frame it
   as "the reach handed to the cone is unpinned at its consumers, mutants of
   the unit survive", both headline the `of_bound` `Conic` arm, and both
   group the one-sided mutants as one shape ("a reach known between two
   bounds read at one"). A coder who instead splits by site would get
   unilateral sub-defects inside MAJORs:
   - B's mutant B (corner divider read at `next`'s reach; the reflex row has
     one orbit order): test-gap, surviving mutant, and B's candidate row is
     red under it. This would meet (a)-(d) and tally **1 for B**. It is a
     different shape (wrong edge, not one-sided), which makes it the
     strongest case for a split.
   - B's I/I2 (`line_fans` mirrored ray) and A's a3/a4 (`of_bound` Bisector
     arm) and a8/a12 (one-sided `cut_reach`): surviving mutants with no row
     run red against them. Under a strict reading of (d) ("a surviving
     mutant gone red") they fail; under a reading that takes a surviving
     mutant alone as execution evidence of a test gap, they would add 1 to B
     (I/I2) and up to 1-2 to A. I applied the strict reading and the
     finding-level coding, giving 0/0.
3. A-M3/B-M1 and B-m3/B-m4 rest on hand-stated sectors, not bodies built
   through the public Boolean; both reviews say so. This does not affect
   the tally.
