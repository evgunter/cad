# Designer B report: the reach the section value reads a pair at

## Recommendation (likely)

**Read each surface pair's section over the region that pair's faces consume, and hold that region as a cover, not a ball.** The table stays keyed by surface pair. A pair's reach is the hull, over the face pairs the glue door reads on that surface pair, of where each face pair's covers meet, padded by the band as `meet_within` pads today. It is passed into the value as `Reach::Region(cover)`. Each arm reads the bound it needs off that cover: plane × cone its axial window from the apex, a placement test its ball. Every consumer of the pair reads this one value: the guard, the germ mint, the join's ordering and the plane-wall chord lane.

What retires: `join::pair_at_the_face`, `face_line_pair`, `on_one_line`, `held_off_the_value` and its branches in `face_pair_straight`, `germ_branch`'s pick and `rides_carried`.

The rule behind it is the ratified lever rule: "The consumed extent (`geom_brep::Reach`) is the region a verdict is used over … built only from the geometry consumed (… the meet of two faces, each as its cover)", and "A verdict used over more or less reads what it is used over" (`crates/geom-core/README.md`, Levers and extents).

The per-operation ball breaks that rule for the virtual-apex class. It refuses, or classifies a hyperbola, on a difference that lies wholly off every face: whether the section has a node at an apex that no face holds. That is a decision on something that does not matter to the answer (`[intrinsic.contingent]`), and a sliver refusal where no consumed point sees the two readings differ (`[intrinsic.no-guess]`).

## Premise check

