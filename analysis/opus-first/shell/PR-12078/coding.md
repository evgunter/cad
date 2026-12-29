CODING OF REPORTS A AND B, PR 12078

Severity "Style" = raised only in a Style section. "exec" = demonstrated by execution, "insp" = by inspection.
"(unstated)" = found in claims or deviations with no severity; counted as NOTE.

BILATERAL
# | id in A | id in B | finding | class | sev A / B | shown A / B
1 | M3, claim 5 | M1, claim 5 | replace_face_offset and offset_charts_together now return Ok with a body whose cone tip lies inside its face; finish then refuses ChartSingularityNotAVertex; the base refused typed; no row, not disclosed | contract-API | MINOR / MAJOR | exec / exec
2 | M1, Style Q5 (nut) | m1 third bullet | axial corner solve has no arm for a line profile beside ONE parallel plane; shell/axial refuse sound bodies the general door builds (A: nut not aligned to the seam; B: countersunk hole cut by a flat) | code | MINOR / MINOR | exec / exec
3 | M4, claim 12, Style Q3 (reflex wedge) | m3, claims 6 and 12, Style 4 | gate changes are guarded at default eps only by a row pinning a refusal the PR calls false; bodies that need the change exist, unused | test-gap | MINOR / MINOR | exec / exec
4 | M5, claim 7, Style Q1 | n3, claim 7 | ArcPiece::split re-reads a per-knot-span speed at every halving; the held per-span values give the same result | code (cost) | MINOR / NOTE | exec / insp
5 | M7, claim 9 | m1, claim 9 | "What still refuses" is incomplete (A: BranchesPart, MovedEdgeOffRegion, tangent at the old edge; B: ReanchorPastCarrierEnd, ApexWindow at the general door) | claim | MINOR / MINOR | exec / exec
6 | N1, claim 12 | m2, claim 12 | at_its_apex's cone-axis against frame-axis sign factor is untested; removing it leaves the author's rows green | test-gap | NOTE / MINOR | exec / exec
7 | claim 11 (also M6) | n2, claim 11 | some cone bodies the kernel builds and exports do not read back from STEP; not from this diff | code | NOTE (unstated) / NOTE | exec / exec
8 | Style Q3 (germ_cone_doors:450) | Style 5 | a_cap_through_the_apex_moved_off_it... asserts only "not EdgeSection", so any other refusal passes (A adds: "untouched" is checked weakly) | test-gap | Style / Style | insp / insp
9 | Deviations | n4 first half | known main red a_cap_moved_off_a_frustum_wedge_apex... confirmed at head | process | NOTE (unstated) / NOTE | exec / exec
10 | N3 | n5 | the new or kept tracker rows' P2 rank reads right (no defect; A would raise M2's row) | process | NOTE / NOTE | insp / insp

