---
id: a-mean-width-or-thickness-is-not-a-distance-margin
kind: issue
title: Margins metered as a mean width (2A/P) or mean thickness (V/A) are not distances within which a point is right to ε
status: open
opened: 2026-10-16
priority: P1
cost: H
---


DESIGN `[intrinsic.epsilon]` and `[tolerance.margins]` (the principle-first
revision of `docs/DESIGN.md`): ε bounds the deviation at a single point,
and a margin is a distance at which a point is or is not within ε. A mean
width `2A/P` or a mean thickness `V/A` is not such a distance (Ev,
2026-10-16: V/A "is not checking 'things are right to within distance
eps'"), and the revision drops both from the blessed `Margin` doors. The
code still meters with them:

- `crates/geom-core/src/predicate.rs:743-762`: `Margin::over_lever`'s
  docs name `2A/P` and `V/A` as its cases. Most of its ~68 call sites
  divide by a lever at which the quotient is a real point displacement
  (a cross-product norm over a length), and those stay.
- `crates/geom-brep/src/props/curved.rs:140,1441,1485,1501,1514,4404`:
  region and face area signs metered as a mean width `2·A/P`.
- `crates/geom-brep/src/props/quad/`:
  mean width and "check 7's V/A metering".
- `crates/editor-core/tests/dsc_checks.rs:288-403`: tests posed on V/A
  in band.

Related, already filed: FLUSH's shell-role reader (PR 5119,
`work/flush/check-10-reads-a-cavitys-role-from-its-volume-sign.md`)
retires V/A as the reader of a shell's role and orientation, and its
follow-up row `the-volume-backstops-plus-v-posture-reads-a-sign-the-side-reader-cannot`
takes the boolean volume backstop. This row is the rest: every sign
decided on a mean width or thickness, which no row questions today. For
each site, either meter the sign at a lever where it is a point's
displacement, or decide it by its certified sign alone (as PR 5119 does
for the volume fallback).

## The volume backstop left the operation path (2026-10-27)

