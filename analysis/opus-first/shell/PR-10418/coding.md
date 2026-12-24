CODING OF REPORTS A AND B
Sources: A.md and B.md only. dem = DEMONSTRATED, insp = BY-INSPECTION, as the report says
(where a report gives no label, taken from what it describes; marked *).
"style" = a finding raised only in a Style section. Style items that restate a numbered finding are merged into it.

BILATERAL
#  | id in A | id in B | finding | class | sev A / sev B | demonstrated A / B
1  | MAJOR 1 (+style Q5 conic_arc:38, "tube is retired") | n1 (the 1-degree cone part) | arc edges fail the uniqueness-tube certificate (DescriptionUncertified / AnalyticRung3 Tube), so plain cuts refuse; A adds: cause is over-long spans, moved bodies fail tier 3, pcurve-envelope refusals | code | MAJOR / NOTE | dem / dem*   [JUDGEMENT J1]
2  | MINOR 2 | m1 | near the generator the pose snaps to a parabola off the true section (A: JoinDesync results; B: 0.7 eps off, carried as exact) | code | MINOR / MINOR | dem / dem   [JUDGEMENT J2]
3  | MINOR 4 | m4 | STEP written from these bodies is refused on re-import, unreported, with an untrue message | code | MINOR / MINOR | dem / dem
4  | NOTE 8 | m6, S8 | arc.ok() drops the mint's typed reason; an escalation reads as "not built yet" | code | NOTE / MINOR | insp / insp
5  | style Q2+Q7 of_section | n3, S6 | "exact / closed form" inferred from empty fields, not a type | contract-API | style / NOTE | dem* (hand-made spline accepted) / insp*
6  | style Q2 conic_arc:266 | S2 | SpansUnsettled doc and message still speak of halvings and cosh | doc | style / style | insp* / insp*
7  | style Q3 sphere_island_rows:743 | S12 | row continues past the case with nothing asserting the door's answer | test-gap | style / style | dem* (green with ring_in_run flipped) / insp*
8  | style Q3 no row for the pad | m5(b) | region pad has no row; the no-pad mutant survives | test-gap | style / MINOR | dem / dem
9  | style Q6 two-branch desync | S3 | disclosed limits have no tracker row (A: one; B: three) | doc | style / style | insp* / insp*
10 | claim 6 and MAJOR 1 table (unrated) | n1 (rest) | other refusals met, CurvedPierceUnsupported and Coincidence, absent from "What still refuses" | doc | unrated / NOTE | dem* / dem*

UNILATERAL A
11 | MINOR 3 | - | window meter cannot refuse on arc_over's path; module doc says it bounds the drift | doc | MINOR | insp
12 | MINOR 5 | - | step-import served_pair now gets the Span and ends in an "internal" reversal error | code | MINOR | dem
13 | MINOR 6 | - | new split tracker row names a refusal not reached | doc | MINOR | dem
14 | NOTE 7 | - | rehome_rings reads later rings beside moved ones; a defect replaces the honest escalation | code | NOTE | insp (probe did not reproduce)
15 | NOTE 9 | - | at 1e-4 scale one pair of 18 refuses SectionInvariant, kernel-defect wording | code | NOTE | dem
16 | style Q1 | - | ring_in_run duplicates loop_side's vertex walk, already diverged | code | style | insp*
17 | style Q2 conic_arc:635 | - | "a listed one clear of the region is sound" holds only if its arc mints | doc | style | dem* (never_drop)
18 | style Q3 nurbs:2962 | - | stretch-speed row never joins several spans; stays green under that mutant (an older row catches it) | test-gap | style | dem
19 | style Q4 | - | "No curve kind holds either" now misleads | doc | style | insp*
20 | style Q7 carrier_speed:150 | - | periodic splines keep the whole-carrier bound, no reason given | doc | style | insp*

