# Review R2: PR 8844, `embedcorner/coincident-tie-to-gate`, at the frozen head `313c60c87b`

**Verdict: APPROVE-WITH-FIXES.** MAJOR 0 · MINOR 5 · NOTE 5.

The unit does what Ev's ruling and the two orchestrator rulings say. Every
row I re-ran is green at three ε, and seven of the mutants I re-ran turn
the rows the PR names red. The fixes are an undisclosed mover class, a
pin the lane said could not be built (I built it), and four places where
the text says less or other than the code does.

## How I ran it

- **Probe branch:** `embedcorner/review-coincident-tie-to-gate-R2-probes`
  (`16dcdd824b`), the frozen head plus one patch and my probe rows.
- **One build serves the head and every mutant.** The patch adds two
  environment switches to `tied_vertex.rs` and `census/confirm_only.rs`:
  `R2_MUT=M1…M10` selects a mutant, `R2_TRACE=1` prints what `settle`
  decided for each tied pair. With `R2_MUT` unset the code path is the
  frozen head's. Every "head" result below is that build with the switch
  off. I did not also keep an unpatched build.
- **Main's tier 3, without a main build.** For a body with straight ties
  only, `R2_MUT=M1` (tier 3 hands nothing on) is main's behaviour by
  construction. Where I say "on main" for a straight pair, that is what I
  ran.
