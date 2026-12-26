CODING OF REPORTS A AND B
Sources: A.md and B.md only. dem = DEMONSTRATED, insp = BY-INSPECTION, as the report says
(where a report gives no label, taken from what it describes; marked *).
"style" = a finding raised only in a Style section. Style items that restate a numbered finding are merged into it.
"unrated" = raised only in a claim, test-quality, table or "what ran" paragraph, with no severity.

BILATERAL
#  | id in A | id in B | finding | class | sev A / sev B | demonstrated A / B
1  | MINOR 2 (its cause), claim 3 | MAJOR 2, claims 3, 10 | cuts::displaced counts meetings with the whole infinite wall surface, so a seam that nothing touches comes off for nothing (A: seen as changed names; B: seen as read-back bodies that main shells and the head refuses) | code | MINOR / MAJOR | dem (cause likely) / dem   [JUDGEMENT J1]
2  | MINOR 2 (its effect), claims 3, 7 | MAJOR 3, claim 7 | edges that did not change come back as PartOf, so names change on a cavity that main names Inner; "keeps every name" is false (B adds: Trace::edges matches arcs by their face pair) | code | MINOR / MAJOR | dem / dem (loss of a saved reference: insp)   [JUDGEMENT J1, J2]
3  | "Test quality" (mutants 6, 23, 24, and 8, 9; origins held only to live keys), claim 12 | MINOR 6, claim 12 | the rows do not hold the correspondence record: faces beside a cut swapped, starts flipped, sketch record dropped or not moved, corners swapped, all green | test-gap | unrated / MINOR | dem / dem   [JUDGEMENT J3]
4  | NOTE 1, first part | NOTE 7 | near the graze, the refusal says "touches ... without crossing it" of a cut that crosses | contract-API | NOTE / NOTE | dem / dem
5  | NOTE 1, second part | NOTE 8 | near two seams passing, the refusal is a raw low-level one (A: "rung-3 ... radius ladder is empty"; B: Op { DescriptionUncertified }) | contract-API | NOTE / NOTE | dem / dem   [JUDGEMENT J4]
6  | NOTE 2 | "What ran", CI | kernel job red on the slow-test bar (0.260 s row), and the three cited probe runs give no result for this head | doc | NOTE / unrated | insp* / insp*
7  | style Q3, first part | style Q3, second part (+note under the claim 12 table) | the random row redraws on any Indeterminate above eps 1e-7, so it hides a false refusal | test-gap | style / style | insp* / insp*
8  | style Q3, last part | style Q3, first part (+MAJOR 1 last line, rubric) | the random row's family is too narrow (A: one hole only; B: two-arc rods only, and no committed row has a wall of three faces with two cuts off) | test-gap | style / style | insp* / insp*   [JUDGEMENT J5]
9  | style Q1, wedge part | style Q1 in_wedge | leaving, wedge, in_wedge in cuts.rs read again what topo already reads (A names tied_vertex and census; B names validate's wedge_holds_named) | code | style / style | insp* / insp*   [JUDGEMENT J6]
10 | style Q7, first | style Q7 Unread | CutTrouble::Unread(&'static str) tells unlike causes apart by prose only | contract-API | style / style | insp* / insp*
11 | style Q5 | style Q7 join | join takes eight parameters, some tuples, under an allow(too_many_arguments) | code | style / style | insp* / insp*

UNILATERAL A
12 | MAJOR 1 (+style Q2, claims 3, 4, 6, 7) | - | LineTrace.laid is in face-key order and ended in line order, and Trace::vertices pairs them by position: a cavity corner is said to be the one across the body, 19 mm off, in silence; also on a body main shells | code | MAJOR | dem (effect on names: insp)   [JUDGEMENT J2, J3]
13 | MINOR 1 (+style Q7 second, claim 4) | - | corners orders splits of unrelated edges by one parameter, so two equal parallel holes refuse as undecided | code | MINOR | dem   [JUDGEMENT J7]
14 | MINOR 3, claim 9 | - | the Unread sentence says "no way through yet" where a thinner wall or a turned seam works; the read-back class that refuses is wider than the PR lists | contract-API (list part: doc) | MINOR | dem   [JUDGEMENT J8]
15 | MINOR 4 | - | the tracker row for the lost loop is wrong at this head (0.5 and 1.5 mm shell; at 2.5 mm the refusal is not right) | doc | MINOR | dem   [JUDGEMENT J9]
16 | NOTE 3 | - | opened crosses and collars refuse in a few poses, as on main | code | NOTE | dem*
17 | "Test quality", last list (mutants 12, 18, 19, 21) | - | further surviving mutants with no wrong result seen | test-gap | unrated, counted as NOTE | dem   [JUDGEMENT J10]
18 | style Q1, the rest | - | edge_faces repeats wedge_reach.rs, goes_round runs parallel to shell.rs | code | style | insp*   [JUDGEMENT J6]

UNILATERAL B
19 | - | MAJOR 1 (+style Q7 first, claims 3, 4, 9, 10) | topo::shell panics where two lines of one wall come off nested: the outer lay uses a face key that the inner lay killed and minted anew; also on a body main shells | code | MAJOR | dem
20 | - | MINOR 4 (+deviations) | OtherFaces is reached by several bodies though the PR and tracker say none is known, and its sentence replaces a better one of main's | contract-API (claim part: doc) | MINOR | dem (that the advice fails: insp)   [JUDGEMENT J8]
21 | - | MINOR 5 | a four-arc rod with a slanted hole refuses MovedCornersPass { Seam } though the inset builds; unlisted, against "wherever its seams are" | code | MINOR | dem   [JUDGEMENT J9]
22 | - | NOTE 9 | within 0.5 eps of passing, two corners become one and the record names one and drops the other; VertexOrigin has no merged form | contract-API | NOTE | dem
23 | - | NOTE 10 | landings fills a two-edge refusal with the same edge twice | code | NOTE | insp
24 | - | NOTE 11 | MovedCells::state gives Divided with one piece; lineage gives Held for a cell that a join took in | contract-API | NOTE | insp
25 | - | claim 12 table, faults 14, 15, 20 | further surviving faults: undecided side counted as unchanged, moved_edges_apart not asked, "alone" ignored | test-gap | unrated, counted as NOTE | dem   [JUDGEMENT J10]
26 | - | style Q5 | ledger F98 licenses an unrecorded search on a premise that does not hold | doc | style | insp*   [JUDGEMENT J11]
27 | - | style Q4 | shell.rs docs still speak of "two columns are equal" | doc | style | insp*
28 | - | style Q1 on_one_line | same name as a private function in boolean/join.rs, under another predicate | code | style | insp*
29 | - | style Q2 | the module page does not say that lines come off nested | doc | style | insp*

COUNTS (29 distinct)
Bilateral: 11
Unilateral A: 7 = MAJOR 1, MINOR 3, NOTE 2 (one of them unrated), style 1
Unilateral B: 11 = MAJOR 1, MINOR 2, NOTE 4 (one of them unrated), style 4
Tally candidates: A 1, B 1

TALLY CANDIDATES
#12 (A MAJOR 1): IN. Unilateral, MAJOR, code; wrong corners of 19 to 20 mm measured on several bodies, and right ones once laid is sorted. B does not report it: B's claim 6 says the records held, and B says its probe does not read a reversed vertex map. Rests on J2 and J3.
#19 (B MAJOR 1): IN, firm. Unilateral, MAJOR, code; panic reproduced on native, read-back and document bodies. A reports no panic.
Unilateral MAJORs that are out: none.
MAJORs that are out because bilateral: B MAJOR 2 (#1) and B MAJOR 3 (#2), both against A MINOR 2. B MAJOR 2 is out on J1.

JUDGEMENT CALLS
J1 (#1, #2) decides a candidate. A MINOR 2 names the same cause as B MAJOR 2 (displaced counts the whole cylinder), so B MAJOR 2 is coded bilateral on the one defect, though A saw only changed names and says that no body main shells refuses now. If the caller takes the read-back refusal as a finding of its own, it is unilateral B, MAJOR, code, dem, and B has 2 candidates. A's one finding is set against two of B's, because B gives the names a second cause (Trace::edges); merged, there would be 10 bilateral and 28 distinct, with no candidate changed.
J2 (#2, #12) decides a candidate. A MAJOR 1 (corners, paired by position in Trace::vertices) and B MAJOR 3 (edges, matched by face pair in Trace::edges) are kept apart: other function, other wrong result, other cure. If the caller reads both as one weak matching in Trace, #12 is bilateral and A has no candidate.
J3 (#3, #12) decides a candidate. B MINOR 6 says that a reversed vertex map passes every row and that a corner "could" take another's name; that is a test gap and not a sighting of A MAJOR 1. If read as a sighting, #12 is bilateral.
J4 (#5): joined on the pose (two seams just passing) and the kind of fault (a raw refusal); the reports quote different texts, so they may be two refusals. Unjoined: one NOTE more on each side.
J5 (#8): joined as one narrow family of draws, though each report misses a different body in it. Unjoined: one style more on each side.
J6 (#9, #18): the wedge reading is shared though the reports name different originals; A's edge_faces and goes_round are left apart.
J7 (#13): B MAJOR 2 also quotes an "undecided" landing, on two equal branches, which could be A MINOR 1's ordering. Not joined, since B sees the refusal with a smaller hole in place of one branch and gives another cause. No candidate changes.
J8 (#14, #20): both say that the head's sentence is worse than main's, but of different refusals (Unread, OtherFaces) and bodies, so they are kept apart. No candidate changes.
J9 (#15, #21): A's 2.5 mm body and B's slanted hole are both passing seams that the unit does not reach, but A's errs in the edge plan before passed is asked and B's refuses MovedCornersPass. Kept apart; A's is classed doc because the finding is the tracker row.
J10 (#17, #25): A does not say what mutants 12 and 18 do, so any overlap with B's three cannot be told. Kept apart; both unrated.
J11 (#26): kept apart from #1, #2 and #19, which break its premise, because the ledger's licence is a separate text to mend. Merged, B has one style fewer.
Not coded as findings: limits that a report states of its own run, and B claim 8's later cuts that refuse JoinCarrierUnsupported, which B reports also on bodies with no recut and does not raise.

CONTRADICTIONS
C1 Bodies that main shells. A claim 10: none refuses now, 182 random bodies. B claim 10: MAJOR 1 (mixA) and MAJOR 2 fail. B's own seeded survey found none either; its cases are made by hand.
C2 The record. A claims 6, 7: fell, corners 19 mm off. B claim 6: held; claim 7: in documents no surviving name moves to another edge or corner. B's stated check is of each row's edge, and its documents are a rod or a tee.
C3 Every line taken off. A claim 3: geometry and counts held on all 14 bodies. B claim 3: 4 of 10 seeded bodies panic. Different bodies.
C4 The same fault against the rows. A: not caught (mutant 19). B: 2 red in the sweep, 1 in the read-back rows (fault 4). A ran six rows, B nearly all.
Weaker:
C5 A MINOR 3 says that OtherFaces still names a way out. B MINOR 4 says that its advice does not help on one body.
C6 The three cited probe runs. A: cancelled. B: pending at 15:53. Perhaps only the hour.

TIME (UTC)
Start 2026-12-26 16:59:45, end 2026-12-26 17:01:14
