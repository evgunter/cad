# Review: a corner between two near-parallel walls (planar corner solve)

Frozen head `c231a0cea7206a2dba9203cf7dd71d57721775c9`, against the merge base
`b6f9bca5af788e2fff9007bbc5edc81b15e0d6a0` ("main" below). Draft PR 11883.

## VERDICT: APPROVE-WITH-FIXES

No body was found whose corners or edges leave their planes past the claim: of
58,798 results over random bent bodies at three ε, 2 have a corner past
1ε, both at 1.03ε. The head builds 32,273 results that main refuses, and
refuses 108 that main builds. But the fault that the row calls a P0, a draft
that slides a corner it should hold on a body that passes tier 3, is smaller
and not gone: at angles above the one tested it is millimetres in a metre.

## Findings

### MAJOR

**M1. A draft still slides a corner that lies on its pivot, on a body that
passes tier 3.** `crates/topo/src/draft.rs`, the corner pass (`let (normal, by)`,
1342) and the PR body. `by` keeps the corner's stand-off `δ` along the wall's
*new* normal. A corner on the pivot, stood off by `δ`, is therefore asked to
move by about `δ(1 − cos α)`, which is then divided by the bend's sine. The
slide does not depend on ε. The PR says "one that the draft should leave where
it is moves 22 mm ... Now it stays, to 5 µm", and claim 4's row tests one
angle, 0.03 rad, where the slide is 5 µm. The row of the unit gives this fault,
in this shape, as the reason that it is a P0. Confidence: sure.
**DEMONSTRATED.** The row's own body (`Bent`, 0.45ε off, 40 bands, outward),
both walls of the bend drafted from the floor, and how far the bend's corner on
the floor is then found along the wall. Every body listed was asked, and
passed, `validate_geometric`:

| angle (rad) | main, 1 m | head, 1 m | head, 100 m |
|---|---|---|---|
| 0.03 | 22 mm | 5.1 µm | 0.5 mm |
| 0.1 | 22 mm | 56 µm | 5.6 mm |
| ±0.3 | 22 mm | 0.53 mm | 53 mm |
| 0.5 | 22 mm | 1.6 mm | 160 mm |

`δ(1 − cos α)/s` gives 5.1 µm, 56 µm, 0.50 mm and 1.4 mm. The head's column is
the same at 1e-6, 1e-9 and 1.37e-12, square and turned (at 1.37e-12, 100 m and
turned, rounding adds up to 26 mm). Main's is the square body's; turned, main
refuses many. At 0.9ε off it doubles: 3.1 mm. Command:
`CAD_TOLERANCE_EPS=<ε> zz_slide`, a loop over the row's test with other angles.
The head is better than main at every angle. What is false is that the corner
stays, and that the row holds it.

### MINOR

