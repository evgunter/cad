CODING OF REPORTS A AND B
Severities are A/B. "dem" = demonstrated, "insp" = by inspection, as the report says. "style" = numbered style finding.

BILATERAL
# | A id | B id | finding | class | sev A/B | demonstrated A/B
1 | m1 | MAJOR-1, style 8 | inside_its_reading containment too strict: false refusals of thin-wall/moved bodies; undisclosed | code | MINOR/MAJOR | dem/dem
2 | m2 | NOTE-3 | "offset at a certifying scalar" is a false recourse at Interval | contract-API | MINOR/NOTE | dem/insp
3 | m3 (part), S4 | MINOR-4, mutant para | parts of the pick held by no row (slide bound, tie, against-the-edge filter; B adds turn test, component 0); loose asserts in an_edge_no_one_loop_continues_refuses | test-gap | MINOR/MINOR | dem/dem
4 | m3 (part) | MINOR-5 | place_on_pair foot held by no row; node arm replaceable by the foot | test-gap | MINOR/MINOR | dem/dem
5 | m5 | MINOR-6 | mitre row's text wrong: cause is known, refusal is right | doc | MINOR/MINOR | dem/dem
6 | n1 | MINOR-1 | seam leaving the loop refuses NoRoot, not in the filed row, misleading text | contract-API | NOTE/MINOR | dem/dem
7 | claim 5 | style 3, table | whole-turn arm of read_ends has no row/witness | test-gap | claim/style | dem/dem
8 | S2 | style 1 | slide formula and factor 2 written twice | code | style/style | insp/insp
9 | S6 | style 7 | `marched` inferred although Sectioned::over knows it | code | style/style | insp/insp
10 | S7 | style 4 | derive_edge crowded; rustfmt gave up on `posed` | code | style/style | insp/insp

UNILATERAL A
11 | M1, S3 | - | shell of a cross-drilled rod returns Ok with an edge through the hole; validation passes, tessellate refuses; volume rows blind to it | code | MAJOR | dem
12 | m4 | - (see note) | carried_alike periodic fix unreachable; body's claim false | doc | MINOR | dem
13 | m6 | - | offset-lane row states a false per-chart march cost | doc | MINOR | insp and traced
14 | n2 | - | drilled rod at 25 deg refuses VertexDisagreement, cause unknown | code | NOTE | dem
15 | n3 | - | near-equal radius refuses with a raw certificate reading | contract-API | NOTE | dem (observed; no label in A)
16 | n4 | - | feet_of_span can run the span backwards | code | NOTE | dem at the unit
17 | S1 | - | shell.rs / verbs_shell.rs still say shell marches nothing | doc | style | insp
18 | S5 | - | region_width catch-all beside REGION_WIDTHS | code | style | insp
19 | S8 | - | argmin_decided ending repeated three times | code | style | insp
20 | S9 | - | continuing_at's "crosses the old edge" verdict text | contract-API | style | insp
21 | S10 | - | region_width's comment claim unchecked | doc | style | insp
22 | S11 | - | nextest timings list | doc | style | insp

UNILATERAL B
23 | - | MINOR-2 | ReanchorCollapse recourse ("thinner than the edge is long") false | contract-API | MINOR | dem
24 | - | MINOR-3 | corner of three curved walls refuses, undisclosed/unfiled | contract-API | MINOR | dem
25 | - | NOTE-1 | ladder does not climb on CertificateEscalated | code | NOTE | dem (refusal only)
26 | - | NOTE-2 | two seams ending at one loop vertex part: VertexDisagreement, undisclosed | contract-API | NOTE | dem
27 | - | style 2 | unit row climbs its own copy of the ladder | test-gap | style | insp
28 | - | style 5 | turned_over drops an escalation | code | style | insp
29 | - | style 6 | corner_of_root takes two adjacent bools | code | style | insp

Judgement notes
- 11: S3 folded in (test side of the same defect). 1: B style 8 folded in likewise.
- 12: B claim 5 discusses the same fix (old code gave the same answer; undone is green) but calls it held and never says unreachable or misdescribed. Coded unilateral; bilateral is arguable. No effect on the tally.
- 16 and 23: both end in turned_over's refusal with untrue text, but by different causes. Kept apart. No effect on the tally.

COUNTS
Distinct: 29. Bilateral: 10.
Unilateral A: 12 = 1 MAJOR, 2 MINOR, 3 NOTE, 6 style.
Unilateral B: 7 = 0 MAJOR, 2 MINOR, 2 NOTE, 3 style.

TALLY CANDIDATES
A: 1 (A M1, row 11). B: 0 (its only MAJOR is bilateral, row 1).

CONTRADICTIONS
a. Foot arm of place_on_pair. A: reached and needed; without it intersection/difference of rods laid across each other refuse. B: reached zero times on any body built.
b. Containment check. A: turning it off reds 2 older pose rows. B: "It has no row" (B ran sweep rows only, not the unit rows).
c. Slide bound at 1. A: every row green (not marked as run on the pose rows). B: a unit row goes red.
d. Turn test. A: off reds 6 sweep rows and 1 pose row. B: green in both sets. The mutants may differ (B's is "way by cosine alone").
e. carried_alike. A: fix unreachable, body's claim false. B: claim 5 "held".
f. Order of walls (claim 7). A: held. B: fell at 55 deg, one order refuses. Different poses.
g. Wrong bodies. A: M1 is one. B: "I found no wrong body". Not a direct clash: B lists no drilled rod among its poses.