PR 5842, under `[ev]` PR 5780 (the boolean's volume relations are a test oracle, `topo::test_support::volume_relations`), deleted the backstop: `BooleanError::{ResultVolumeImplausible, VolumeUnmeasured, VolumeCorrupt, VolumeUndecided}`, `BooleanDecision::VolumeBackstop`, `AtRestPolicy::gate_volume_backstop` and the `volume_backstop*` predicates are gone. The backstop's V/A readers are gone with it (FLUSHTAIL's `the-volume-backstops-plus-v-posture-reads-a-sign-the-side-reader-cannot`, closed); the other sites stand.

Moved from `work/issues/` to `work/scalar/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  shipped signs are metered in a way that DESIGN `[tolerance.margins]`
  rules out, and it carries the exception.

## Census (2026-12-23), before any build

Read on `594c3d177a`. Nothing is built, and no test was run. Sites are
cited by function, since the line numbers above have moved.

**The premise holds.** Every site the row names still decides this way
but one: `editor-core/tests/dsc_checks.rs` no longer poses anything on
`V/A`. The census adds seven the row does not name: `bool_fate_ring`,
`fillet3_contact_cap_ring` (both build the quotient through `Margin::of`),
the three solid-angle signs of the sphere (`Margin::levered`, solid angle
times `R`, which is `A/R`), the volume relations in
`topo::props::settle`, and the mesher's `chart_frame`.

### Kind A: which way a loop winds, or which side its region lies on

| site (predicate) | who acts on the answer | a wrong sign costs | a refusal costs |
|---|---|---|---|
| `profile` `loop_orientation` | canonicalization reverses the chain by it | an inside-out profile, and so an inside-out sweep | `SliverLoop` or an escalation: a thin profile the user drew is turned away |
| `loop_winding` `winding_of_steps`, `enclosed_winding_with` (`bool_ring_run_winding`), read by tier 3 check 6 | `LoopRoleInverted` | a sound body refused, or an inside-out one passed | none: only a definite wrong side refuses, so `Zero` and in-band faces go unchecked |
| the same, read by `merge_faces::merged_outline_ring` | picks the merged face's outer loop | outline and hole swapped | the merge refuses |
| the same, read by `splitting::section_loops::loop_sense` | outline or hole of a section face | the same swap | the split refuses |
| the same, read by `chord_join::loop_holds_outer` | which loop holds the outer | the same swap | `SectionInvariant` |
| the same, and `chart_island_winding`, read by `boolean::join::ring_run_turn` | the order of an island's two halves | the new face and its remainder swapped | the join refuses, or a tie or slit rule answers (question 1) |
| `spline_trim::chart_side` (the same predicate) | check 6 and the spline arm | as check 6 | `ChartSideUnread::Thin` |
| `chart_region` `ScaledFace::build` (`chart_region_orientation`) | orients both polygons before they are clipped | a wrong overlap | `DegenerateLoop` |
| `boolean::fate::ring_winding` (`bool_fate_ring`) | which way a circular fate cut's edge runs, so which half bounds the new face's outer loop | the new face and its remainder swapped | `ClassificationInvariant` |
| `sweep` `contact::loop_turn` (`fillet3_contact_cap_ring`) | outline or ring of a self-touching cap | the two swapped | geometry the surgery does not build |
| `props/curved.rs` `mean_width_side` and its callers: `props_ring_winding`, `props_chart_area_side`, `props_cone_area_side`, `props_cone_outer_side` | the face's material side: check 6's curved arm, `cover`, the flux | a flux of the wrong sign, so a wrong volume and shell role | no volume for the body; at check 6, none |
| `props/quad/rotational.rs` `rotational_material_sign`, `require_sphere_sides` and its hole check | the same, at `Interval`, refined | the same | the same, as a quadrature refusal |
| `props/curved.rs` `side_of_sphere_loops` (`props_sphere_face_area`) | the same on a sphere | the same | the same |

**Way out: the certified sign alone**, `Margin::sign_of` against
`Band::enclosure_sign`. No lever makes a signed area a point's
displacement, and a loop's direction has no tolerance: it is one way or
the other, however thin the region. `chart_singularity` already reads a
loop's area so.

**What the area is taken over.** The loop less the edges its face lies on
both sides of: DESIGN `[topology.tiers]`' surface boundary, read off
half-edge identity (`topo::surface_boundary`). It has to be this one,
because the sign of a zero area is only noise at `f64`. I summed 20,000
random walks that go out and back over the same points: 23% of those with
4 corners and 67% of those with 10 read a nonzero area, up to 2e-15.
With those edges dropped, a loop with nothing left has no area by
topology, and no sum is asked. `solid_contain::loop_turn` drops them for
the same reason. Readers that take the chart image (seams kept) keep it
and drop only its spurs. A profile has no such edges.

**What then refuses the sliver.** Each of these asks about a distance:

- profile: the simplicity stage's segment-pair clearances, which run
  before the orientation;
- `chart_region`: its crossing rows (`_cross_span`, `_collinear_offset`,
  `_cross_order`, `_boundary`);
- a cylinder face: `require_extent` on its level extent;
- a body at rest: the census of cell pairs, `[topology.census]`
  (**wrong**, see the next section: no door asks it of a thin face);
- **mid-operation, nothing**: a boolean, split, merge or fillet winds a
  thin loop and only the at-rest gate judges it. That is where the design
  puts the judgement, but the boolean's own door does not run the census
  (`work/reachhold/boolean-door-runs-the-census-over-its-result.md`), so
  a sliver that an in-band winding stops today would leave that door.

### Kind B: is there any area

| site (predicate) | who acts on the answer | a wrong "yes" costs | a refusal costs |
|---|---|---|---|
| `chart_region` `shared_width`, `matched_area` (`chart_region_area`), `band_overlap` (`chart_region_cyl_band_area`) | the overlap answer `PositiveArea` | a contact claimed where there is none | an escalation: a thin overlap goes undecided |
| `splitting::join::certify_section_area` (`split_section_area`) | whether the section face is built | a face of no area | `DegenerateSection`: a thin section is not cut |
| `props/curved.rs` `props_sphere_loop_area`, `props_sphere_hole_area` | whether a sphere loop bounds anything | a zero loop summed | `SphereLoop`, no volume |
| `props/quad/run.rs` `face_extent` (`props_quad_face_extent`), and `cell_face_extent` in `topo::props` | whether a quadrature lane goes on | a zero area taken as the lever of a volume's resolution | `DegenerateFace`, no volume |

**Way out: the certified sign alone**, here of a lower bound: it holds
where the bound is above zero. `matched_area` keeps its deduction of the
matched vertices' gap, which is a distance and is taken off as an area.

- The claim in `chart_region` is already written as area positivity only,
  and its crossing rows decide a touch before the area is asked, so a
  zero overlap does not reach the sum.
- `certify_section_area` reads its slits and struts from topology. The
  area is to be asked of what is left, as in kind A.
- The quadrature gate reads an `Interval`, so its sign is certified as it
  stands.

### Fits neither way out: design questions

1. **A run that doubles back over a second edge.**
   `ring_run_turn` reads `Zero` as "this run encloses nothing", and only
   then asks the tie at a germ (`ccw_by_tie`), or the slit rule
   (`fold_record`), for an order. The run goes out on one edge and
   back on *another* over the same place, so topology does not say that
   its area is zero, and at `f64` the sign is a coin toss. On 20,000
   random segments, each split at one place on the way out and at another
   on the way back, 82% read nonzero, half of those positive. Sign alone
   would order such a run at random, silently.
   What makes it a design question is that `Zero` answers a second
   question here, whether the two sides of the run are one place. That
   one is about a distance, and nothing asks it. Check 6 has it too: two
   distinct edges in one place can read as definitely inverted, where
   today they are exempt.
   *I recommend* asking it as a distance, before the winding: does every
   edge of the run lie within ε of the rest of the run. Yes goes to the
   tie or slit rule, no to the sign alone, and in band refuses.
   The alternative is to take the sign at `Interval`, where such a run
   straddles zero and refuses. That is the general question of PR 9892,
   on hold. Ev's comment there prefers a well-posed form trusted at
   `f64`, which the distance is.
2. **A volume against a user's bound.** (Settled on PR 10110: the claim
   states its own tolerance, and neither site divides by the area.)
   `settle::relation_step` and `contains_step` held `(bound − V)/A` against the band. This is not the
   sign of a region, and the quotient is a mean displacement of the whole
   boundary, not a point's. `[intrinsic.epsilon]` says that it decides
   nothing. `[tolerance.measure]` says that a relation refines until it
   is definite "or the enclosure lies wholly in the band", and that a
   measure is defined only to ε of boundary displacement, which needs
   some length for a volume. The two clauses pull apart, so either change
   revises ratified text. *I recommend* leaving both sites as they are,
   in a row of their own that goes to Ev.

**One more, about scope.** The mesher's `chart_frame` holds
`2A/(farthest reach)` against ε to ask whether a planar loop fixes a
normal. It is the same shape of quotient, but it asks how well a
direction is determined, and a wrong answer there tilts a frame. It
refuses thin faces that are real (**wrong**, see the next section). *I
recommend* its own row.

### Not of this kind, and staying

- The true levers under `over_lever`: `pcurve_cache`, `ray_walk`,
  `quartic`, `compose`, `emit_topo`, `pose`, `end_root`, `half_angle`,
  `edge_nurbs`, `on_surface`, `chart_region`'s parallel test.
- `mean_boundary_displacement`: a sizing, as `[tolerance.measure]` has it.
- Signs already read alone: checks 7 and 10, `chart_singularity`, the
  mesher's `PolygonOrientation`, `step-import`'s `signed_area`.
- `solid_contain::loop_turn` and the sphere's `turning`: an angle at its
  arm.
- `chord_join::path_island_winding`: `ring_run_turn`'s reading on the
  quadrics and on a carried chord's face. It reads which side a path
  arrives on, and sums no area.
- `sphere_region_cover`: a count of whole spheres, read at a half.

### Where it meets other lanes

- **SECTARMS PR 9889** reworks `props/quad/trimmed.rs` (`area_settled`
  and the held area), which reads `face_extent`. I would change
  `face_extent` in `run.rs` and leave `trimmed.rs` to that PR.
- **QUAD**: `no-walk-asks-the-face-extent-gate`,
  `the-face-extent-gate-is-spelled-twice-under-two-predicate-names`,
  `early-round-decisions-past-convergence-the-extent-gate-and-the-meter-lever`,
  `quad-face-extent-trusts-caller-perimeter`. Without a perimeter in the
  gate, the last has nothing left to ask.
- **RESTFRONT PR 9830** refuses a planar loop that crosses itself, so a
  figure of eight, whose signed area says nothing, is refused by its own
  arm.

### What the search could miss

I searched for `over_lever`, for `levered` over an angle, a turn or an
area, for `Margin::of` over a quotient, and for
the words Newell, shoelace, signed area, solid angle and turning, and
read each hit that decides. An area divided by its lever in one function
and decided in another, under none of those words, would be missed.

## No site has a guard that holds (2026-12-23), before any build

The orchestrator split the sites by one test: has a question about a
distance already refused a sliver before the sign is read? Where it has,
the sign is built now, and where the guard skips a case, the site waits
for the designers with the others. Its first list was `profile`'s
`loop_orientation`, `chart_region`'s orientation and three areas, the
`props` signs, and `face_extent`. I put the sign alone in place at the
first three and ran them on slivers (scratch code, not committed, ε 1e-9).
**None of the four passes the test.**

- **`loop_orientation`: the guard skips one case.** Two arcs over one
  chord, less than ε/4 apart at the middle. Where the two circles stay
  within ε of each other between their crossings, `seg::arc_arc` reads
  only the crossings. Those are the loop's two corners, and are
  discounted. The joints read a zero turn that reverses, and pass as
  cusps. Of 2,000,000 random pairs of arcs, `SliverLoop` alone refuses
  79,036 on main, all of them less than 0.26ε apart, and with the sign
  alone all of those validate. So `SliverLoop`'s doc, "unreachable for
  loops that passed simplicity", is false. Among 3,000,000 random thin
  loops of two to eight corners, every loop thinner than ε that got
  through was of this one shape.
  The site also refuses real loops today: 100,922 pairs of arcs 10 to 15ε
  apart escalate at `loop_orientation`, and at nothing else.
- **`chart_region`: the guard comes after the sign, and asks about
  something else.** `ScaledFace::build` orients each polygon first. The
  crossing rows run later, and read one face against the other, never a
  polygon against itself. I did not get a sliver through: at 0.3ε a later
  row stopped a triangle, and the fixtures would not build the other thin
  shapes. By the order alone it fails the test. It refuses real faces
  too: a triangular face 12 or 18ε high passes tier 3 and escalates here.
- **The `props` signs: nothing guards them.** A cylinder face with a hole
  that leaves a frame 0.3ε or 3ε wide has only long edges, and its level
  extent is a metre. With the sign alone it gets a definite side and an
  area. Today the mean width refuses it.
  I had named the census at rest as the guard. That was wrong. The gate
  confirms the contact records that it is handed and searches for
  nothing else, so no door asks it of a thin face
  (`work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).
- **`face_extent`: nothing guards it**, for the same reason. I read this
  one and did not run it. It differs from the rest in that it picks no
  direction: the area is unsigned, and a lower bound above zero is true
  of a sliver as well.

**What could still be built before the designers answer:**

1. `loop_orientation`, if its guard is completed first: two arcs whose
   circles stay within ε of each other between their crossings, and which
   both lie there, are one place, and refuse as an overlap. That is a
   distance that the simplicity pass has already decided
   (`carrier_circles_internal`). It would need the fuzz above again.
2. `face_extent`, if a true statement about a sliver's area is allowed to
   pass where today it is refused.

Two sites went to rows of their own, as agreed:
`a-volume-relation-is-held-against-epsilon-as-a-mean-thickness` and
`work/tesslie/the-planar-chart-frame-asks-for-area-and-not-for-a-plane.md`.
The census says of the second that it refuses thin faces that are real.
That was wrong: the row has the check.

## The profile's half is built (2026-12-23); the other sites stand

`loop_orientation` reads the sign of the area alone, and the simplicity
pass refuses the slivers that only the mean width had refused. They are
loops of two or three segments, where every pair is adjacent and no pair
reads the place opposite a segment, so `validate::judge_opposite` reads
it: a third corner on the segment opposite is a touch, and two arcs whose
middles meet are an overlap. `SliverLoop` stays for an area
of exactly zero, which a simple loop reaches only on coordinates far past
the session box (10⁵ m at ε = 1e-12). `chart_region`, the `props` signs,
`face_extent` and the rest of the census wait for the design.

**A valid profile now reaches `ring_run_turn`'s mean width.** The review
of PR 10043 found that loops 10 to 15ε thin extrude and revolve, and that
every Boolean on such a body then ends as `SelfCheck::RingWinding`, a
defect of the kernel. The design on PR 10034 takes that site in
its second unit. The same review found that a 15ε square, partly
revolved, refuses with "6 of the 6 rays aimed at its faces read
nothing".

## The design for the sites that stand (2026-12-23)

Weighed by three designers, who agree. What is Ev's to say is in `docs/DESIGN.md` `[topology.operators]` ("Which way a loop turns"). This section is what follows from it, and what was decided here.

**The reader.** One home, `crates/topo/src/loop_winding.rs`, asks a loop, or a run and the curve that closes it, in this order:

1. **Structure.** Drop each edge that the loop runs both ways, and each that it runs back along one an operation recorded as the same place. If nothing is left the loop encloses nothing, and an order that is still needed is the record's.
2. **A ray** in the face's surface (or its unrolled chart), aimed at an edge's middle from beyond the loop, each edge in turn, at a shallow angle to its normal as the shell's reader aims (`AIM_INCIDENCE`). A crossing within the band of a vertex counts half for each of its two edges, a ray along an edge reads nothing, and a crossing shallow to the ray spans the whole stretch where its edge is in band of the ray (`Crossings::push_span`). The first nonzero running count is the turn. A ray only *nominates* a pair: the pair's own distance decides whether the two are too close. Where one ray meets such a pair and another reads, the one that reads decides.
3. **The area's sign**, where no ray reads: its enclosure widened by a bound on what moving every point by less than ε can change (ε times the loop's length to first order, the rest bounded and not dropped: for a loop that does not cross itself, `ε·P + π·ε²` should be a bound, by Sz.-Nagy's inequality for parallel curves, which the builder checks; no factor on ε·P alone is one, as the volume door's builder found for a volume), and then read alone, as the volume door reads a claim (`a-volume-relation-is-held-against-epsilon-as-a-mean-thickness`). A strip reads from a little over 2ε.
4. Else a refusal that names two edges that such a movement could bring together, and their distance.