- **ε rows:** default (1e-9), `CAD_TOLERANCE_EPS=1e-6` and `1e-12`.
- **Not run:** the editor-core tests (claim 6's four), the closure, the
  gates, clippy, M3 and M6. The PR's hosted runs stand unchecked for
  those.

## Claims

| # | Claim | Verdict | Confidence |
|---|---|---|---|
| 1 | The verdict table is complete and right | **FALSIFIED** on completeness (two movers outside it, MINOR 1 and 2); every row in it HOLDS | sure |
| 2 | Tier 3 hands on exactly the coincidences | HOLDS, at the band's resolution | likely |
| 3 | The straight-pair rule (a) is as stated | HOLDS in code; the name and the PR body's description of `SubBand` are wrong (MINOR 3) | sure |
| 4 | The gate's reading is sound | HOLDS; the `⊔` half by reading only (NOTE 2) | likely |
| 5 | The bar | HOLDS, both halves | sure |
| 6 | The test gaps were gaps | HOLDS for the six sweep/topo rows I ran; editor-core by reading | likely |
| 7 | The mutant table | HOLDS for M1, M2, M4, M5, M7, M8, M9, M10; the M10 pin can be built | sure |
| 8 | The endpoint census | HOLDS for the PR; the row is red on the head merged with today's main, and the red is main's (NOTE 1) | sure |

### Claim 1: the table

Re-run at the head, all green at default ε, 1e-6 and 1e-12:

- sweep `a_curved_keel_in_the_plane` (all six rows),
  `a_curved_keel_on_the_floor_builds_its_slit_form` (both),
  `a_closed_rim_in_a_holed_plane_face_keeps_its_ring_recorded`, the slow
  rim row `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`,
  `p10_the_sliver_family`, and the two K-probe rows;
- topo `a_doubled_line_does_not_revert` (all rows) and `tied_vertex::rows`;
- at default ε only: the two dimple rows (`bool5r1`, `bool5r2`).

**Built → refused, p10.** The pairs tier 3 hands on at the refusing `h`
are exactly collinear (`dir·dir = 1`, cross 0) seam lines of length `h`
at `(2, 0, 0)`, with no record. At `h = 1e-2` and `1e-3` the same pair is
there, the Boolean records it, and `A ∖ B` finishes `Tier3Prime`;
re-finished bare it refuses the same `UnrecordedContact`. So the refusal
at small `h` is a recording gap, as the PR says.

**Refused → built.** I checked these through the PR's own assertions
(volume, one record, the closed form at 60°), not independently.

**Movers outside the table:** MINOR 1 and MINOR 2.

### Claim 2: what tier 3 hands on

- `curved_overlap` reads `curve_pair::meet`'s shared run, which is "one
  curve only where each lies within the band of the other"
  (`geom-brep` `one_curve_rows.rs`). So two arcs of two circles are
  handed on exactly when the band cannot tell them apart. The dimple rows
  are the live case: two meridians `δ` apart with `δ·R < ε`, traced
  `cross = 5e-8` over an arm of 0.02, are handed on.
- Two straight sides 0.9 ε apart at the far end of a unit arm are handed
  on too (traced). That is the same band reading for lines.
- A line and an arc alike never reach `one_carrier`: `settle` refuses the
  mixed pair (by reading).
- An ellipse and its osculating circle still refuse `CurveAlike` (the
  PR's unit row; I did not build a body for it).
- I found no one-carrier pair that still refuses `CurveAlike` or passes
  silently, other than rule (a)'s straight pairs.
- **On an arm shorter than the band:** `line_overlap` reads edges 42°
  apart as overlapping (claim 3). `curved_overlap` there is M3's row,
  which I did not run.

### Claim 3: rule (a)

- **As coded, it is the ruling:** a straight pair is handed on only with
  `same_way` and `line_overlap`; every other straight pair alike passes
  (`SubBand`). `SubBand` is reachable only from `CurveAlike` with both
  sides straight, which is main's `StraightPair` arm, so no pair main
  refused reaches it (by reading; M8 and M9 red the K-probe rows).
- **The K-probe reading.** Traced at `K = 1.1`, tilt `y`: two corner
  edges 1.10 ε and 1.49 ε long, **42° apart** (`cos = 0.67`,
  `sin = 0.74`), and `line_overlap` reads `true` at two of the eight
  same-way corners and `false` at the other six, with identical printed
  lengths and angles. So the census's line reading does over-read at the
  band: its parallel screen is levered at the shorter edge, and an edge
  near ε long is "parallel" to anything. It also depends on something
  beyond the pair's lengths and angle (NOTE 3). `same_way` is what keeps
  these off the coincidence path, as the brief says.
- **`SubBand` is not sub-band:** MINOR 3.

### Claim 4: the gate

- `unbacked` refuses each handed-on pair with no edge–edge record: M2
  reds both new topo rows.
- One edge of the pair does not back it: M7 reds
  `the_slit_keel_handed_no_record_refuses_unrecorded_at_the_gate`.
- Shared bounds do not back it: M5 reds both new topo rows.
- The confirmation reads the wedges of a backed pair: the PR's rows pass;
  M6 not re-run.
- **The census agrees with tier 3** on the bodies I tried: handed no
  record, `validate_pseudomanifold` names the same pair
  `UnrecordedContact { EdgeEdgeOverlap }` on the straight slit, the slit
  reverted, and the curved keel's side.
- **The `⊔` gate:** NOTE 2.

### Claim 5: the bar

- **A tied wrong-side pair the new row does not cover.** The curved
  keel's side grafted reversed into a pinch of two boxes, handed the
  pinch's three records only: the gate refuses
  `UnrecordedContact { EdgeEdgeOverlap }` (probe
  `r2_a_curved_wrong_side_pair_beside_a_confirmed_record`). The new row
  covers lines only.
- **The untied case.** The unequal-bricks pinch grafted as a cavity,
  handed its vertex-on-edge record alone: `Ok(Tier3Prime)`. Handed
  nothing: `Ok(Tier3)`. Handed both records:
  `CoincidentWedgesOverlap`. So a wrong-side untied pair does finish at
  tier 3′ beside a confirmed record, as the PR says, and the heldrecords
  row it cites does list this family (`the slit, pinch, ring …`).

### Claim 6: the test gaps

Each change swaps `finished(…, Body::clone(b))` for the finished body the
door returned, and keeps the volume or count assertion beside it. That is
a stronger reading, not a weaker one. Run green: `a_keel_tree_in_the_plane`
×2, `a_keel_ring_in_an_elliptic_section` ×2, `rest_nested_strut`'s pinch
row. The four editor-core rows: read, not run.

### Claim 7: the mutants

| mutant | red on my run |
|---|---|
| M1 | both new topo rows; four keel rows; the rim row |
| M2 | both new topo rows |
| M4 | four keel rows, the floor keel, the closed rim, the rim row, both dimple rows |
| M5 | both new topo rows |
| M7 | `the_slit_keel_handed_no_record_refuses_unrecorded_at_the_gate` |
| M8 | both K-probe rows |
| M9 | both K-probe rows |
| M10 | nothing in the PR's rows; **my row `r2_the_in_band_corner_finishes_and_the_zero_band_corner_refuses`** |

**The M10 pin exists.** The lane's row says no suite builds an
in-band-angle pair. A prism over `(0,0) (2,0) (2,1) (0,1) A`, with `A`
15 ε from the origin at 30°, is one: the short side's sense is decided
(`cos·arm = 13 ε`), the angle is in band (`sin·arm = 7.5 ε`), and nothing
else refuses it. At the head the gate returns `Ok(Tier3)`; under M10 it
refuses `UnrecordedContact`. Arms of 30 ε at 15° and 100 ε at 4° do the
same. A spike with the tie at a unit arm does not work: its wall edge's
dihedral is in band and the fixture's own ops refuse it.

### Claim 8: the endpoint census

- The PR adds and removes no `.lo()` or `.hi()` read under `crates/*/src`.
- On the head merged with `origin/main` at `e7c122d35b` the row is
  **red**: `crates/topo/src/injective.rs` counts 366 reads against a
  roster of 364. That file and the roster are byte-identical to main's in
  the merged tree and the PR touches neither, so main is red on its own.
  The PR's "pass" was against an earlier main.

## Findings

### MINOR 1: a prism with a sliver corner built on main and refuses now, and no table row says so (DEMONSTRATED)

The prism above with `A` 15 ε out at 3° (`A` 0.79 ε off the long side),
30 ε at 1°, 100 ε at 0.3°, 1000 ε at 0.03°: on main the gate returns
`Ok(Tier3)`; at the head it refuses
`UnrecordedContact { EdgeEdgeOverlap }` at both ends of the corner's wall
edge. Tier 3 reads the two sides as one line and hands them on, and
nothing recorded them.

- It is inside the ruling: the band reads the pair as one carrier. The
  full census, handed no record, also names `A` on the long side.
- It is not reachable through sketch and extrude: the profile door
  refuses the same corner `NonSimple { Touch }` first (probe
  `r2_a_sliver_corner_through_the_extrude_door`). I did not try the
  Boolean, the split or STEP import as producers.
- The table says "every mover, with its reason". This class is p10's
  ("a valid shape that built on main now refuses") reached by a body with
  no producer to record anything. It wants a row and a pin.

### MINOR 2: the tier-3-only doors pass an unrecorded curved coincidence that main refused (DEMONSTRATED)

`validate_geometric` on the curved keel's side, with no record anywhere:
`Ok(())` at the head, `TiedVertexUnread { CurveAlike }` on main. The pair
is handed on into a `Tier3Facts` that `validate_geometric`,
`validate_geometric_certificate`, `geometric_but_mergeable` and the
unfinished-facts door drop or return unread
(`crates/topo/src/validate.rs:7083`, `:7164`, `:7250`, `:7403`).

- This is what the ruling says tier 3 does, and it is what lines already
  did on main. It is a mover all the same, and pncad-py's
  `validate_geometric` (`crates/pncad-py/src/py/value.rs:827`) and
  `gated.rs:29` are these doors.
- Neither the table, nor `validate_geometric`'s docs, nor the README
  paragraph says a caller of the tier-3 door alone no longer hears about
  a curved coincidence.

### MINOR 3: `Settled::SubBand` is named and described as a short-arm case, and it is not (DEMONSTRATED)

The PR body calls it "two straight sides on an arm shorter than the band,
whose sense is undecided", and the variant's doc calls it "the sub-band
pass". The 15 ε / 30°, 30 ε / 15° and 100 ε / 4° corners above take that
arm with their sense decided and their arms 15 to 100 ε long; by the same
arithmetic so does a unit arm at 5e-9 rad. What the arm holds is every
straight pair alike that is not read as one line, at any length. The
variant doc's first sentence says that correctly; its name, its last
sentence, the module doc's silence and the PR body do not. The open row
`a-short-arm-straight-pair-passes-tier-3-silently…` is likewise framed on
undecided sense only, so the decided-sense, in-band-angle pair finishing
at `Tier3` is tracked only as a missing test (the M10 row, P3).

### MINOR 4: p10's pin admits the new refusal at every `h`, so it cannot see the record go missing where it is written today (BY-INSPECTION, with the measurement above)

`crates/sweep/tests/review_4831_probes.rs:634`: `seams_unrecorded ||
matches!(pinned, …)`. At `h = 1e-2` and `1e-3` the Boolean records the
seam pair and `A ∖ B` builds at its closed form. If that record stopped
being written, `A ∖ B` would refuse `UnrecordedContact` there and the row
would pass. The arm also does not check which edges the finding names.
The brief says the pin "admits that refusal alone"; it admits it
everywhere.

### MINOR 5: the unit row's "Closed" section states the first design, not rule (a) (BY-INSPECTION)

`work/embedcorner/tier-3-hands-a-coincident-tie-to-the-gate.md`, "Tier
3": "two straight sides that curve alike" are the `Coincident` arm. At the
code head a straight pair alike is a coincidence only with `same_way` and
`line_overlap`, and the rest pass as `SubBand`; the row mentions neither.
The row is the closed record of the unit.

### NOTE 1: main is red on the endpoint census

As claim 8. `injective.rs` 366 against 364 at `e7c122d35b`. Not this
PR's; the orchestrator may want a row for it.

### NOTE 2: a `⊔`'s census reads every overlap but refuses none of them (BY-INSPECTION, unsure)

`validate_assembled` drops the handed-on list with the comment "the
census below reads every overlap". Its own doc says of that census "what
the census reports besides is handed back, and none of it refuses". So an
unrecorded tied coincidence reaching a `⊔` becomes a finding at
`Bar::Tier3`, where `validate` refuses it; for a curved one main refused
at tier 3. I could not construct one: every arrival is a finished body
whose own gate required the record, and a graft joins no vertices. I did
not execute this.

### NOTE 3: `line_overlap` answers differently for pairs whose printed lengths and angle are identical (DEMONSTRATED, cause unsure)

The K-probe trace in claim 3. Tier 3 calls it as
`line_overlap(body, x.edge, y.edge, band)` with `x` and `y` in half-edge
arena order. In the regime rule (a) acts on (sense decided) I saw no
disagreement, and I did not look for one.

### NOTE 4: for arcs, rule (a) has no `same_way` half (BY-INSPECTION, unsure)

A curved pair is handed on wherever `curved_overlap` finds an interior
meeting on a shared curve. Two arcs of one circle leaving a vertex in
opposite senses, one shorter than the band and one wrapping nearly the
whole turn, are tied (sense undecided), curve alike, and overlap on the
far side. They would be handed on as "leaving a vertex along one carrier"
though they leave it apart. The gate's reading of them is still right
(they do overlap), so nothing is lost; the name is loose.

### NOTE 5: a backed pair whose record no census lane reads is backed with its sides unread (BY-INSPECTION, unsure)

`unbacked` asks only whether an edge–edge record names the pair. If
`confirm_only` puts that record in `no_lane`, the pair counts as backed,
its wedges are not read, and the bar is `Tier3`. `curved_overlap` having
read the pair suggests a lane exists whenever tier 3 hands a pair on, but
nothing ties the two.

## Spec deviations

- **Reported by the lane:** the stale shared-bounds premise; rulings (a)
  and p10; M10 unpinned.
- **Silent:** MINOR 1 and MINOR 2 (movers not in the table); MINOR 3 (the
  PR body's description of `SubBand`).

## Rubric

- **Idiom and structure: 4.** One `Coincident` arm, the decider passed to
  `settle` as a closure so its rows need no body, `unbacked` a pure
  filter. The handed-on list riding inside `Tier3Facts` and drained by
  convention is the weak spot.
- **Test quality: 3.** The new rows pin the contract and seven mutants
  bite. M10 had no row though one is cheap, p10's arm is open at every
  `h`, and `bool5r2`'s tier-3 assertion passes on `Ok` and on any error
  that is not a tie.
- **Doc and comment honesty: 3.** The ruling's text is carried
  accurately in the README and module docs. `SubBand`'s name, the unit
  row's closure, the PR body's description and one stale module header
  are not.

## Style

Questions exercised: Q1 (prose sweep and a shape sweep of my own), Q2, Q3,
Q4, Q5, Q6, Q7. **Q8 not done in full**: I read `tied_vertex.rs` end to
end (1180 lines), not `census.rs` or `validate.rs`, the largest files
touched.

1. **The handed-on list lives in the struct named for kept facts and is
   emptied by convention** (`crates/topo/src/rest_facts.rs:174`, `:274`;
   `crates/topo/src/validate.rs:11880`, `:11935`). `Tier3Facts` is "tier
   3's kept facts"; `coincident` is the one field that is not a fact and
   must be taken before the struct is kept. Two gates take it; four other
   tier-3 doors build a `Tier3Facts` and never do. "No finished body
   holds it" is true because both constructors remember. I would have
   returned it beside the facts. *likely*

2. **`drop(facts.take_coincident())` is a comment doing the code's work**
   (`validate.rs:11935`). The line discards the list on the strength of
   "the census below reads every overlap", which nothing checks, and
   whose census does not refuse (NOTE 2). *likely*

3. **`unbacked` and the census's own unrecorded-overlap finding are two
   spellings of one error** (`crates/topo/src/census/confirm_only.rs:102`;
   `census.rs` `ee_collinear_lane`, `pair_curved_edge_edge`). Same
   variant, built by hand a second time: witnessed at the vertex with
   `margin: None`, where the census witnesses on the run with a margin
   (seen side by side in my curved probe). The doc says "as the census
   names an overlap it finds unrecorded"; it is nearly that. *likely*

4. **`line_overlap` is "the line twin of `curved_overlap`" and the twins
   differ** (`census.rs:5674`, `:5693`). One returns `bool`, the other
   the meeting; one is paired with `same_way` at its caller, the other is
   not (NOTE 4). The asymmetry is in `tied_vertex_errors`' closure, not
   in either twin. *likely*

5. **`Settled::SubBand`'s doc carries a work-row path and history**
   (`crates/topo/src/tied_vertex.rs:484`): "the sub-band pass tier 3 made
   before the coincidence was the gate's", and whether it is legal "is
   `work/embedcorner/…md`". CLAUDE.md wants present tense and no status
   scaffolding in the diff. It will need to come out when the row closes.
   *sure*

6. **Stale header the sweep missed**
   (`crates/sweep/tests/bool5r1_probes.rs:10`): "so tier 3 refuses the tie
   typed (`TiedVertexUnread`, `CurveAlike`: two arcs that coincide, which
   no census lane reads)". The row's body comment was rewritten in this
   PR; the module doc above it was not. The PR's prose sweep pattern
   (`StraightPair|CurveAlike|curve alike`) matches this line, so it was
   seen and left, or the sweep was run over `src` only. The doc rotted;
   the code is right. *sure*

7. **`bool5r2`'s tier-3 assertion can hardly fail**
   (`crates/sweep/tests/bool5r2_wedge_reach.rs:164`):
   `!tier3.is_err_and(any TiedVertexUnread)` passes on `Ok(())` and on
   every other error. M4 does red it, so it is not vacuous, but it no
   longer says what tier 3 does answer there. *likely*

8. **The test-gap sweep fixed the instances that moved and left the
   class.** `rg 'finished\([^)]*Body::clone' crates/*/tests` still finds
   307 sites in 181 files, among them
   `a_curved_keel_in_the_plane.rs:84` in the unit's own witness file,
   and `halves_at_rest` still strips records for its callers. Each passes
   today because its body holds no tied coincidence. The PR body says
   which ones moved, not why the rest are safe. A half-fix by the lane's
   own class rule; I would look at every split or Boolean side re-finished
   bare. *likely*

9. **The refusal's recourse reads oddly for one body's own corner.** The
   rendered finding is "two edges overlapping along a length at … is an
   unrecorded contact. Recourse: move the geometry so the faces clearly
   touch or clearly part". For p10 that is usable. For MINOR 1's sliver
   corner, and for any kernel recording gap, the user has no faces to
   move. *unsure*

10. **`settle` grew a guard order that matters**
    (`tied_vertex.rs:508`–`517`). The straight arm calls `one_carrier()`
    inside the arm; the curved arm calls it in the guard and falls
    through to `Refused`. Two shapes for one question, three lines apart.
    Taste. *unsure*
