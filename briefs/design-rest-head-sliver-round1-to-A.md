# Round 1 to designer A: a rest's head that stops short beside a thin sliver

You are designer A. Below is designer B's first report, verbatim. Read
it against your own first report. Then send the orchestrator
(`session_018u3gVFQSECnnYvnvggrF2a`, `send_message` of the
`claude-code-remote` MCP server) a round-1 report, first line
`REST-HEAD-SLIVER R1 A`, ≤80 lines:

- What moved you, and what did not; whether B answers any argument of
  yours, and whether you answer any of B's.
- Your recommended final state now, stated whole (it may be the same).
- On the two points where the reports differ, say plainly where you
  stand:
  1. **Reach.** One report decides a piece's feet *inside* the face's
     trim; the other also reads a piece against a *boundary edge's
     carrier* (dimension 1, curved pieces or curved edges), with a
     measured EMBEDCORNER case whose feet lie on the boundary edge.
     Does your final state decide that case, and how?
  2. **The spelling of the inside test.** A capsule cover in
     `cell_region` (a segment plus a reach, cleared of each stop by a
     segment-to-stop floor), against the piece's own distance to each
     stop exceeding its height plus the stop's error. Are these one
     reading or two, and which is the final state?
- Whether this is a question for Ev at all, and if the sibling trim-floor
  row (built now on `embed/rest-trim-bound`) should be the same
  placement of a piece's feet with three outcomes.

Same rules as before: work alone, name no model, push nothing except to
your probe branch.

---