**Changed after the designers agreed** (Ev's question on PR 10034, 2026-12-23: why should a strip 5ε wide refuse?). They had step 3 ask that every two edges be definitely apart, which is ten times ε. That number asks whether two edges are one place, and not which way the loop turns: no movement within ε turns a 5ε strip over. **Owed by the builder:** that every loop whose edges are all definitely apart still reads. One designer found a mean width of at least half of Kε on every such polygon, which is well past the 2ε that is needed here. A loop of curved edges that close in like a cusp can have less, and there the ray has to read it at its wide end. Measured on `topo`'s and `profile`'s fast tests at main (2026-12-23, `f64`, 50,815 readings): 143 have a mean width between ε and Kε, 27 different loops, and the area alone reads every one, the narrowest at 1.16 times what it needs (2.75ε, two arcs 17ε around). If one is found that neither reads, "every two edges definitely apart" is proof enough too, and goes back in beside the area.

A tie (`PierceRingRecord::ties`) holds two germs' order at one vertex. It says nothing of where a run goes next, so it never answers for a run that structure has not brought down to the partner germ's own chord.

**The sites.**

| Site | What becomes of it |
|---|---|
| ring runs on a plane, `loop_holds_outer`, `merged_outline_ring`, the splitter's `loop_sense` | the reader |
| `certify_section_area`, `boolean::fate::ring_winding`, `sweep`'s `loop_turn` | copies of the sum: they go, and read the reader |
| check 6 | the reader. A turn that it cannot read refuses as undecided (Ev, PR 9726); two edges that touch are a touch, which tier 3 hands to the gate. Slabs exactly Kε thick read, so no fixture changes |
| `chart_island_winding`, `chart_side` | the reader, on the unrolled chart |
| `chart_region`'s orientation | deleted: the polygon is ordered by the face's sense and the carriers' agreement |
| `props`' signs | a flux reads no sign, and a hole is compared with its outer loop |
| `face_extent` | loses its band, and keeps its defect for an enclosure wholly below zero |
| `chart_region_area` | not a turn. Its own row: a shared area is proved by a stretch inside both faces that is longer than the band |

**The units, in order.**

1. **Structure first, in the ring lane.** A run that folds back is known by its edges, by keys, and not by a zero area or by an error's text. It waits on no answer, and is being built (`scalar/a-run-that-folds-back-is-known-by-its-edges`).
2. **The reader on a plane**, behind `loop_winding`'s two doors, which ring runs, `loop_holds_outer` and `merged_outline_ring` share.
3. **The other readers on a plane:** the section's one reading, `fate`, `contact`. The copies of the sum go. Then check 6's refusal.
4. **Charts:** the cylinder's and the cone's, then the spline face's.
5. **`chart_region`'s orientation goes.** It leans on check 6 having held the face's sense against its loops, so it follows 3 and 4, once every door of the census is shown to have run tier 3 on that body.
6. **`props`' signs and `face_extent`**, once the gate asks the embedding question (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), or check 9 reads a contact off a plane. Until then nothing else refuses a sliver there, nor a hole whose band has no width. The refusal that `props` gives a wall with a thin ring in it (`FaceRead::RingWinding`: "a solid's volume could not be computed …: a face's contribution is undecided") names no face, place or size, so whoever reads it cannot tell what to move. Whatever replaces the mean width there has to say which loop and how near.

**Found on the way, each with a row of its own:**

- `a-shells-role-inside-an-operation-falls-to-its-volume-where-two-faces-touch`: the reader of a shell's role may owe, inside an operation, the condition that the loop's reader has here;
- `whether-two-faces-share-an-area-is-held-against-epsilon-as-a-mean-width`: `chart_region_area`;
- `a-section-strip-thinner-than-epsilon-ends-the-boolean-as-a-defect`.

## The reader on a plane, measured (2026-12-23)

`crates/topo/src/loop_winding/turn.rs` reads the turn behind `loop_winding`'s planar doors, for the ring runs, `loop_holds_outer`, `merged_outline_ring`, the splitter's `loop_sense`, check 6 on a plane and the fate cut. The rest of unit 3 followed: its two sections are below.

Counted once, at `ed2ecfdbd8f`, by an instrument that is not in the tree: every loop that the fast suites of `topo` and `profile` read at ε 1e-9, by the old mean width and by the new reader. Of 53,245 readings 178 refused, none was read the other way, and 157 were read that the mean width held in band. Of the 178, 170 have no point ε off every edge, 5 cross themselves, and 3 are seen edge-on, on a face planted across its loop. The area alone reads every loop that the reader reads there. The point is for thin tails and wedges, which the suites' own bodies do not hold.

An equilateral triangle of side 3.4ε refuses: its centre is 0.98ε from its edges, so a movement within ε takes its turn away (`turn.rs`, "What is asked"). The points moved are all of the loop's and not its corners alone, so an edge may bend.

What is refused beyond the rule is a loop whose point the search misses (`work/scalar/the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge.md`).

## The reader on a cylinder's wall, measured (2026-12-24)

Of unit 4, the cylinder is done: `chord_join::chart_island_region` hands an island on a cylinder's wall to the reader of a loop's turn, on the wall unrolled in metres (`crates/topo/src/loop_winding/wall.rs`), and `chart_island_winding` and its mean width are gone. The spline face's `chart_side` still stands.

**Which bodies ask it.** Not a bar standing *through* a pipe. A plane's germ inside a cylinder's face rides the carried section, and that island is read by its path (`a-thin-prism-through-a-pipe-refuses-its-ring-by-the-path-readers-end-readings`). An island asks this reader where the bar's end is *on* the wall, its germs along the end's own conic edges: a foot, or a plug, met with its pipe again.

**A body 5ε wide cannot be had.** An end edge under 10ε refuses at construction, and a neck under 10ε at rest. The nearest are prisms on a thin triangle, of 11 to 24ε across the base and 40ε to 1e-2 long, whose mean width is 6 to 12ε.

Counted once (2026-12-24, before the closing was laid on its plane), with an instrument that is not in the tree, over feet and plugs of 57 cross-sections (a square, a tilted square, a triangle, strips of 15, 30 and 100ε, and those wedges), each met with its pipe both ways round, at ε 1e-6, 1e-9 and 1e-12. Of 176 readings the mean width read 96 and refused 80. The reader reads all 176, none the other way. Each body was followed to its verdict at rest and by volume, and the 80 are:

- 26 answers that now stand, with every tier passed and the volume right: `pipe ∩ plug` for the six or seven wedges at each ε that the mean width refused, and for one of them, at 1e-9 and 1e-12, both unions and the difference as well;
- 54 unions and differences that are refused later: the wall that they keep has the thin ring in it, and `props` cannot compute its volume (`FaceRead::RingWinding`, a mean width; unit 6). It is a typed refusal, and no kernel defect;
- no answer that stood before has changed.

Most of the thinner wedges get no foot or plug at all: the bar that would make one stands through the pipe, and is refused by the path reader first.

Timed on the same day: one reading takes 171 µs where the mean width took 95 (medians in an unoptimized build, 32 islands that both read), and 194 against 90 on the islands that the mean width refused. An island that the reader itself refuses takes some 44 ms there, for the search.

## Unit 3, first half: the section and the contact cap ask the reader (2026-12-24)

**Built**, PR 10664. `certify_section_area` and the contact
cap's `loop_turn` are gone. The splitter's join decides nothing by a
section's turn, so it asks topology alone what a section bounds, and its
later stages ask the reader, as they did. The cap asks the reader through
`Construct::planar_loop_winding`. Unit 3's other half is
the section below. **What stands** after both is units 4 to 6, which
neither touches. Of unit 4 the cylinder is done too, in the section above.

A section that is a strip `w` wide, at `f64`, alike at ε 1e-6, 1e-9 and
1.37e-12 but where said. The corner is a brick's between two roofs (three
segments), the edge a cylinder's sharp one under one roof (a segment and an
arc), and the wall a thin one with a round side:

