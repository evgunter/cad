CODING OF REPORTS A AND B
Sources: A.md and B.md only. dem = DEMONSTRATED, insp = BY-INSPECTION, as the report says
(where a report gives no label, taken from what it describes; marked *).
"style" = a finding raised only in a Style section. Style items that restate a numbered finding are merged into it.
"unrated" = raised only in a claim or deviation paragraph, with no severity.

BILATERAL
#  | id in A | id in B | finding | class | sev A / sev B | demonstrated A / B
1  | MAJOR 1, claims 1-3 (+style 10 in part) | M2 (+style Q5 rims_clear doc in part) | rims_clear never asks about the inner wall lengthened above the opening; it runs through another part of the body, winding 2, no error | code | MAJOR / MAJOR | dem / dem
2  | MAJOR 4, rows "uneven on a curved edge", claim 8 | M3, claim 8 | openings beside a curved joint (extruded part with an arc side, narrowing cone wedge) open on main, refuse here; wider than "What is lost" | code | MAJOR / MAJOR | dem / dem   [JUDGEMENT J1, J2]
3  | MAJOR 5, "shelling again" | m1 | an opened body with leaning walls cannot be shelled again; unlisted | code | MAJOR / MINOR | dem / dem   [JUDGEMENT J3]
4  | MINOR 2 | n1 | rims_clear lets an undecided pair through (A: the PR body says the opposite; B: a body 5-9 nm away opens in silence, harmless) | code (A's part: doc) | MINOR / NOTE | insp / dem   [JUDGEMENT J4]
5  | MINOR 4 | m4 | Python Node.shell text describes the old rim | doc | MINOR / MINOR | insp / insp
6  | style 3 | style Q4 | old-rim prose elsewhere (shell.rs both; B also editor-core node.rs; A also cycle_of, duplicate_in_loop) | doc | style / style | insp* / insp*
7  | NOTE 2 | n4 | Rim(first) becomes RimEnd, and the face count jumps, as soon as a wall leans past the band | contract-API | NOTE / NOTE | dem / dem*   [JUDGEMENT J5]
8  | claim 11, two of its three green mutants | m2 | in-band decisions (square_end, one_surface; B also rim.rs) held by no sweep row | test-gap | unrated / MINOR | dem / dem
9  | claim 11, third green mutant | style Q3 (other-solid part), M20 | exemption for another solid resting on the opening read by no row | test-gap | unrated / style | dem / dem   [JUDGEMENT J6]

UNILATERAL A
10 | MAJOR 2 (+style 2, style 10 in part) | - | opening four faces of a box (three of some bodies) panics: bare parts off a ring, cycle_of hits unreachable! | code | MAJOR | dem
11 | MAJOR 3 (+style 1, style 10 in part) | - | slanted opening refuses if the round wall is two or more arcs; repin leaves the seam's declared source at its old span; 72 of 72 | code | MAJOR | dem (cause: read, not traced)
12 | MAJOR 4, the rest, claim 10 | - | other openings lost: shallow corner facet and convex polyhedra (opened face goes in by the deepest wall's lean, eats a short edge); slanted half-round bar at its round side ("neither straight nor a circle") | code | MAJOR | dem   [JUDGEMENT J2]
13 | MAJOR 5, the rest, claim 7 | - | other uses lost: STEP read-back of a slant-cut cone cup and a drafted boss; plane cuts of the same | code | MAJOR | dem   [JUDGEMENT J3]
14 | MINOR 1 (+MAJOR 4 row "at the cut", claim 4) | - | a small step beside a patch is wound both ways and refuses NotValid | code | MINOR | dem (cause likely)   [JUDGEMENT J7]
15 | MINOR 3, claim 12 | - | disclosed worst cost 4.6 s is not the worst; 10.7-18 s measured | doc | MINOR | dem
16 | NOTE 1 | - | flat wall leaning within the band mostly gives 2 ends and 2 struts, not the flat end the PR body states | doc | NOTE | dem   [JUDGEMENT J5]
17 | NOTE 3 | - | wall gate's "of material" said of an air gap (PR files it) | doc | NOTE | dem*
18 | style 4 | - | two opposite statements on whether the depth is a free choice | doc | style | insp*
19 | style 5 | - | Bernstein product written out twice more | code | style | insp*
20 | style 6 | - | small loop walkers duplicated | code | style | insp*
21 | style 7 | - | outside: false stated six times, filled in later | code | style | insp*
22 | style 8 | - | band is 170 lines and four jobs | code | style | insp*
23 | style 9 | - | one_surface asked of neighbours only; shallow facets might add up | code | style | insp (no body built)
24 | style 11 | - | square_end.rs:4 points to the wrong file for O4 | doc | style | insp*
25 | style 12 | - | RimEnd takes HoleRim's place in RoleSeg against the append rule | contract-API | style | insp*

UNILATERAL B
26 | - | M1 (+style Q2, style Q5 rims_clear doc in part) | an end that runs into another solid of the same body opens in silence, winding 2: the "rests" exemption also takes a transversal crossing | code | MAJOR | dem   [JUDGEMENT J6]
27 | - | m3 | steps left out of rims_clear: no row red | test-gap | MINOR | dem
28 | - | n2 | PR body cites a tracker file not in the tree | doc | NOTE | insp*
29 | - | n3 | parts of a split r4-r6 cup add up only to 1e-3 to 1e-2 mm³ (1e-11 on main) | code | NOTE | dem*
30 | - | style Q3 (own-wall part) | own-wall exemption can be deleted with every row green | test-gap | style | dem
31 | - | style Q5 NO_KIND | message "neither straight nor a circle" slightly untrue | doc | style | insp*
32 | - | style Q7 | opening_depths takes three samples for a maximum | code | style | insp*
33 | - | style Q1 | emit_shell searches for a step's corner that rim.rs already knew | code | style | insp*
34 | - | Deviations | O4's "one routine makes a set of faces thick" is not what the code does; Not yet covers part | doc | unrated, counted as NOTE | insp*

COUNTS (34 distinct)
Bilateral: 9
Unilateral A: 16 = MAJOR 4, MINOR 2, NOTE 2, style 8
Unilateral B: 9 = MAJOR 1, MINOR 1, NOTE 3, style 4
Tally candidates: A 4 (2 firm, 2 resting on J2 and J3), B 1 (firm)

TALLY CANDIDATES
#10 (A MAJOR 2): IN, firm. Unilateral, MAJOR, code, panic reproduced on several bodies. B tried two and three opened faces, not four, and reports no panic.
#11 (A MAJOR 3): IN, firm. Unilateral, MAJOR, code, 72 of 72 refuse where main opens each one compared. All of B's M3 losses carry one other message, so this is not part of B M3.
#26 (B M1): IN, firm. Unilateral, MAJOR, code, winding 2.0 measured and cause shown by a mutant. A only notes that the exemption has no row (#9), and reports no crossing.
#12 (A MAJOR 4, the rest): IN, on J2. Unilateral, code, run on both trees; the MAJOR is inherited from the whole finding.
#13 (A MAJOR 5, the rest): IN, on J3. Unilateral, code, run on both trees; the MAJOR is inherited from the whole finding.
Unilateral MAJORs that are out: none. MAJORs that are out because bilateral: A MAJOR 1 = B M2 (#1); the shared part of A MAJOR 4 = B M3 (#2); the shared part of A MAJOR 5 = B m1 (#3).

JUDGEMENT CALLS
J1 (#2): classed code, not doc. Both reports frame it as an incomplete list, but what they ran is an opening that works on main and refuses here. It is bilateral either way, so no candidate changes.
J2 (#12) decides a candidate. A rates MAJOR 4 as one finding headed '"What is lost" is incomplete'; I split off what B M3 does not have (other messages, other causes) and let it keep MAJOR and class code. If the caller reads MAJOR 4 as a claim-only finding (doc), or as wholly bilateral with M3, #12 is out. If split by cause it is two (facet and polyhedra; round side), not one. Some of A's polyhedra give #2's message, and that part belongs to #2.
J3 (#3, #13) decides a candidate. A rates MAJOR 5 as one finding; its largest part (8 of 8 bodies) is shelling again, which is B m1. The STEP and plane-cut remainder keeps MAJOR by inheritance only. If the caller reads MAJOR 5 as wholly bilateral, #13 is out. If split by use it is two.
J4 (#4): joined on the one behaviour, an undecided pair let through. A's complaint is the PR body's sentence, B's is a body that shows it. Unjoined: one MINOR for A, one NOTE for B; no candidate changes.
J5 (#7, #16): B n4 covers both the change of name and the change of face count; joined to A NOTE 2, and A NOTE 1 (in-band leans against the PR's wording) left apart. No candidate changes.
J6 (#9, #26): A's green mutant on the exemption is coded as a test gap shared with B's style Q3, not as a sighting of B M1, since A says only that no row reads the exemption, and not that it is wrong. If the caller reads it as a sighting, #26 is bilateral and B has no candidate.
J7 (#14): the "at the cut" row of A MAJOR 4 refers to MINOR 1, so it is coded there, at A's own MINOR. At MAJOR it would be a further A candidate.

CONTRADICTIONS
C1 What the PR body says of an undecided pair. A MINOR 2: that it refuses. B M2 and n1: that the let-through is disclosed. Direct.
C2 opening_depths. A claim 10 and MAJOR 4: it refuses plain bodies with a shallow facet. B claim 10: no ordinary opening found that refuses for it alone. Direct.
C3 Crossing ends. A claim 3: refused in every case tried. B M1: open in silence when the other part is another solid. Different fixtures.
C4 Cost against 8b2af0c770. A: slower on the slanted half-round bar, 1.3-2 times, and about 4% faster on the rounded cup. B: not slower, rounded cups about a quarter faster. B did not time the bar; the cups' drafts differ.
Weaker, inputs differ or are not stated to match:
C5 STEP. B claim 7: sharp cups come back, rounded ones do not, as the PR says. A MAJOR 5: two further bodies do not.
C6 Several opened faces. B claim 2: two and three at a corner held. A MAJOR 2: some bodies panic at three (a cap, the round, an end).
C7 In-band leans. A NOTE 1: 0.3-0.9 of the band over t mostly gives steps. B n4: 11 faces at 1e-9, read as the flat end.

TIME (UTC)
Start 2026-12-25 04:18:26, end 2026-12-25 04:19:47
