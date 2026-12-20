REVIEW — PR 9639 embed/docbox-pair-chart @ 381e0ee0fb (FULL: claims + style lane). Probe branch: embed/docbox-pair-chart-review-7c499d (5b67d04f56).

VERDICT: APPROVE-WITH-FIXES. The f64/Interval paths are unchanged, and on one bracket the pair reading held every member I sampled. Two things to fix before merge: one claim is false (pair_vertices is never written), and door_bracket drops the moved-bracket guard that the read door keeps. No crossing family reached the embedding question, so claim 4 is unproven either way.

## MAJOR
M1. door_bracket is not an enclosure after a bracket moves within a session. DEMONSTRATED (a geom-core probe). Contract/API.
  sym::read::bracket meets the value's enclosure (made over the old bracket) with the first-order form (read over the new bracket) and returns the meet. read::meet's own doc says such a meet "takes one end from each box", and read_in/settled guard it with reads.moved. bracket has no such guard.
  Probe review_door_bracket_across_a_moved_bracket: x made over [0,1] and moved to [-1,0.5]. door_bracket = (0.0, 0.5), which holds neither the new member -1 nor the old member 1.
  Reachability through clearance::embedded: not shown. editor-core binds a symbol once per scope (a debug_assert in param_over), but no guard ties door_bracket to that. This is the unguarded-reader-beside-a-guarded-one shape.

## MINOR
m1. Claim falsified: Boundary::pair_vertices is never populated. Code + doc/claim.
  `grep pair_vertices crates` finds only the field, the convex arm's read (injective.rs:8747) and a test assert. boundary_of never writes it, and no commit on the branch ever did. So the convex-face-held-whole arm is unchanged from main.
  The PR body ("Boundary::pair_vertices: each vertex's chart coordinates, read the same way") and the docbox row's "The slab's half, built" ("and each plane face's vertices' chart coordinates") both claim a site that does not exist.
  The author's "no row reaches pair_vertices" is true for a stronger reason: no code fills it. The M-pair_vertices mutant is vacuous.
m2. A miss in `met` (injective.rs:640) falls back silently. Code.
  Interval::meet_readings (interval.rs:976) is the kernel's rule for two readings of one real: "A disjoint meet is a kernel defect, loud" (debug_assert, NaI in release).
  `met` is a third spelling of the meet (beside read::meet and meet_readings). On a miss it returns the lifted value with no signal, and on a hit it rebuilds with from_bounds, dropping the weaker decoration that meet_readings keeps.
  Here both readings are of one real over one box, so a miss means a defect, or the M1 case. Per refusal-text-is-not-cause and fail-loud, the miss should be loud.
m3. Test gap: end to end, the meet and the pair reading's soundness are unpinned. DEMONSTRATED by mutants (below).
  MA (pair alone, no meet) is green everywhere. ME (the pair reading shrunk to half its width, an unsound enclosure) leaves the sweep slab row and the cell row green. Only the hold-members row catches it.
  M2 (u/v swapped) leaves the sweep row and the cell row green.
  The sweep row is a liveness pin only: no must-refuse row runs with the pair reading in.
m4. Claim 4: could not tell. I found no family with a touching or crossing member that reaches embedded at Sym<Interval>. Every one was refused upstream:
  - a U-slot whose arm vertex moves past the other arm: profile validate, Escalated ChordSide, for every family including the clear "within the band" one; the control was refused RunCuts;
  - a slab whose depth touches 0, is inverted by 3ε, is inverted across the box, or is 3ε thin: extrude, ExtrusionEscalated, in 3 poses (xy, yz, xy_at an offset origin) × loop order forward/reversed;
  - the PR's own `tilted` brick, cap touching or crossing the floor at a moving corner: the fixture's strut mint panics (SessionBoxUncovered), and tier 3 refuses even the control [0.5,0.9] with ScaffoldAtRest. So the PR's topo rows never ask `embedded` on that fixture.
  Control slab [0.9,1.1]: Embedded in all 6 pose/orientation combinations. No Embedded on any crossing family, but none was asked.