| strip | before: the section and the split | the section | the split |
|---|---|---|---|
| corner, 1.5ε | a kernel defect, `DegenerateSection` | which way the loop turns is undecided | the same |
| corner, 2.5ε, 5ε | refused, mean width | measured | refused: two faces of the thin piece on one plane |
| corner, 9ε, 12ε | refused, mean width | measured | cut, both pieces valid at rest |
| edge, 1.5ε | refused, mean width | which way the loop turns is undecided | the same |
| edge, 2.5ε to 9ε | refused, mean width | measured | refused: two edges of a piece that meet at a vertex |
| edge, 12ε | refused, mean width | measured | refused: the sign of a volume of 1e-17 m³, and move the plane; cut at ε 1e-6 |
| wall, 12ε | refused, mean width | measured | cut, both pieces valid at rest |

So the reader's 2ε is what a section query is refused by, and what the split
refuses past it is a thing asked of the thin *body* that it makes. The
Booleans of the cut pieces keep the operands' volume wherever they build, and
none ends as a defect.

## What check 6 passed unread, measured (2026-12-24)

Check 6 on a plane now refuses a turn that it does not read (`ValidationError::LoopTurnUndecided`). It is unit 3's other half.

Counted before it was built, by an instrument that is not in the tree, on main at `5bda9cfde`: every loop of a planar face that the arm read in the fast suites of `topo`, `sweep`, `verbs`, `editor-core`, `step-import` and `step-export` (13,464 tests, about 260,000 loops), at ε 1e-6, 1e-9 and 1.37e-12, the least that is admitted. The three runs have the same bodies.

