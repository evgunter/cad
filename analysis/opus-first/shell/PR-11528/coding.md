CODING OF REPORTS A AND B
Sources: A.md and B.md only. dem = DEMONSTRATED, insp = BY-INSPECTION, as the report says
(where a report gives no label, taken from what it describes; marked *).
"style" = a finding raised only in a Style section. Style items that restate a numbered finding are merged into it.
"unrated" = raised only in a claim, rubric or deviation paragraph, with no severity; counted as NOTE.

BILATERAL
#  | id in A | id in B | finding | class | sev A / sev B | demonstrated A / B
1  | MAJOR 1, claims 2-4 (+style 9, rubric on the placed point) | M1, claims 1-2 (+m1 and M1's "mirror case" of a drilled hole, Q7 remark) | only an outline and its own partner are compared; a hole of the opened face within t of the edge gives rim faces of opposite sense lying over each other, handed out in silence; touching at exactly t is handed out too | code | MAJOR / MAJOR | dem / dem   [JUDGEMENT J1]
2  | MINOR 2 (+style 4 in part) | M2 (+S1, claim 4) | loop_crossings drops an edge on an unread carrier (spiric, spline) instead of saying "not read", so the cut list is wrong: A sees untrue late refusals, B a panic in splice | code | MINOR / MAJOR | dem / dem   [JUDGEMENT J2]
3  | MINOR 3 | m1 | opened face narrower than the wall: outlines side by side, no answer for "neither"; refusal talks of a hole or an inside-out face | code | MINOR / MINOR | dem / dem
4  | MINOR 4, claim 7 | m2, claim 7 | Rim(face) names the walls' end on a pocket and moves to the opened part when the pocket breaks out; GUIDE and PR body say otherwise | contract-API | MINOR / MINOR | dem / dem
5  | MINOR 5 | m3 (+S7) | the naming row counts roles only; RimPiece without the hollow's edges, and enters always true, stay green (A: a third mutant too) | test-gap | MINOR / MINOR | dem / dem
6  | NOTE 1 | m5 | a result whose rim has faces of both senses cannot be shelled again | code | NOTE / MINOR | dem / dem
7  | NOTE 2 | m4 | after STEP, faces on one plane share a chart, and an opening that works natively refuses because another face of the chart is not designated | code | NOTE / MINOR | dem / dem   [JUDGEMENT J3]
8  | style 1 | S5 | RIM_SIDES_UNREAD / with_rim_sides_unread: a test's switch in the kernel | code | style / style | insp* / insp*
9  | style 3 | S2 | RimNaming::around and HoleRim::of mean something only where pieces is empty | code | style / style | insp* / insp*
10 | style 6 | S6 (+m2, last sentence) | RoleSeg::Rim's doc still says "annular rim" (A: HoleRim's too) | doc | style / style | insp* / insp*   [JUDGEMENT J4]

UNILATERAL A
11 | MINOR 1, claim 6 | - | a boss within t of the opened face's edge leaves one piece, but refuses as two | code | MINOR | dem   [JUDGEMENT J5]
12 | MINOR 6 | - | no row has a hole whose outline crosses its hollow's; HoleRim::pieces and the second splice loop never run | test-gap | MINOR | insp   [JUDGEMENT J6]
13 | NOTE 1, the counterbore's sentence | - | shelling a counterbore result again says "across 0 m of material ... use a thinner wall" | code | NOTE | dem   [JUDGEMENT J7]
14 | style 2 | - | cycle is cycle_of again | code | style | insp*
15 | style 4, the rest | - | crossings throws the found meeting away and loop_crossings computes every pair again | code | style | insp*
16 | style 5 | - | stale "newest words, pinned" comment; 75 and 76 not pinned | doc | style | insp*
17 | style 7 | - | splice holds four jobs in 130 lines | code | style | insp*
18 | style 8 | - | rule for a rising wall told in six places; module header grew | doc | style | insp*
19 | rubric, test quality | - | the rows' oracles (volume, tier 3, mesh) cannot see overlapping sheets | test-gap | unrated | dem* (by MAJOR 1's bodies)   [JUDGEMENT J6]
20 | claim 8 | - | one of 48 halves cut through a rim refuses, a contact record not read | code | unrated | dem*