## NOTE
n1. Claim 1 held on one bracket, DEMONSTRATED. 401² dense members per shape; every member lay inside the door bracket:
  - x·y − x;
  - x·y + x² − 3xy over ±0.5;
  - a rotation of a moving point, θ over ±0.5;
  - (x+1)/(y+2) − x/2;
  - sqrt(x²+y²+1) − x;
  - x² at a fold;
  - a chart-coordinate shape (p−o)·u with p, o and u all moving.
  Worst slack ≥ 0. The bracket is narrower than the value where correlation exists (e.g. the division: width 0.67 against 1.30). An uncertified value (a Trv sqrt) gets None, as designed.
  The remainder is outward-rounded (make/lin/radius run in Interval), and the products carry a cross term radius·radius. The door opens only with read_door and a parameter of real width; closed, it returns None.
n2. Claim 2: the meet is never taken between different quantities on the default paths. pair_chart[0]/[1] are the carrier at the edge's own span t0/t1, and plane_chart evaluates the lifted carrier at the same span. Reversal is applied after (u.plus). Posed (sphere) boundaries clear pair_chart.
  unsure: windows_at with a motion pairs a moved surface with the stored boundary (clearance.rs:5665, piece_of:4158). If present_plane is ever reached there, plane_chart would meet a stored-frame pair reading with a moved-frame lifted image. That is pre-existing for the lifted image, and I did not find whether the arm is reachable there.
n3. Claim 3 held by inspection. Each end enclosure holds every member's end, so the segment holds every member's edge. chord_on's `place` mixes lifted points with the pair-narrowed p: sound (each operand is an enclosure of its own real), just asymmetric.
n4. Claim 5 held. By inspection, every moved site computes main's operations in main's order when pair is None (segment, strip_rect, wall_paths, chart_line, straight), and at f64/Interval door_bracket is the trait default None.
  Fast sets (gate env, geom-core+topo+sweep), run at head (the mutant build, env unset) and at base:
  - common tests: the same failure list. The one head red, tilted_cap_rows::an_unanswered_side_reading…, is red at base too;
  - base's second red, review_a_box_answering…, was not run at head: my head filter `not test(review_)` dropped 815 real tests. A coverage hole in my differential.
n5. Claim 8: the sweep row alone in the gate profile takes 0.276 s (author: 0.97 s; it is over the 0.25 s bar, so the slow set is right).
  Per edge the cost is fixed and small: 2 carrier evals, 4 dots and 4 door reads, with the door walk memoized per leaf. pair_chart also does the eval and dots at f64/Interval, only to discard them.
  Fast-set times: head runs 14% slower across the board, the same in geom-core rows the PR does not touch, so I read it as noise. Only 2 rows are >1.5× and >0.1 s slower (sector_shape rungs +0.14 s; band_concave_bar +0.13 s); neither touches the changed code.
n6. Claim 7, architecture.
  door_bracket has to be on the trait for generic T to reach Sym, so the seam is legitimate. But it defaults to None, while LaneBox one module over says "Every Real declares it and none defaults it, so a new scalar does not compile until it says which side it is on". A future scalar can skip the door silently.
  With 9104's bracket_read, the trait gets two (with certified_bracket, three) readings of one question, a moving value's ends. E12 says "any bracket taken of the value" goes through the one door. These should be one read, and that is filed only as prose on BOXFINISH's lift row.
n7. Claim 9, filings.
  - P1 round hole: says what was measured; the band follows its parent.
  - P2 along: interval propagation is P2 by the README.
  - Docbox row: overclaims vertices (m1).
  - P2's deferral reason ("holds f64 bit for bit") is the reason output-stability-as-justification rules out.
  - chord_on's `place` and the Harmonic map are disclosed as not moved, but no row is filed for them.