| Answer | Bodies that passed | What becomes of them |
|---|---|---|
| `Together`, a slit | 10 tests of a keel (2 of `editor-core`, 8 of `topo`), each an inner ring of two edges in one place, 0 to 2e-16 m apart | they pass: the whole of every edge of a slit lies along others that run the other way, in overlaps that tier 3 hands to the gate, which asks a record of each |
| `Together`, thin | one, the hair of `a_hair_is_not_held_within_a_multiple_of_its_area`: a tetrahedron a few ε across, four faces, gaps of 0.79ε to 1.2ε | it refuses, and its row now measures it with no gate |
| `Thin`, `Crosses`, `Uncertified`, `Undescribed` | none | they refuse; an undescribed loop is tier 2's |
| `EnclosesNothing` | none but loops of one point, which tier 2 refuses | a loop that runs each edge both ways refuses |

The slow suites, met later and only in part, add to that:

- slits of four and eight edges, and on arcs, which pass as the others do;
- a pillow of two described faces, refused already for other reasons, whose plane face has its two edges along one segment (`Together`), and the same body split, with a circle that its plane sees edge-on (`Thin`). `euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it` says what each is refused for.

What the refusal reaches beyond its purpose, and where each is kept: a thin face with a point that the search misses (`the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge.md`), and a wide loop beside a torus's pinch (`a-loop-on-an-oval-beside-its-pinch-is-refused-as-thin-by-its-area.md`). A slit on a spiric, spline or periodic edge refuses too, and `TiedVertexUnread` refuses the one on a spline at its tips whatever check 6 says.