UNILATERAL B
21 | - | n1 | one part turn of 300 opens and its mesh fails, ChordLensUncut (thought to be the mesher's own limit) | code | NOTE | dem
22 | - | n2 | 2 of 400 opened bodies, then 1, refused by the STEP import's at-rest gate | code | NOTE | dem*
23 | - | n3 | RimPiece is already an unrelated enum in crates/sweep | code | NOTE | insp*
24 | - | n4 | rim_is_inside's doc rests on every crossing having been found | doc | NOTE | insp
25 | - | S3 | a hole's pieces and its crossings are kept in two places | code | style | insp*
26 | - | S4 | loop_crossings' error type is wider than its errors, narrowed by prose | code | style | insp*
27 | - | S8 | pairs packed into tuples in rim_is_inside and splice | code | style | insp*
28 | - | S9 | measured times written by hand in nextest.toml | code | style | insp*
29 | - | rubric 2 | no row has an opened hole near the outer edge, a spline or spiric edge, or a face narrower than the wall | test-gap | unrated | insp*   [JUDGEMENT J6]
30 | - | Deviations | "No refusal's wording moved" holds for the PR's survey only; 2 of 1,200 differ | doc | unrated | dem*

COUNTS (30 distinct)
Bilateral: 10
Unilateral A: 10 = MAJOR 0, MINOR 2, NOTE 3 (2 of them unrated), style 5
Unilateral B: 10 = MAJOR 0, MINOR 0, NOTE 6 (2 of them unrated), style 4
Tally candidates: A 0, B 0 (B's 0 rests on J2, A's on J1)

TALLY CANDIDATES
None. No finding is both unilateral and MAJOR. The three MAJORs of the two reports are all out because bilateral:
A MAJOR 1 = B M1 (#1): same missing comparison, both MAJOR, both by execution.
B M2 = A MINOR 2 (#2): same filter_map in loop_crossings, both by execution; A rates it MINOR and did not see the panic.
Unilateral MAJORs that are out: none.

JUDGEMENT CALLS
J1 (#1) decides a candidate. The fixtures differ (A: a drilled hole or slot near a rising wall; B: a gap under an arm, near the plate's edge), but both name the same cause, the opened hole never read against the hollow's outer outline. A also shows inside MAJOR 1 that the outcome depends on the bore's seam, because rim_is_inside's point can be a seam vertex past the edge. B has the drilled hole's untrue refusal but not the seam. I kept that inside #1; if the caller splits it off as its own defect at the inherited MAJOR, it is one A candidate (code, dem).
J2 (#2) decides a candidate. Joined on the dropped edge, which both trace to the same line. The panic is B's alone, and is a worse effect of the one defect, not a second defect. If the caller codes the panic apart, it is one B candidate (code, dem, though from a fixture built through test doors).
J3 (#7): A gives one seed and the message "another face on its chart was not"; B gives the T and "designate every face of that chart, or none". Joined as one cause, inferred from the messages. Unjoined: one NOTE for A, one MINOR for B; no candidate changes.
J4 (#4, #10): the behaviour of the name (with the GUIDE's and PR's sentence) is coded apart from the old doc on RoleSeg. Joined, there is one bilateral fewer; no candidate changes.
J5 (#11): A calls it "the same missing reading" as MAJOR 1. Coded apart, since the effect is the opposite (a sound body refused), A rates it apart, and B does not have it. No candidate changes.
J6 (#12, #19, #29): three different gaps. A MINOR 6 is a hole against its own hollow; B's "hole near the outer edge" is a hole against the outer hollow, the case of #1; A's rubric is about oracles, not inputs. None is MAJOR, so no candidate changes.
J7 (#13): split from #6, since B calls the refusal true for the L and channel and did not try the counterbore. No candidate changes.

CONTRADICTIONS
C1 A drilled hole nearer than t to a rising wall. A MAJOR 1: opens in silence, for some seam positions. B M1 and m1: refused by tier 3. A's seam dependence may explain it.
C2 STEP on the overlapping bodies. A MAJOR 1: read-back refuses each. B M1: a STEP round trip accepts the body. Different fixtures.
C3 Boss on the opened face. A MINOR 1: the two-piece refusal is false near the edge. B claim 6: OpenFacesDisconnect is true, the reference also falls into two pieces. B does not state the boss's distance.
C4 The dropped edge. A MINOR 2 and claim 2: always refused, by a later check. B M2: panics. Different carriers and bodies.
C5 STEP operands. A claim 9: held, one difference in 829. B m4: a T or cross does not open at its undersides.
C6 The mutant that reverses the order of cuts on one edge. A: 9 rows red. B: 1 row. The two mutants may not be the same.

TIME (UTC)
Start 2026-12-26 18:22:06, end 2026-12-26 18:23:15