Mutants (env REVIEW_MUTANT on the probe branch; rows: pair_chart_rows ×3 + the sweep slab row):
- M0 door off (pair_chart → None): hold-members RED, cell RED, sweep RED (4.25 s), f64/Interval green.
- M1 origin dropped: hold-members RED, cell RED, sweep RED.
- M2 u↔v in pair_chart: hold-members RED only; cell and sweep green.
- MA meet → pair alone: all green (survives).
- MB meet → lifted alone (= "fallback always" = M0's semantics): hold-members RED, cell RED, sweep RED.
- ME pair reading shrunk to half width (unsound): hold-members RED only; cell and sweep green; my slab crossing probe green (no family reaches `embedded`).
- pair_vertices → edge's end: vacuous (the field is never filled, m1).

## Style
- injective.rs:718 / clearance.rs:6081-6230: pair_vertices is a field with a doc ("computed in the body's scalar and read through the door") and a reader, and no writer. A dead field that reads as live. sure.
- injective.rs:8744-8749: the convex arm keeps its own `chart` closure, (p−origin)·u met with the pair reading. That is a second copy of plane_chart's spelling in the PR that names plane_chart "the one spelling". clearance.rs:6266 pair_chart is a third (in T). The fix makes a fresh instance of the duplication it closes. sure.
- injective.rs:640 `met`: a third meet beside read::meet and Interval::meet_readings, differing on a miss (silent against loud) and on decoration. Look at the other local meets for the same drift (geom-brep spline_face.rs:231, ruling.rs:286). sure.
- real.rs:2483: door_bracket defaults to None against the LaneBox no-default convention (read.rs:84). sure.
- read.rs:237 bracket: drops the moved-bracket guard that read_in/settled carry (M1). It is one more reader beside a guarded one; look at every other caller of meet() outside read_in. sure.
- pair_chart_rows.rs:175-200: the doc says "so present_plane reads exactly what it read before", but the row asserts only the inputs, and `pair_vertices.is_empty()` is vacuous (empty at every scalar). likely.
- pair_chart_rows.rs:83-87: "the pair reading is met with the value's" can fail only if `met` breaks; MA shows the meet's purpose is untested. likely.
- pair_chart_rows.rs:143: the straddle assertion gets easier as the enclosure degrades (Q3). It survives ME, so the row cannot go red on an unsound narrowing. sure.
- the sweep row (a_slab_over_a_box_is_embedded.rs:72): liveness only; survives M2 and ME. sure.
- injective.rs (~118 `pair_chart: Default::default()` + 128 `pair_vertices:` literals, spelled both `Default::default()` and `BTreeMap::new()`): the default ("no pair reading") is honest for synthetic f64/Interval rows. The churn says Rim/Boundary want a test constructor. A row that builds a Sym boundary by hand would need one, and none does. likely.
- work/embed/present-planes-along-span-reads-a-moving-end-twice.md: deferral on bit-for-bit grounds (output-stability memory). sure.
- clearance.rs:6262 / pair_chart_rows.rs:21: the `bounds: quadrature — M5 PR 11` reason is reused for a door read that has nothing to do with quadrature. The rows' `ends_of` re-lifts the frame with Interval::from_certified, and I did not check that this is certified_lift's lift. unsure.
- clearance.rs:6266: pair_chart computes evals and dots at every scalar, then discards them at f64/Interval. Small waste. likely.
- PR body / BOXFINISH section: "the two should be one read" is prose only, with no unit scheduled. likely.
Questions exercised: Q1 (grepped the meets and the chart spellings), Q2, Q3 (by mutants), Q4 (read.rs's moved guard), Q5 (the pair_vertices doc), Q6 (P2, chord_on, Harmonic), Q7. Q8 not done: injective.rs is ~70k lines, and I read only the touched hunks plus present_plane's convex arm, chart_line, strip_rect, wall_paths, straight, chord_on and the posed boundary.

## Spec deviations
Reported by the author: along's formula not moved (P2); chord_on, Harmonic and the sphere/cone/torus readers not moved; no mutant reaches pair_vertices.
Not reported: pair_vertices never populated (m1); door_bracket without the moved-bracket guard (M1); a miss falls back silently, unlike meet_readings (m2).

## Rubric
- Idiom/structure 3: the seam is sound, but there is a dead field and three spellings of the chart formula in a PR that claims one.
- Test quality 2: the member row is good; the end-to-end row is liveness only; MA/ME/M2 survive the end-to-end rows; one row is vacuous.
- Doc/comment honesty 3: the docs state the two-enclosure argument at each site, but the pair_vertices claims are false in the PR body, the field doc and the docbox row.

## Executed vs read
Executed:
- head gate-profile build;
- the geom-core door_bracket probe (7 shapes + the moved bracket);
- pair_chart_rows ×3;
- the sweep slab row (timed);
- 3 crossing-probe designs (U-slot, inverted slab × 3 poses × 2 orientations, tilted brick);
- 6 runtime mutants over the 4 rows;
- fast sets geom-core+topo+sweep at head and at base, compared (junit).
Read only: the PR body (no comments), the 4 row files, E12, the fork-log row for PR 8421, read.rs in full, and the touched injective/clearance hunks. Not read: PR 9104's diff, editor-core's gate rows, docs/DESIGN.md [topology.tiers] beyond a skim.
Wall clock: about 1 h 40 m (08:37 to 10:15 UTC).