## The spline face's side, measured (2026-12-24)

`crates/topo/src/spline_trim/side.rs` reads which side of a spline face its
loops bound, for check 6 and for `loops_bound_a_region`. It asks the loops'
winding round a point that every edge stands clear of in space, and
`crates/topo/src/clear_point.rs` searches for the point. The proof of what
"clear" has to be is in the module docs. `chart_side` reads no width, and
`Tiling`, `winding_refined` and `LoopWindingRead` are gone, the last with
its last asker, since PR 10675 took the cylinder's chart off it.

Counted by an instrument that is not in the tree, over the fast suites of
`topo`, `sweep`, `verbs`, `editor-core`, `step-import` and `step-export`:
every face that check 6 asked `chart_side` about, before (at `8c8754a71`)
and after (at `419eb10026`). It is the same at ε 1e-9 and 1e-6.

| | faces |
|---|---|
| alike, answers and refusals | 993 |
| read now, and not before | 5 (4 `Undecided`, 1 `Thin`) |
| read before, and `NoOneRegion` now | 2 |
| read the other way | none |
| in tests that came since, all read | 11 |

| per face | before: median, worst | after |
|---|---|---|
| `f64`, ε 1e-9 | 114 µs, 41 ms | 106 µs, 5.2 ms |
| `f64`, ε 1e-6 | 114 µs, 25 ms | 110 µs, 6.4 ms |
| `Interval`, ε 1e-9 | 425 µs, 24 ms | 327 µs, 0.8 ms |
| `Interval`, ε 1e-6 | 435 µs, 14 ms | 390 µs, 0.8 ms |