**m1. `UnitVec3::meet` is not "on each plane ... at any angle between them".**
`crates/geom-core/src/linalg/unit_vec.rs` 410, `real.rs` 1237 (`meet_of_planes`),
the PR ("on all three planes ... at any angle"), and `offset_together.rs` 680
("asked nothing more, since three such planes meet in a point"). Where each pair
is wide apart but all three normals nearly lie in one plane (the planes nearly
hold one line: a needle's tip), the only small quantity is the determinant, and
no pair's short difference helps. In a replica in exact fractions the residual
over `u·size` is 36 at a lean of 1e-2, 3e3 at 1e-4, 3e5 at 1e-6 and 3e7 at 1e-8,
against Cramer's 39, 4e3, 3e5 and 3e7: no better. The unit's row does not sample
this shape (`three_leaning` makes only near-parallel pairs, and all three near
one line). Confidence: sure of the numbers of the replica; the kernel shows it
in m2.

**m2. Three planes that resolve a corner may be missed by the point, and that
check was the one that said so.** `offset_together.rs`, `solve_planar_corner`. A
tetrahedral needle, turned, at ε 1.37e-12, its planes moved to shift the tip.
On main 10 of 24 cases refuse at the three-plane `Concurrence`. On the head that
is not read. One case is now built with its tip 0.98ε off a plane that it stood
on to 0.00ε (tip radius 1e-3, shift 100 m). The others leave the solve with a
wrong corner and are refused later, by the restated edges
(`DescriptionUncertified`, `SurfaceResidual`, at up to 3e3 ε). So nothing wrong
was built, and the catch rests on that later read. The PR's "each corner stands
off each plane by no more than it did before" is false here. Confidence: sure.

**m3. A fourth plane drifts by the residual each time.** Same function. The
fourth plane is asked of the move alone, so each operation may add up to ε to
what the corner already stands off. A cube with chamfered corners, offset again
and again by a step that misses by 0.24ε, stands 0.24, 0.48 and 0.71ε off, and
is refused at the fifth, by `SurfaceResidual` in the band. That is main's
behaviour to the digit. For drafts it is new: main refuses the second draft
(`Interference` in the band) and the head builds it, 0.85ε off, and refuses the
third. No body past ε was built. The PR's claim 1 is false for valence four too.
Confidence: sure.

**m4. The rows cannot see a shared corner read against the line, and no row sees
the three planes asked.** `offset_together.rs` 1463 says "Red where the three are
asked too"; `a_wall_bent_by_a_little_moves_with_its_solid.rs` 158 says "Red ...
where the walls are read against each other beside the corners they share". Both
sentences are false as mutants: with either planted alone, 73 of 73 rows pass at
each ε (mutants 2 and 8 below). Mutant 8 is no idle one: it refuses 516 of the
probe's results at 1e-9 that the head builds. Neither builds a wrong body. Confidence: sure.

**m5. A few drafts that main builds correctly are now refused.** `draft.rs`,
`rings_nest` with corners that keep their stand-off. The hole's corner stays
0.85ε off the drafted face where main put it on the face, and `LoopRead::Plane`
then reads 1.0084ε, in the band. Of the 108 results lost at the three ε, 88 are
this refusal, all with a hole and stored stand-offs near ε (`hole+off`). In 25
of the 108 main's corners were within 3ε of place, so those are true losses; in
the rest main had slid the corner. A draft by 1e-8 rad refuses too. The PR does
not say this. Confidence: sure.

**m6. Sentences left behind (C11).**
- `crates/topo/src/offset_axial.rs` 149, module doc: "Every other carrier keeps
  the OLD carrier's kind and conventional frame ... a line keeps its direction
  and moves perpendicular to itself". An edge between two planes may now run
  from corner to corner.
- `crates/topo/src/offset_together.rs` 56: "their intersection line keeps its
  direction and translates too — every motion here is a rigid translation". The
  item 2 below it now says otherwise.
- the same file, 435: "an edge whose planes both hold does not move".
- `crates/topo/src/offset_general.rs` 39: "Cramer at each corner, each edge its
  line translated". Neither holds now.
- `crates/sweep/tests/sf2a_r2_interval_probe.rs` 63: "the concurrence residual
  and the edge-agreement gap all classify interval margins, and any straddle
  escalates rather than guesses". A corner of three planes has no residual now,
  and an undecided gap picks a line.
- `crates/topo/src/replace_face.rs` 865, `TogetherCorner`: "a corner placed off
  one of its own planes is a wrong body no tier catches". Tier 3 reads it. That
  was so before this change.

Confidence: sure of each text; the last one is off target.

### NOTE

**n1.** The corner's place along the bend is as loose as the PR says, and that
is large. On stood-off bodies with bends of 2 to 40 bands, 38 to 43% of what is
built has a corner more than 1e-4 L from the exact body's, and the worst is 3%
of L (a draft) and 1% (an offset with unlike distances). Every such body passes
tier 3 and has the right volume. For the offsets it is the input's own
looseness, and main refuses most of them. Sure.

**n2.** "One such prism still refuses" is the count of the row's family. In the
random family with stand-offs up to 0.9ε, 88 of 332 shells at 1e-9 still refuse,
87 at `MovedWallsTransversal` in the band. Main refuses these too. Sure.

**n3.** After ten offsets, 2 of 3,058 chains at 1.37e-12 stand 1.03ε off a
plane, from 0.82 and 0.78 at the start, both at far or large coordinates, and
pass tier 3. It is rounding at that ε. Sure.

**n4.** `carried_record` shifts a declared record by the start corner's
displacement, which now goes with a line whose direction may have changed. If a
body with a declared edge at such a bend exists, its record would no longer be
its carrier. No probe body had one, so this was not reached; I expect the
certification to refuse it. Unsure.

**n5.** `a_far_corner_with_near_dependent_normals_is_solved_from_its_anchor` is
deleted and the PR does not say so. What it guarded (rounding on world
coordinates in the right-hand side) cannot arise with sides given as moves, so
the deletion looks right. Likely.

## Per claim

- **C1 stands (executed)** on planes, edges, volume and tier 3. It is falsified
  only as "no corner is misplaced", in M1 and n1.
- **C2 stands (executed)** for bodies: no body that main rightly refused is
  built past ε. The three-plane `Concurrence` did catch true misses (m2). No
  split lost or gained in the valence-4 rows (executed); by reading, a corner of
  three planes cannot part.
- **C3 stands (executed)**: 0.85ε at most was built. The drift is m3; what reads
  it is `SurfaceResidual`.
- **C4 stands (executed)** for turning round: no built body has an edge that
  runs backwards or two edges that cross, by the exact ring, with runs down to
  0.002 of the least edge. "Harmless" does not stand for drafts (M1).
- **C5 stands (executed)**: no built edge is past ε off either face, but for the
  corners of n3. `held` as `true` in the planar door is right by reading, since
  each corner there is solved or held. In-band pick: executed at `f64` only.
- **C6 stands (executed for one and two shared corners)**: mutants 8, 11 and 12
  change only what refuses. A made-up or missed crossing was sought by reading
  only, and none was found.
- **C7 falsified in part** (M1). Ordinary drafts: of 4,736 that both build, the
  head's corners are off the exact body's by the order that main's are.
- **C8 falsified in part** (m1): it holds for near-parallel pairs, antiparallel
  ones and three near one line. The new operation is justified by reading:
  Cramer in its place reddens three rows at 1.37e-12. `Interval` and `Sym` forms
  were read; the dual's row was run.
- **C9 falsified narrowly** (m5), on stood-off bodies. No ordinary body (none
  stored off) was lost in the 3,060 to 3,490 seeds at each ε. At `Interval` the
  draft rows of `draft_plane_walls` passed (executed); offsets and shells at
  `Interval`, and the box lanes, were read only.
- **C10 falsified in part** (m4). Table below.
- **C11 falsified** (m6). Siblings: `sweep/src/blend/arms.rs` `corner_ball` and
  the axial door's crossing of profile lines are Cramer's quotients still, and
  the PR lists them. None beyond its list was found, by reading.

## Mutants

Switched by an environment variable in one build of the head, over 73 rows (the
unit's, its two in `offset_together.rs`, `sf2a_r2_probes`, `sf2a_r1_head`,
`sf2b_r2_probes`, `draft_plane_walls`) at 1e-6, 1e-9 and 1.37e-12. The baseline
passes 73 of 73 at each. "Wrong" is what the random probe then builds (800 seeds
at the two finer ε, cut at 60 s, so 1,870 to 5,190 results each).

| # | planted | red | wrong bodies |
|---|---|---|---|
| 1 | planes' stored points as the side | `a_draft_does_not_slide...`, `a_thin_shell_does_not_slide...` | yes: corners 10× further out in 631 |
| 2 | the three asked too | **none** | none; no result changes |
| 3 | the fourth not asked | `a_fourth_plane...`, `r2a_valence4...`, `h2_valence_four...`, `a_vertex_of_four_faces...` | not run |
| 4 | the edge always carried | `a_bent_prism...`, `a_thin_shell...`, `an_edge_whose_corners...` | none; refuses 3,450 |
| 5 | always corner to corner | `an_edge_whose_corners...` | none |
| 6 | that edge run forward | `an_edge_whose_corners...` | none |
| 7 | `held` left out, axial door | `r2_a_conical_wedge_hollows...` | not run |
| 8 | shared corner read against the line | **none** | none; refuses 844 |
| 9 | Cramer for `meet` | none at 1e-6; two bent rows at 1e-9; all three at 1.37e-12 | not run |
| 10 | draft's pivot through the corner | `a_draft_does_not_slide...` | not run |
| 11 | line not run through the shared corner | **none** | none; no result changes |
| 12 | 8 and 11 together | `a_bent_prism...`, at 1e-9 only | none; refuses 421 |

None builds a wrong body unseen.

## A row worth keeping

It is `a_draft_does_not_slide_a_corner_on_its_pivot_by_its_stand_off` with its
angle a loop, and is red on the head by M1 at 0.3:

```rust
for angle in [1e-3, 0.03, 0.1, 0.3, 0.5, -0.3] {
    let draft = topo::Draft {
        neutral: topo::NeutralPlane {
            origin: floor.transform_point(Point3::origin()),
            normal: UnitVec3::along(up),
        },
        pull: UnitVec3::along(up),
        angle: geom_core::Angle::radians(angle),
    };
    // ... the assertions of the row as they stand
}
```

It was not run as a row: the numbers are the probe's, which makes the same
bodies, drafts and readings. At `off = 0.45`, 40 bands, the row allows
1.1e-4 at 1e-9, and 5.3e-4 is read at 0.3.

For m1, a fourth arm of `three_leaning` in `unit_vec.rs`:

```rust
// Each two wide apart, and all three square to one line but for `lean`.
_ => [0.0, 2.1, 4.2].map(|turn: f64| {
    let side = across * libm::cos(turn) + beside * libm::sin(turn);
    UnitVec3::along(side + u.get() * lean)
}),
```

with sides taken as `n · x` of a short `x`. It was not run in Rust.

## Spec deviations

Against the unit's row: the draft's fault is lessened and not cured, SILENT for
angles past 0.03 rad (M1). The remaining refusal of a stood-off shell is
reported in the body, with a narrower count than n2. The row was filed and
closed in this one PR. The draft losses (m5) are SILENT, as is the deleted row
(n5). The rest is as the row asks.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7; Q6 for what the PR discloses; Q8 for
`offset_together.rs`, `draft.rs` and `real.rs` only. The two that matter most
are marked **(*)**.

1. **(*) A second fold of the sense bit beside its one door (Q1).**
   `crates/topo/src/draft.rs:1336`. `face_normal.rs` opens by calling itself the
   door "where this crate's PLANAR consumers fold the `sense` bit INTO a chart
   normal ... one flip". The corner pass called `plane_outward_normal`, and now
   writes `if same_sense { axis } else { -axis }` by hand, to have the answer as
   a `UnitVec3`. `draft.rs:1203` already did the like, so it is a class: the door
   has no unit-typed form, and `lean.rs:159` and `release.rs:426` are worth a
   look. Sure.
2. **(*) A tolerance that hides what the PR states (Q3).**
   `a_wall_bent_by_a_little_moves_with_its_solid.rs:248`. The row allows
   `1e-2·off/bands`, which is 112 µm at 40 bands, and the PR says 5 µm. The
   constant has no source in the text, and one angle is tried. A slide twenty
   times as large passes. Sure.
3. **An assertion that is true by construction (Q3).** `offset_together.rs:1463`
   ff. The fourth plane's `asks` is computed from the placed corner, and is then
   asked whether that corner concurs. Only the refusal after it can fail. Its
   name says "and the three are not", which no assertion tests (m4). Sure.
4. **A flag passed as a closure (Q7).** `line_of_two_planes`'s `held`. One of its
   two callers passes `|| true`, with a comment to say why; the other a closure
   of two loops and a `decide`. The invariant "each corner is on both planes" is
   the caller's, in prose. Likely.
5. **Three parallel lists of coordinates in `meet_from_the_narrowest_pair` (Q7).**
   `real.rs:298`. The permutation by `first`, a tuple whose first half is thrown
   away, and `to_b`/`of_b`/`off_c`/`to_c` side by side take several readings to
   follow, and the triple's order matters to the sign of `det`. Unsure.
6. **The doc of `solve_planar_corner` is longer than its code (Q2).**
   `offset_together.rs:658`. Four paragraphs argue why a slide is harmless, and
   why the README's rule on quotients does not apply. That argument is about the
   offset; the draft door shares the function, and M1 is where it fails. Likely.
7. **Its first line overruns the file's width (Q7)**, and `///` texts re-flowed
   in part leave short lines at `replace_face.rs:909` and at
   `offset_together.rs:70`. Sure.
8. **No blank line** between the two rows of `corner_solve`
   (`offset_together.rs:1492`). Sure.
9. **A face found by nearest score (Q7).** The row's `Bent::body` picks the
   bend's wall by `min_by` over a sum of a sine, a cosine and a length in
   metres, where the extrusion could name it. At 40 bands and 1e-9 the two walls
   differ by some 4e-8 in that sum, or 5e-11 at the least ε. Unsure.
10. **Five hand-kept lists grew by one entry each (Q1).** `sym/point.rs:695`,
    `read_review_probe_rows.rs:536`, `revalue.rs:256`, `sym.rs` and the module
    doc of `sym/scalar.rs:14`. A sixth posed reading touches them all, and a
    forgotten one shows nowhere. It was so before. Unsure.
11. **`EdgeAgreement` names an agreement that no longer refuses (Q5).**
    `offset_together.rs:124`. It is now a pick between two lines, and shares its
    name with `OffsetAxialRead::EdgeAgreement`, which still refuses. Likely.
12. **`let line` and `through` in `line_of_two_planes` (Q7)** build a throwaway
    `Line` at `at` only to call `offset` on it, and the call sites differ in what
    `at` is: the old start in one, `old.eval(t0_old)` in the other. Unsure.

## Rubric

- **Idiom and structure: 4.** One solve and one line function serve three doors,
  and the sides are stated as moves, which removes a class of rounding; the
  hand-folded sense is against the crate's own rule.
- **Test quality: 3.** Every wrong-body mutant is caught, and two of the rows'
  "Red where" sentences are false; the draft row samples the one angle at which
  the claim holds.
- **Doc and comment honesty: 3.** The body is open about limits, and wrong in
  "it stays", "at any angle" and "by no more than it did before"; five sentences
  elsewhere were left behind.

## Executed, and only read

Executed, release builds, both sides:
- Random bent prisms (one, two or more bends, a short edge, a hole's wall;
  2 to 1e6 bands; 5e-4 to 900 m; out to 500 m; square and turned;
  stored up to 0.9ε off): shell, three offsets, three drafts and a chain of ten
  offsets, against an oracle of the exact ring. 4,000 seeds at each ε on each
  side, cut at 180 s on the head, which reached 3,060 to 3,490: 69,875 results
  on the head, 58,798 built, each set against main's of the same seed.
- Head only, seeds 4,000 on: shells and offsets at 1e-9 and 1.37e-12 (43,342
  results) and drafts and chains at 1e-9 (18,284 results). None wrong.
- Chamfered cubes and needles, on both sides at three ε.
- The pivot table of M1, on both sides at three ε.
- 13 × 3 mutant runs of 73 rows, and 18 runs of the random probe.
- `geom-core`: 216 unit rows by a filter that takes the three new ones, at each
  ε; all pass.
- The draft rows' `Interval` lanes are among the 73. A build of
  `sf2a_r2_interval_probe` and `torax_interval` waited for a slot and did not
  come through, so those were not run at the head.

Only read: `Interval` and `Sym` forms of `meet`; the declared record (n4);
crossings in `walls_cross` where two walls only touch; the axial door's corners
past the rows above. Not run: clippy, the gates, the slow rows, the whole fast
suites (the PR reports them). The replica of `meet` in m1 is a transcription in
exact fractions and not the kernel's code.