1. "What a pose reading takes as its domain (a ball today)" is half right. `PlaneConePose::decide` and the value's other arms take an `ExtentBall` (cones.rs, door_value.rs, conic_pairs.rs). But the closed form under them already takes a non-ball reach: `intersect::plane_cone_section_read(…, reach: &Reach, …)`. `Reach` has `Face` and `Region(Cover)` arms, and `pair_bound` reads `reach.generator_lever` (the axial window from the apex). The "apex-anchored axial window" the item asks for exists. The defect is that the region reaches the value only as its ball: `glue::section_door` builds the region as a cover, then collapses it in `cover::meet_within` → `ExtentBall::of_cover_within`. `[one-way.readings]` (DESIGN, ratified) already requires that "every bound on where the entity is (a box …, a support along a direction, … a ball) is a method on the cover". Storing the ball is a stored bound, so the domain half of the question is code catching up to ratified text. No C3 domain rule needs inventing.
2. Holding the region as a cover is necessary but not enough. It fixes `frustum ∪ box` (the operand hull's axial range starts at the near rim). It does not fix a virtual apex inside an operand's convex hull. Example: a countersunk hole (90°, rim radius R) in a plate thicker than R, cut by a section plane through the hole's axis. The apex is in the void below the countersink, inside the plate's hull. The countersink face's own window excludes it. So the per-pair reach is the load-bearing half (likely).
3. The question is the value's, not plane × cone's alone (likely): the parallel-cones door reads the same closed form over the region ball (`door_value::parallel` calls `plane_cone_section_read(…, &Reach::Ball(region), …)`); the cone pairs lever every clause from the apex across the region (`cones.rs`, `region.lever_from(apex)`); plane × cylinder and cylinder × cylinder lever tilts over the region, where an over-long lever can turn a parallel-lines stand-in into an in-band refusal, but no row of that is measured. Plane × cone is where it bites: its open conic has no carrier, and the cone's natural window (from the apex) is a shape no ball represents.
4. There are three readings of one face pair today, not two. Besides the table (region ball) and `pair_at_the_face` (face reach), the boolean's plane-wall chords call `chord_join::section_case` from `chord_join::bool_planar_chord_spec`. It reads plane × cone, cylinder and torus at the chord's own reach, levered from its base vertex.

## Ratified text to change

- `crates/geom-brep/README.md`, C3, the bullet "What is searched is always bounded". Today: "searched in a ball that holds their whole section where the pose gives one, cut by one region for the whole operation. So two faces on one carrier get one answer." Proposed principle: the ball is cut by the region that pair's faces consume, the hull of their covers' meets. So two faces on one carrier still get one answer, and no verdict is read over geometry no face of the pair consumes. Marked as current means: the region is held as a cover, and its ball is one bound of it.
- Provenance: the wording is from the condensation in PR 9945 (agent-written, merged by Ev 2026-12-23). The decision is `[ev]` PR 6127 (2026-10-31). Its designers rejected "a per-pair region … the box of all faces on each carrier, intersected" because "a value keyed by surface pair must not change when a face on that carrier is split or trimmed". Ev wrote "1. sure, i think this makes sense" and "your recommendation for the last thing sounds good". So the change waits for Ev.
- Why that reason does not hold (likely): the table is read once at the door, before any split, and never re-read in the operation; the per-operation region is the meet of the operands' hulls, so it also changes when any face is trimmed or moved; under a split, both regions change only by cover slack; the per-operation region's one extra property, being the same for every surface pair, serves no consumer; 6127's worked case (two 1 m rods, 1e-7 rad apart) argues against levering at the radius, and the face-pair meet is about 1 m long too and reads them crossing.
- The conflict in spirit is between C3/6127 (one region per operation) and Levers and extents (a verdict reads what it is used over), the later text (`[ev]` margin-scale redesign of 2026-11-02, commit `31576a6c6e`). I lean towards changing C3.
- No change to `[one-way.readings]` or Levers and extents. Code docs that move with the build: `pair_section`'s `region` doc, `plane_cone.rs` and the `section_table.rs` module docs.

## The answers as final states

**U, recommended: per surface pair, over its faces' consumed cover.** One reading per surface pair per operation; its reach holds every consumer's points, so a Zero stand-in is sound for each of them; held section and join ordering are the same value; carrier facts (coincidence rows, apex on plane, conic type) stay one answer per carrier pair. It leaves possible: a face pair far from the apex reads the near-apex truth when another face on the same carriers consumes near it; that costs nothing material (if unbuildable, the near face pair refuses anyway; if buildable, both build it). Consequence: every pair arm reads `Reach::Region`, including the sphere and torus pairs, which today ignore the region despite C3's "cut by". The door gains a pass that collects each surface pair's hull before reading. Reversible: the reach is built in one place.

**F: key the table by face pair, each read at its own meet.** Same outcomes on the measured rows. It breaks one-reading-per-key semantics: two face pairs on one carrier pair can decide a levered coincidence (coaxiality) differently, so the body would carry the relation for some faces of those carriers and not others; adjacent faces on one carrier can switch representation at their shared edge. Loses to U.

**C: keep one region per operation, held as a cover.** Keeps 6127 literally and fixes the box-face rows. Leaves the countersink case (premise 2) refusing. Worth landing as part of U, not instead of it.

**M: the value holds the pose's reach-free data, with a method that re-decides the stand-in at each consumer's reach.** Today's workaround moved into geom-brep. Two consumers with different reaches still decide the stand-in twice; C5's "the pose is decided once, before any curve is made" becomes false. Loses.

**S: status quo.** Three readings of one face pair; the held value tells the guard and coincidence rows "hyperbola" or "refusal" while the join builds a line pair. Loses.

**Not an alternative: carry open conics.** Complementary: it would build the hyperbola the region reads, but not remove the region's in-band `ApexStandOff` refusal. Under U it is what a face that really consumes the hyperbola still needs.

## Worked example

A frustum on a cone of half-angle 45°, virtual apex A at axial 0, face spanning axial [h₀, h₁] with h₀ > 0. A box face's plane holds a direction along the axis (D = sin α) and stands δ = 0.9ε from A. Over the region ball, which holds A: the window contains 0, so ρ = 0 in `pair_bound`; the bound is about |δ|/D ≈ 1.27ε, in band: `ApexStandOff`, or a hyperbola past K·ε. Under U: the window is the meet's [≈h₀, ≈h₁], so ρ = h₀/cos α exceeds the far start; the bound is Zero, the reading is the line pair, its generators cut to the window, and A, outside the cover, lists no node. This is what `pair_at_the_face` returns today, now held.

## Confidence
Recommendation U: likely. The region ball reads a difference off every face: likely. The cover form is code catching up to `[one-way.readings]`: sure. C alone misses an apex inside an operand hull: likely (reasoned, not run). 6127's split/trim reason does not separate the two regions: likely. Other pair kinds share the class: likely for the parallel-cones door; unsure elsewhere.

## For the orchestrator
- Errors in the brief: `cone_face_reach` is in `crates/topo/src/cover.rs`; the item's "PlaneConePose takes a ball … a window that is not a ball is C3's domain" overstates, per premise 1.
- Not checked: built and ran nothing. That the meet of the two face covers excludes the apex in all three named rows is inferred from `pair_at_the_face` reading the same windows. How the interior-loop guard treats cut ends on a per-pair boundary: U must keep the band pad so that cut ends stay off the faces.
- Defect off the question: `chord_join::bool_planar_chord_spec`'s reading at the chord's reach is a separate reading of a held pair; it belongs in this item's scope, or as a sibling issue.
- The `[ev]` PR changes the one C3 bullet and leans on Levers and extents and `[one-way.readings]`.