The two that bound no one region are `one_region_on_a_spline_sheet`'s
`a_window_wound_as_the_outline_refuses_as_wound_with_the_face` (the loops
wind twice round a point of the window) and
`a_window_off_the_face_refuses_as_outside` (the ring stands outside the
outline, and is wound the other way). Both bodies are refused by name, as
they were.

**What costs most is a refusal**, since the whole search runs. A flat face
of `n` straight edges, at opt 2 and ε 1e-9:

| edges | read, `f64` and `Interval` | refused |
|---|---|---|
| 4 | 0.05 ms, 0.2 ms | 5 ms, 24 ms |
| 64 | 0.8 ms, 3 ms | 26 ms, 106 ms |
| 256 | 5.3 ms, 14 ms | 62 ms, 189 ms |
| 1,024 | 16 ms, 32 ms | 145 ms, 299 ms |

A face that only its corners make wide pays nearly the refusal's price: a
gear of 128 teeth reads in 67 ms and 135 ms.

**Unread, and passed by check 6 until it refused them:** 48 readings at each ε. 38 are of
faces whose rows do not lift, 4 of faces with no outline, 4 of faces whose
windings do not sum to zero, and 2 of the two faces above. 47 of them are on
bodies that another check refuses. The last is a scaffold whose outline is
one point (`validate::offset_fit_door_rows::the_f64_door_re_derives_the_approx_face`),
which tier 2 refuses. So no sound body in these suites holds a face whose
side is not read.