## Recommendation (likely)
Keep the two levels (PR 9619) and the head's place; change what the head's arm asks and what the region reading can be asked.
1. **One region reading for any connected set of a face's carrier, read on that set's own cover.** `topo::cell_region` today answers "is this chart rectangle in the face" with step 1 deciding each stop clear of a *round ball about the cell's centre* (`Ball::holding`, `clear_of_boundary`). Generalise its subject from "a chart rectangle" to "a connected patch of the carrier, given by a cover and a station", the cover today a **capsule** (a segment plus a reach; the ball is a capsule of zero length). A chart cell names its capsule as today (centre, enclosure's reach). A piece of an edge names the **foot set** of the piece on the other face's carrier: the segment between its ends' feet, plus a reach bounding how far the feet of its other points stray from that segment (zero for a straight piece over a plane). Step 1 asks each stop its distance to the capsule (segment-to-stop floor, less the reach) past the stop's certified error; step 2 places one station, unchanged.
2. **The head's arm becomes one pointwise reading, for every edge kind and every carrier with a foot in closed form**: a piece is within `head_level` where (a) its foot set is decided `Inside` the face by that reading, and (b) the enclosure of the piece's distance to the carrier is within the level (and below the carrier's reach, so the foot map is continuous and the foot set connected). Then for each point q of the piece, d(q, face) ≤ |q − foot(q)| ≤ level, because foot(q) is a point of the face. No convexity is needed, so the arm is not limited to straight pieces. The vertex/boundary-edge arms stay (they decide the stretch at the shared end, where the feet meet the shared edge); the Lipschitz arm stays as the last stage. The axis-box plane-cell arm goes.
3. **A head stopped by its budget refuses as a budget stop, naming the edge and the head, never as `InBand`/`Sliver`.** Today `Within { stop: Some(RunStop::Cuts) }` is dropped by `split`, the rest is asked from a point still in the band, and the body is told it has a "genuine semantic sliver" (`EngineRefusal::Sliver`'s doc: "refinement cannot move it out") when refinement of the head could. That is a false verdict type regardless of (1)–(2), and is what lets this mechanism masquerade as a geometric finding.

## Premise check (§1)
- **The brief's diagnosis is right but stops one level short.** It is not only that the cell region cannot decide a thin box; the head asks a question it does not need. The plane arm asks whether the *axis-aligned chart box spanning the two feet* is Inside (`piece_within`, the `region.ask(w, (w.cell_on)(u, v))` arm), which is (i) a larger set than the feet segment, by the chart's orientation, and (ii) then answered by a ball whose radius is half the box's length. Each loses separately:
  - (ii) is the measured failure: clearance ≈ 0.001·t, ball reach ≈ Δt/2, so pieces of order 0.001–0.002·t; the brief's 5.6e3 to 0.0029 and 1e4 to 0.22 match pieces of ≈ 0.001·t (ln(0.22/1.1e-5)/0.001 ≈ 9.9e3).
  - (i) is latent and worse: if P's chart axes were turned 45° to `P0P1`, the box spanning the feet would straddle `P0P1` at every length, so no piece past the boundary-edge arm's 1.1e-5 decides at any budget. Whether a valid body certifies then depends on how a plane's chart is oriented, which is not something the user wrote ([intrinsic]). (likely; not run.)
- **Under the recommendation the taper's head costs O(log) cuts**, not O(1/angle): a piece [t0, t1] past ≈1.1e-5 decides whole once its feet segment clears `P0P1` by its error, i.e. 0.001·t0 > the stop's certified error, at any t1 while 5e-8·t1 ≤ 1.1e-8. The bisection then only walks in toward the shared end (≈14 halvings to 1.1e-5) and toward the leave (to the parameter floor, ≈50), well under 4096. The rest starts within ε/5e-8 ≈ 0.02 of the true leave in parameter, i.e. inside PR 9619's ε window. (likely; arithmetic, not run.)
- **"Is reading the head piece by piece the right shape?"** Yes: the piecewise reading is the general form and its cost is fine once each arm's resolution scales with the set's real clearance instead of with the piece's length. A closed-form head per kind pair would be a second method per arm for no gain.
- **The EMBEDCORNER 52/136 `Sliver`s are probably this mechanism, possibly worse.** Their edges at fillet line–arc junctions include *arcs*; today's plane-cell, boundary-edge and station arms are taken only `if carrier.as_line()`, so a curved head is decided only by the Lipschitz arm with the curved-edge foot point (pieces ≈ 2 levels long, ≈ 8e-5 of edge for 4096 cuts). Recommendation (2) covers curved pieces (reach = foot curve's deviation from its chord). **Unverified**; the probe that tells: under the trial wiring `c4894d83d8`, record each `Sliver`'s heads' `Within.stop` and the edge's carrier kind. `Cuts` there = this mechanism; `Floor`/`None` with the rest in band = something else (a genuine near-touch or the trim-only sibling blocker).
- **Not a fork on the two-level principle**: nothing here touches Ev's PR 9619 ruling. It is a defect in today's means, with one real choice in it (where the "is this set in the face" question lives, A1 below).

## Ratified text (§2)
Nothing ratified needs changing; the ratified text already asks for this.
- `[one-way.readings]`: "Every bound on where the entity is (a box…, a distance range from … a line, a ball) is a method on the cover … a tighter construction is written into the arm, never at a reader." The ball is a cover method; the capsule is a tighter construction for a thin patch, written into the region reading, and the head (a reader) stops building its own axis box. I did not run `git log -S` on this paragraph; do so before citing it as Ev's.
- `cell_region.rs`'s own doc already states the anisotropy principle for the *stop* side: "An edge's 3-D box is never read: a long diagonal edge's box covers every cell beside it." The recommendation applies the same rule to the *patch* side.
- `crates/topo/README.md`'s module-map row ("the cell's ball clears each stop") describes the means and is re-worded with the code.

## The answers as final states
**R (recommended): one region reading over capsule-covered patches; head arm = feet Inside + height; budget stop typed as budget.**
- True after: whether a head decides depends on the edge's real clearance from the trim and on its height, never on the chart's axes or the piece's length/width ratio; one reading answers "is this connected set of the carrier in the face" for walk cells and edge feet alike; curved edges and curved carriers get the same arm; a refusal says `Sliver` only when the rest really reads in the band from a head that finished.
- Side benefit: walk cells on a plane that are long beside a straight stop also decide earlier (a plane cell's patch is an exact parallelogram; a capsule about its long axis is never looser than today's ball).
- Leaves possible: stops whose segment-to-stop floor is coarse (spline stops, read by cover then piece by piece as `arc_distance_floor` does today) decide later; an edge running within the stop's certified error of the trim for a long way still refuses, as a budget stop, correctly.
- Cost note (not ranked): segment-to-line is closed form; segment-to-circle/ellipse/spline floors need new arms in `containment::arc_distance_floor`. Reversible: the capsule's length can be set to zero and nothing else changes.
- Worked example (taper): piece [2e-5, 0.2]. Feet segment from (2e-5, 2e-8) to (0.2, 2e-4) in P's plane; nearest stop `P0P1` at 2e-8 > its certified error; the other stops ≥ 0.8 away; station at the feet's midpoint placed `In`. Height enclosure ≤ 5e-8·0.2 = 1e-8 ≤ 1.1e-8. Decided in one piece; today ≈ 9e3 (ln(1e4)/0.001).

**A1: the head asks a segment-in-face test of its own (segment vs each stop, plus a station), leaving `cell_region` as is.** Same numbers on the taper. Lost: a second predicate for "this set is in the face" beside the cell region, which can decide differently from it inside the band ([one-way.readings] "One"); it would also re-derive the stop errors and placement band `cell_region` owns.

**A2: an anisotropic cell (step 1 reads the rectangle's image, not a ball) and keep the head's axis box.** Fixes (ii) only; the head still asks a chart-oriented box, so (i) stands. Its gain for the walk is subsumed by R.

**A3: corner sectors** (the prototype removed in `c4894d83d8`: a triangle at a vertex where two straight edges meet, its centroid placed In). Lost: a special case (plane, two straight edges, a vertex), it carried an uncertified slack, and it reaches neither curved stops nor curved edges (EMBEDCORNER).

**A4: a bigger or angle-scaled `RUN_CUTS`.** Lost: cost ∝ 1/angle, unbounded as the angle shrinks, and a budget scaled by geometry is a length gate on the verdict.

**A5: change the two-level reading or where the head ends** (start the rest where the head stopped and accept a start in the band, or cut by an uncertified search). Lost: re-litigates PR 9619, and an uncertified head can hide a rise-and-return (the neck prism at 0.5 band) before the cut.

**A6: only retype the refusal (item 3 alone).** Necessary and honest, not sufficient: valid bodies still refuse, now as budget stops, and the rest ask still cannot be wired.

## For the orchestrator
- Item 3 is a defect independent of the fork and should be filed/built regardless: `part_distance::split` drops `Within.stop`; a `Cuts` stop must reach the ask's refusal (a budget arm naming the edge, face and reached parameter), not be read as `InBand`. Also check a `Floor` stop far before the leave, which should refuse the same way.
- The chart-orientation dependence (i) is my inference from the code (`piece_within`'s box spans `f0`, `f1` in `(u, v)`); probe: the taper with P's chart turned 45°, read the head's reach (expect ≈ 1.1e-5 today).
- The sibling blocker "a rest parted from the other face only through its trim" (proposing a boundary-distance lower bound for a plane face) is the from-below twin of this from-above reading; build the capsule-to-stop floor once and have both read it.
- Not checked: whether `Surface::foot` is closed-form for every carrier the EMBEDCORNER faces use (`foot_uv` returns `None` otherwise; then (2) does not apply there and the Lipschitz arm remains); the stops' certified errors on the polyhedron fixtures (if one is "the band", the taper's window between the boundary-edge arm's 1.1e-5 and 0.001·t > 1e-8 is narrow but nonempty).
- I read no other designer's work, ran no build, and pushed no branch.