UNILATERAL A
# | id in A | id in B | finding | class | sev A / B | shown A / B
11 | M2, claim 9 | - | reflex wedges of slimmer whole cones still refuse with the false OffsetsCross, which the PR says is gone; the row understates it | code | MINOR / - | exec / -
12 | M6, claim 13, Style Q4 | - | section_near now returns an arc for STEP import: a dead OpenConic arm, stale comment and stale doc, not disclosed | doc | MINOR / - | insp (route), exec (no outcome change) / -
13 | N2 | - | doors-that-read-the-plane-cone-section... stays dispatched at P1 though its last door is done | process | NOTE / - | insp / -
14 | N4, claim 11 | - | some moves build natively and refuse after a STEP round trip (axial door picks by the old edge's middle) | code | NOTE / - | exec / -
15 | N5 | - | doors do not test whether the moved face meets a face its edge never touched; A calls it the door's meaning | contract-API | NOTE / - | exec / -
16 | claim 6 | - | the gate's speed is a rounded f64 value, not a proven bound (as before) | code | NOTE (unstated) / - | insp / -
17 | Style Q7 | - | pair_section `silent` names the components kept, and reads backwards as a filter | code (naming) | Style / - | insp / -
18 | Style Q5 (at_its_apex) | - | the name reads as a yes/no question; the function returns a side | code (naming) | Style / - | insp / -

UNILATERAL B
# | id in A | id in B | finding | class | sev A / B | shown A / B
19 | - | m1 first bullet, n5, claim 9 | the reanchor-does-not-extend... row (P3) does not know every open-conic edge is now such a carrier, so its rank is out of date; the refusal does not say the carrier is a conic's arc | process | - / MINOR | - / exec (refusal), insp (row)
20 | - | m4 first half, claim 12 | change 5 (pair_section filter) is pinned by no row that B ran | test-gap | - / MINOR | - / exec
21 | - | m4 second half, claim 13, Style 7 | change 5 moves a Boolean refusal from GermSectionOpenConic to GermSectionUnbuilt, undisclosed; join.rs doc now wrong; no input found that reaches it | contract-API | - / MINOR | - / insp
22 | - | n1, Style 3 | removing at_its_apex's apex read changes no row, while the comment argues it cannot be unified with the nappe | doc | - / NOTE | - / exec
23 | - | n4 second half | at eps 1.37e-12 two near-parabola splits refuse KernelLimit, before this diff's code | code | - / NOTE | - / exec
24 | - | Style 1, Rubric | four doors each mint a plane-cone arc with their own seed and error words | code | - / Style | - / insp
25 | - | Style 2 | hand-spelt volume tolerance beside volume_slack; duplicated fixtures | code (test code) | - / Style | - / insp
26 | - | Style 6 | volume rows accept any volume_pad; no ceiling | test-gap | - / Style | - / insp
27 | - | Style 8 | `marched` / Made::Marched now also mean an open conic's arc | code (naming) | - / Style | - / insp
28 | - | Style 9 | cost table and ARC_SPLIT_BUDGET margin rest on one measurement; nothing goes red if the margin is eaten | test-gap | - / Style | - / insp
29 | - | Style 10 | the author's breaks were run before changes 6 and 7, and no re-run is scheduled | process | - / Style | - / insp
30 | - | Style 11 | continuing_at's nested Result/Option would read better as three named states | code | - / Style | - / insp
31 | - | Style 12 | the soundness of `wide` rests on a comment and on walls_cross, not on one shared place | code | - / Style | - / insp
32 | - | Style 13 | comment over the single-profile shapes is overgrown and names no arm | doc | - / Style | - / insp

TALLY CANDIDATES
None. The only MAJOR in either report is B's M1, and A raises the same defect as M3 (MINOR), so it is bilateral.

JUDGEMENT CALLS
a. #1: one defect or two (the per-chart door and the together door)? One: both reports join them under one id, with the same symptom and cause (tip inside the face, unchecked). Split, both halves are still bilateral.
b. #1 severity: A says MINOR because finish catches it, B says MAJOR on the same facts. Coded as a divergence. Class could be code; no effect on the tally.
c. #2: A frames it as an over-claim about the nut, B as an unlisted refusal on another body. Merged because both quote the same refusal at the same corner configuration. Class could be claim. Read as two, each is unilateral MINOR.
d. #5: could be coded kind by kind, as the two lists share no kind outside #2. Merged because the defect both state is the incomplete list. By kind, #5 becomes three unilateral A and two unilateral B, all MINOR.
e. #19 kept apart from #5: the out-of-date tracker row is a separate thing to fix. It could be folded into #5.
f. #3: B also tries breaks that make the cut unsound and notes that no body reaches the gate with a crossing only it would catch. Folded in as the same gap (gate has one weak row). It could stand as a unilateral B MINOR test-gap.
g. #4: B states the redundancy in a NOTE and saw no cost over whole shells; A measured a saving. Same mechanism, so bilateral.
h. #12: B names the same reader (build.rs:2330) and says it "reads right by inspection". That clears it and does not raise A's finding, so unilateral A. If a mention is enough, it is bilateral with a divergence.
i. #20 and #21: one item in B, split because a missing row and a changed refusal kind have different fixes.
j. #11: class code (a false refusal) or claim (the PR says it is gone). Code chosen; it is MINOR, so not a tally candidate either way.
k. #7, #9, #10 are observations with little or no defect in the change. Kept because both reports state them; dropping them leaves 29 findings, 7 bilateral.
l. Not counted: A's correction to the brief (an offset keeps a plane's tilt), A's praise of the narrower OpenConic (Style Q6), A's aside that a 0.001 degree nut does not build at 1e-6, and each report's list of what it did not run.

SUMMARY
Distinct findings: 32
Bilateral: 10
Unilateral A: 8 (MAJOR 0, MINOR 2, NOTE 4, Style 2)
Unilateral B: 14 (MAJOR 0, MINOR 3, NOTE 2, Style 9)
Tally: A 0, B 0
Severity divergences (A / B): 3: #1 MINOR / MAJOR; #4 MINOR / NOTE; #6 NOTE / MINOR
