Review report, PR 10028

**Verdict: APPROVE-WITH-FIXES.** Head 4df73ac156, base `embedgate/gate`. No wrong certificate found on the beside-arc path. One few-ε gap at a vertex shared alone, plus test and doc gaps.

How I tested: a local, unpushed build with (a) probe rows in `lens_reading_rows`, (b) env-switched mutants, (c) a three-way differential in `present` (horn off / horn on without slide / all on) logging any cell whose presentation differs. Line numbers are the head's `crates/topo/src/injective.rs` unless named.

## Claims

1. **Beside a shared arc: held** (run). 30 curvature pairs in ±{1,2,4} × loop sense × tie ±/none × either arc shared, at ε 1e-9 and 1e-6: 0 reads where the face is not between the arcs, 0 reads against the tie, all 60 true horns read. A tie of another pair or vertex: not read. Arcs 4 rad long read only in the small cell; a full small circle inside the cell is refused either way.
2. **At a vertex alone: held, but for MINOR 1.** With a truthful tie, 0 complements read (30 horns read); the complement is read only under a lying tie (30/30), which is the design.
3. **Held** (run). The verdict turns at exactly 1.0 ε: 0.999 ε read, 1.0 ε and up refused, both curvatures, either arc shared, ε 1e-9 and 1e-6. The written rule is the depth concession (`bends_onto_face`, module docs :220).
4. **Held** (run). The row goes red with the slide unread and with slide read together with offset. The differential logged a slide refusal only in the slide's own row, across topo's fast set and the sweep module.
5. **Held** (run). Topo `--profile ci` (5,777 tests) and the sweep module (10): 0 presentations changed where one existed before; newly read cells only in this PR's rows (93) and the module (552).
6. **Every mutant in the body's table is red on this head** (run). Mine: tie flipped, bend unread, rate unread, traversal ignored, plane-only, axes off the ray — all red. Survivors are MINOR 2–4.
7. **Confirmed** (run, sweep module, slow set): default ε off 9 red (the 8 plus the new row), on 1 red (`a_seam_in_a_running_walls_strip_…`); 1e-6 10/10; 1e-12 1 red, the same. So 7 / 8 / 7.
8. See MINOR 5, NOTE 6.

Topo fast set at 1e-9: 11 reds, all in `reds.tsv`. Horn rows green at 1e-6 and 1e-12.

## Findings

**MINOR 1 — `horn_axes` (17617) concedes a dip past ε with no depth decision.** likely; run on a fixture, tie realism by inspection. Tier 3 keeps a tie where the sine at the shorter extent is undecided (up to 10 ε) and decides the parting on curvature alone (`tied_vertex.rs:116`, `:345`). Arcs of curvature 1 and 1+2.2e-8, the second leaning 1e-8 to the wrong side, cross again 0.9 rad on, 2.2–2.4 ε deep: read as a horn and certified apart from a coplanar sector behind the vertex. `horn_beside` refuses the same arcs. The dip is bounded near 2.5 ε because both of tier 3's bands are levered at one arm, so it is never a wholesale complement; that bound is written nowhere and no row covers a dip on this path. Not shown through tier 3 on a body.

**MINOR 2 — the body row guards nothing of this PR.** sure; run. `tier3_tests.rs:2189` stays green with the tie ignored, the bend unread, the rate unread and the tie flipped. Its 1e-2 lean is decided at first order, and the tracker row itself says the tangent prism certified before. The tracker lists it as the body-level guard.

**MINOR 3 — the slide of one curve alone is unguarded.** sure; run. Checking only the first curve, or only the second, leaves every row green (17546): the row slides both arcs together.

**MINOR 4 — the cross-again row (75015) has no point between 0.1 ε and 3 ε.** sure; run. A gate loosened to 2 ε passes it.

**MINOR 5 — stale docs.** sure; inspection.
- `curves_corner` (17311) still says an undecided lean is read by no quadrant.
- `present_curves_corner` (17494) gives only the leaned axes and says the sector is decided on the tangents; the horn path does neither.
- Module docs :220 say the depth is conceded "at a straight-angle corner".
- `docs/predicate-dimension-audit.md:835` and `:842` don't name `slides_within`, `horn_beside` or `horn_axes` (unsure it must).

**NOTE 6 — tracker against body.** sure. The closed row says topo's fast set has 12 reds; the body says 2. The horn-tip row gives 12 + 12 pairs for `a_trace_…`; the body gives three plane pairs. The diff also files `a-thin-strips-far-edge-…` (P1), which the body does not mention.

**NOTE 7 — good horns refused beside an arc.** run; unsure it matters. Curvatures within 1e-4 of each other are refused in the fixture's cell (read at 1e-2), and so is a real corner of 1e-4 rad. A smaller cell may read them; not stated.

**NOTE 8.** The slide is read in `present_curves_corner` only; a line-and-curve corner (`present_vertex_corner`) is left to PR 10100, as the body says.

## Style

- **Most important, Q1, likely.** Tier 3 already keeps horn or complement (`rest_facts.rs:178`, `Horn { end, across }`), and `turn_about` (`tied_vertex.rs:420`) calls itself "the one reading of a tie's side … for a reader of a kept tie". `horn_axes` and `horn_beside` each re-derive it from parting × traversal.
- Q1, unsure. Two horn readers concede differently: `lens_leaves` at the tie's arm, the new one at a depth within ε.
- Q1, sure. The traversal-to-side lines are written twice (17526–17531, 17631–17636).
- Q7, sure. `horn_axes` runs twice per corner and eagerly at corners at an angle (17371, 17551); `.map(drop)?`; its second chart is taken and ignored.
- Q2, unsure. `leaves_curve`'s doc is about 90 lines; its "Defence, not load-bearing … dropping both leaves every row green" was not re-checked with a horn.
- Q3: MINOR 2–4. Q4/Q5: MINOR 5.
- Q6, sure. The cylinder gap and the short-arc exit are filed. "Fast set never reaches it" is a measurement with no guard.

## Ratings

- **Idiom and structure: 3.** Small, local changes; a third derivation of a tie's side.
- **Test quality: 3.** Unit rows catch every listed mutant; the body row and two slide mutants do not bite.
- **Honesty of docs and comments: 4.** The body says what was not run and its numbers reproduce; four doc sites lag.

Questions exercised: Q1–Q8.

## Not checked

- Clippy and `scripts/gates`.
- The slow set beyond the one module; the four `rim_star_nodes` stops.
- The sweep census reds on and off, and `near_tangent_pierce_poses`.
- MINOR 1 on a body through tier 3.
- A cylinder's horn beyond its row and mutants.
- A face passing the vertex more than once.
- What the cross-again row expected before the gate moved (no log read).