UNILATERAL B
21 | - | M1, S1 | near-axis bodies fail validate_pseudomanifold (tier 3', CensusUnsupported / Exhausted), PR's own fixture included; the row asserts volume only | code (+ test-gap) | MAJOR | dem
22 | - | m2 | hyperbola a hair from the parabola loses digits, 1e3-6e3 ulp | code | MINOR | dem
23 | - | m3, S7 | ring_in_run returns the first decided vertex; disagreement between vertices unnoticed | code | MINOR | dem
24 | - | m5(a) | in-band branch listing has no row; mutant survives | test-gap | MINOR | dem
25 | - | m5(c) | Interval behaviour of the open conics unpinned | test-gap | MINOR | dem
26 | - | n2 | "changes nothing at 1e-9" slightly untrue (1.08e-7) | doc | NOTE | insp*
27 | - | S4 | plane_cone_arc header states the old weights | doc | style | insp*
28 | - | S5 | assert_body_is pad has no ceiling | test-gap | style | insp*
29 | - | S9 | test fixture rebuilds the span rule by hand | test-gap | style | insp*
30 | - | S10 | chord_join invariant text names the wrong absence | doc | style | insp*
31 | - | S11 | CarriedComponent::witness comment says closed form; it is a seeded foot | doc | style | insp*
32 | - | S13 | 15 more slow rows, nothing red when they grow | test-gap | style | insp*
33 | - | S14 | MAX_SPANS ceiling reached by no row | test-gap | style | insp*

COUNTS (33 distinct)
Bilateral: 10
Unilateral A: 10 = MAJOR 0, MINOR 3, NOTE 2, style 5
Unilateral B: 13 = MAJOR 1, MINOR 4, NOTE 1, style 7

TALLY CANDIDATES
#21 (B M1): unilateral, MAJOR, code, demonstrated. B is sure of the behaviour, only "likely" that it is MAJOR, and calls it a validator that cannot read the body, not a proven defect in the body.
No other under this coding.

JUDGEMENT CALLS
J1 (#1) decides whether A has a candidate. B's n1 reports the same certificate refusal on the same arc, for a 1-degree cone only, as a NOTE, with no cause and none of the moved-body or parabola failures. Coded bilateral because the rule counts a mention at any severity. That n1 has A's cause is my inference, not stated by either report. If the caller reads n1 as a separate finding, A MAJOR 1 becomes a second candidate (unilateral, MAJOR, code, demonstrated), and n1's 1-degree part a unilateral B NOTE.
J2 (#2): joined on the snapped parabola, which A calls the "likely" cause. Unjoined, it is one unilateral MINOR each; no candidate changes.

CONTRADICTIONS
C1 Moving a body. A: 4 of 6 rigid moves of a built body (10 deg, tilt 0.9) fail tier 3; B claim 7: transform_rigid then tiers Ok; B claim 1: long spans/simple knots cost nothing measured, "tier 3 reads every edge". Different fixtures, opposite conclusions.
C2 assert_body_is. A claim 8: the pad is bounded (pinned_volume panics when resolution is unmet). B S5: no ceiling on the pad. Direct.
C3 Section-value readers. A MINOR 5: served_pair is an unnamed reader whose refusal degraded. B claim 3: held, no silent reader found (by inspection).
Weaker, inputs differ or are not stated to match:
C4 Residual off the cone. A: worst 3.6e-13 m over its sweep. B m2: 1.4e-12 at scale 1, r = 30, delta 3e-9.
C5 1e-4 scale. A: 14 of 18 build, 4 typed refusals. B claim 6: 0.1 mm clean.
C6 Speed bound outside the knots. A claim 4: 0 violations, stretches "past the start" included. B claim 4: outside the knot range neither bound holds.
C7 Split refusal. A MINOR 6: stops at Reduce(CurvedEdgeUnsupported). B claim 3, by reading: JoinError::OpenConicChord.
Not a contradiction: A's "passes tier 3" and B M1's tier 3' failure are different tiers; A does not report running tier 3'.