## Check 6 refuses a spline face whose side is not read (2026-12-25)

`ValidationError::SplineSideUnread` holds the face and why
(`topo::SplineSideWhy`): no clear point found, loops that bound no one
region, a cap met, loops that do not lift, or a chain that does not close.
What passes unread is what another check refuses (an outline of one point,
tier 2's; a face with no surface yet, check 1's) and loops that encode no
side (`Unencoded`).

Counted again with the refusal in, over the same suites (13,935 tests, ε 1e-9
and 1e-6 alike): 1,762 readings, 57 of them unread. 53 refuse, each on a body
that another check refuses too. The other 4 are one-point outlines, of which
one is on a body that passes tier 3, as it did, and that tier 2 refuses. So
no body is refused for this alone. Six rows that list a refused body's
findings gained this one, three of them slow.

## A chart region is ordered by its face's sense (2026-12-25)

Unit 5. `ChartRegionRead::Orientation` and `DegenerateLoop` are gone.
`ScaledFace::build` (`crates/topo/src/chart_region.rs`) turns an outline by
the face's sense, which for the second of two planes is told by how Door 1
read the two to face each other (`CarrierPremise` holds it). The area checks
the order against the loop reader's own bound (`turn_of_polygon`, 2ε times
the outline's length) and never chooses it: past the bound the other way it
refuses, `SenseInverted`, and within it the face goes on and no area is
certified of it. A ring gives its `|2A|`, whatever its sign.

**What stands of this row** is unit 6: every side and hole that `props` reads
is still a mean width (`geom_brep`'s `props::curved::mean_width_side`), check
6's reading of a cylinder, cone, sphere or torus face among them. It waits on
the at-rest gate's embedding question.

### Unit 5, where it stands (2026-12-25, for whoever takes it on)

Branch `scalar/chart-regions-are-ordered-by-the-faces-sense`, with PR 11121
(`scalar/the-rest-of-a-torus-is-no-chart-region`) merged in. No PR yet. The
brief is `briefs/chart-regions-are-ordered-by-the-faces-sense.md` on
`scalar/briefs`. This section goes before the PR is sent.

**Decided.**

- The sense orders the outline, and the area only checks it. A sign check
  never chooses the order.
- An outline too thin to check goes on, no area is certified of it, and the
  pair ends in the refusal that it has already. The PR's body names which.
- `CarrierPremise` holds the facing in both arms (`Decided`, `InBand`): the
  second plane is ordered by how Door 1 read the two to face each other, and
  every other second face by its own sense.
- A ring gives `|2A|` and its perimeter whatever its sign: a ring of the
  other sign is no defect that is named here.
- On a closed surface a loop against the sense is the rest and is sound
  (`RestOfSurface`, PR 11121). `SenseInverted` is for the open surfaces.
- `ChartRegionRead::Area` and `CylinderBandArea` do not change, and no refusal
  becomes a claimed `Empty`.

**Built.** `SenseInverted` in place of `DegenerateLoop`;
`ChartRegionRead::Orientation` gone; `turn_of_polygon`
(`loop_winding/turn.rs`); `Facing`; `FaceUv.sense`; five rows in
`crates/topo/src/chart_region_order_rows.rs`; the fixtures whose senses were
wrong; the docs.

**Open: one choice.** On a closed surface a turn that does not decide may be a
sliver's or all but a sliver's. Read on, the second could be called `Empty`
against a face that lies in it, so it has to refuse. The branch refuses
`RestOfSurface` for now, whose sentence says that the face *is* the rest, which
is not known there. It wants a refusal that says that the turn is undecided:
main's `DegenerateLoop`, kept for this one case, says it. A row goes with it (a
strip a few ε wide on a torus, under both senses).

**Not done.**

- The five rows, the mutants and the suites on the merged branch.
- The census's verdicts over the fast suites of `topo`, `sweep` and
  `editor-core`, before and after, at ε 1e-9 and 1e-6, each mover named.
- The table of doors (door, what has held the sense by then, what a wrong
  sense would do), in the PR's body.
- Rows on whole bodies: a trim strip a few ε wide whose contact refused and is
  read now, and the same strip under a turned sense, which refuses by name.
- `tools/k-lint/tests/predicate_roster.rs`, the demos' clippy, the gates, the
  doc gate, `editor-core`'s parity rows and `revalue`'s slow rows, since
  decisions are asked less often.
- To say in the body: a thin outline that refuses `Escalated` on
  `ChartRegionRead::Area` with a decided sign can start `area_deduced`
  (`shared_interior`), which then asks `face_interiors_meet`.
