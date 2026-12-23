REPORT C: a-loops-direction

## 1. Recommendation

**The geometry determines a loop's direction when the loop goes round some point that stands clear of all of it. The kernel finds such a point, reads which way the loop turns about it, and holds the width there against ε. Where there is no such point, no direction is read from the geometry: only the record of a coincidence already decided may give one, and otherwise the operation refuses.** (`likely` overall; `sure` that the sign it reads is right.)

Terms. *Loop*: a loop, or a run of one closed by its chord. *Clear point* of a loop: a point off the loop that it winds round. *Width at that point*: twice the point's distance to the loop, i.e. the diameter of the disc about it. *Undetermined*: no clear point was found whose width is definitely above ε (over Kε = 1e-8 at defaults).

Why this is right:
- **It asks what is meant.** If every point of a loop moves by less than d, its winding number about a point at distance d cannot change. So a clear point is a proof that no movement within ε reverses the loop. (`sure`: elementary.)
- **It measures a distance that ε is about.** The width is a length between opposite sides, the same kind of number as the census's pair test, so "too thin" means one thing in an operation and at rest. Twice the distance follows the ratified reading that depth is the pair test at twice the threshold (PR 4690).
- **`loop_winding`'s own argument already claims it**: "the distance the boundary would have to move to sweep the enclosed region away". That is the clear point's distance. `2A/P` is an average, and understates it.
- **There is precedent.** `[coincidence.booleans]` reads a shell's role from a ray aimed at one of its faces, not from its volume. This is the planar case of that move.

The winding number is an integer; the only measured verdict is the width. Nothing decides on the sign of an area.

**The order the kernel asks in:**
1. **Topology.** Edges that the loop runs out and back over are dropped (as `surface_boundary::chart_image` and `splitting::join`'s `Tree` do today). If nothing is left, the loop bounds nothing.
2. **Geometry.** A clear point decides, even where a tie or a slit is also recorded.
3. **Record.** With no clear point, a tied germ's order (`tie_winding`), then a glued slit's (`glued_slit_roles`).
4. **Refusal**, typed. Zero and in-band are one answer here, with one recourse: widen the region. A smaller ε is offered only when the width found is one that it would decide.

**How a clear point is found** (today's means). From each edge's midpoint, go along the inward normal to the next crossing of the loop and take the middle of that gap; do the same from the foot of each vertex on each edge. `stands::across_edges` already does the first. The search runs at `f64` and is untrusted; the distance and the turn are certified at the scalar (`[scalars]`). The turn about the point needs no closed form: halve an edge until its hull excludes the point, then its turn is its chord's angle. So the rule covers every carrier, where the area sum refuses spirics and splines.

**Curved faces.** Distance is read in space, the turn in the unrolled chart. Where a boundary goes round a closed direction (a cylinder band), the turn is replaced by the signed crossings of a path from the point to the chart's end. A sphere face with one loop keeps its pole reading. (`likely`; not prototyped.)

**What it leaves possible that should not be:**
- A clear point may exist and be missed. That costs a refusal, never a wrong direction. Against 64 stations per edge on random star polygons, midpoints alone found at least 0.50 of the best width (median 0.92), and with vertex feet at least 0.58. Splitting an edge changes the candidates, so near the threshold it can change an answer to a refusal, but never one direction to the other.
- A loop that crosses itself, with lobes turning opposite ways, gets the direction of whichever lobe is asked. It has none. That is a crossing, for the check that finds crossings; `2A/P` misses it too.

## 2. Premise check

- **The premise holds** (`sure`). A mean width is no distance, and it refuses real regions: a 1 m tail 0.3ε wide with a square lobe 1e-6 m across has a mean width of 0.301ε. It reads "encloses nothing" beside a lobe 1000ε wide.
- **"A zero means the run encloses nothing" is false in the tree today.** In a partial run of topo's slow tests, 24 runs had a recorded tie *and* a definite region (doubled area about 0.6 m²). In 15 of them the tie's order contradicts the geometry. That is why geometry comes before the tie.
- **What the operation already knows of case 2.** Every zero run I dumped (148) visits the same places out and back: 80 carried a tie, and 68 went on to `glued_slit_roles`. Of the 80, 6 had a computed area with the *opposite* sign to the tie. The records decide them; the sign would swap a face. I did not show that the records alone prove every such run out-and-back at its far places, so the design does not rely on it.
- The mean-width sentence in `[tolerance.margins]` was written by an agent commit resting on Ev's words of 2026-10-16. I found no sign-off of the sentence itself.

## 3. Poses (run in a standalone `f64` prototype; ε = 1e-9)

| Pose | `2A/P` today | Width at the best clear point | Answer |
|---|---|---|---|
| Case 1: rectangle 1 m × 0.3ε | 0.3ε | 0.3ε | undetermined, refuse |
| Case 1: two arcs over a 1 m chord, 0.3ε apart | 0.2ε | 0.3ε | undetermined, refuse |
| Same arcs, 12ε apart | 8ε, refused | 12ε | determined |
| Triangle, 1 m base, 12ε high | 6ε, refused | 10.0ε from midpoints; true width just under 12ε | determined only with vertex feet |
| Case 2: 20,000 segments split at different places out and back | nonzero for 90%, half of them positive | at most 1e-16 m | none determined; tie or slit decides |
| Case 3: 20,000 walks that retrace themselves | nonzero for 24% (4 corners), 67% (10) | at most 1.1e-16 m | dropped by topology first |
| Thin real region: 1 m tail 0.3ε wide, square lobe 1e-6 m | 0.301ε, "zero" | 1000ε | determined, right sign both ways round |
| Frame 0.3ε wide round a hole | each loop about 0.5 m | each loop alone about 1 m; whole boundary 0.3ε | both loops determined; **the face** is undetermined |
| Same frame, 3ε / 12ε | as above | 3ε / 12ε | face undetermined / determined |

The frame shows why direction is asked of a *loop*, and "is there a face here" of the *whole boundary*.

**On the kernel's own loops**, comparing planar line and arc loops in the topo and sweep suites plus that partial slow run: about 247,000 loops, 146 differences. In 79 the mean width refuses and a clear point decides. The rest I looked at were self-crossing fixtures, loops in band both ways, or prototype limits. No valid loop got the opposite sign. Spline, spiric and curved-chart loops were not compared.

**Cost** (optimised build): 0.1–0.2 µs for 4 edges and 7–10 µs for 300 when a point is found; at most about 0.3 ms for a 300-edge loop with none. Within the bound.

## 4. The answer at each site

| Site | Asks | Undetermined |
|---|---|---|
| `ring_run_ccw`, planar and curved lanes | clear point of the run closed by its chord | tie, then slit, whether the width was zero or in band; else a typed refusal to the user, not `JoinDesync` |
| `splitting::certify_section_area` | the same question as the next row, so asked once: is there a clear point, either way round? Keeps the direction. | refuse (`DegenerateSection` and the in-band refusal become one) |
| `section_loops::loop_sense` | uses the direction just read | cannot arise after that reading; refuse if asked on its own |
| `chord_join::loop_holds_outer` | a clear point of each of the two loops; compare turns | refuse |
| `merge_faces::merged_outline_ring` | each loop's clear point; the outline is the one that turns positively | an undetermined ring is not the outline if exactly one other is; if none is, refuse |
| `boolean::fate::ring_winding` | clear point, on the real carriers | refuse |
| sweep `contact::loop_turn` | clear point, on the real carriers and not sampled chords | refuse; recourse is a wider contact |
| Tier 3 check 6, `spline_trim::chart_side` | a point clear of the face's **whole boundary**, on its material side | refuse as undecided. A definite wrong side stays `LoopRoleInverted` / `CurvedSenseInverted` |
| `chart_region` orientation | stored role and sense if the face is at rest; else a clear point. `chart_region_area` is the same question of the intersection, which `interior_witness` already answers | refuse |
| `props` signs | flux and area need no side: the traversal carries it. The per-hole check (`require_holes_wound_against`) reads each hole's own clear point | refuse |
| `props` `face_extent` | "is there any area": answered by check 6's point on a checked body; otherwise ask for one | `DegenerateFace` |

**Why check 6 asks the face and not each loop.** A legal slit ring has no direction of its own, so refusing every undetermined ring would refuse legal bodies. A legal face always covers something. This one question also catches case 1 and the thin frame at the boolean's own door, which runs tier 3 but not the census.

**What refusing there costs today.** Of 47,282 planar outer loops on bodies the topo suite accepts at check 6, 182 have a mean width of zero or in band. 94 have a clear point and pass. 60 are the zero-area digons of the coplanar-pillow fixtures, which tier 3 already refuses for an unread orientation. 28 are 1 m slabs exactly Kε thick, on the band's edge: these would newly refuse, and their fixtures need to be made thicker.

## 5. Alternatives, each as a final state

**A. Trust the computed sign; leave slivers to the finished-body gate.** The strongest competitor. It is the simplest, `[verdicts.consumers]` allows refusal at the gate, and case 3 goes to topology in any design. It makes true: no operation refuses over a thin loop. It leaves possible: a direction taken from rounding, acted on, and found late or not at all, since the gate does not yet ask how close two parts of a boundary lie. Example: the 6 tied runs whose area has the wrong sign swap a face and its remainder. It can be repaired by asking the records first, but then the 15 runs whose tie contradicts a real region go wrong. Telling these two groups apart is the question this rule answers. Reversible.

**B. Keep the mean width, as a stated exception.** Refuses the lobe with a tail and the 12ε triangle. "Too thin" would mean something different here from everywhere else. It contradicts `[intrinsic.epsilon]`.

**C. Run the census's pair test over the loop first; trust the sign if it is clean.** Right about slivers. But it refuses every loop with a thin neck, a pinch or a legal slit, though its direction is plain, and it repeats the gate's work inside each operation.

**D. The same clear point, held at its distance and not twice it.** Equally sound as a proof. It refuses a 12ε slab that the pair test passes, so an operation would refuse what the gate accepts. This is the one real choice inside the recommendation.

**E. Records first, geometry second.** Wrong on the 15 runs above.

**F. Bound the area's rounding error and take a sign that exceeds it.** It answers "is this sign computed correctly", which is not "would a movement within ε change it": a 0.3ε sliver passes. It also brings intervals into `f64`, which Ev declined on PR 9892.

The recommendation is reversible: it changes which bodies are refused, and stores nothing.

## 6. Ratified text

**New clause in `[verdicts]`**, beside `[verdicts.closeness]`:

> **Which way a boundary runs is read about a point it goes round.** `[verdicts.direction]` The geometry determines a closed boundary's direction where the boundary goes round some point that is clear of all of it, because no movement within ε then changes which way it goes round. The number held against ε is the width there: twice the point's distance to the boundary. Where there is no such point the geometry gives no direction, and none is taken from the sign of an area. The record of a coincidence already decided may give one, and otherwise the operation refuses ([intrinsic.no-guess]). An edge that the boundary runs out and back over is not part of what it goes round. *Today's means:* the points tried are the middles of the gaps across the loop from its edges, found at `f64` and certified at the scalar.

**`[topology.tiers]`, tier 3**, added:

> A face covers some point that is clear of its whole boundary, on its material side. Where none is found, the face is refused as undecided.

**`[tolerance.margins]` (i)**: the *Not yet* about mean widths loses its winding sites when they are built. The `loop_winding` module docs are rewritten to match.

**Ev decides:**
1. The first clause, including the number: twice the distance (recommended) or the distance (D). It means a drawn region under Kε wide everywhere is refused during the operation.
2. The tier 3 sentence: refuse a face with no clear point, where check 6 exempts it today.

**Already follows, no ruling needed:** `2A/P` stops deciding; an undecided direction is never guessed; retraced edges are topology's; records answer only for coincidences already decided.

## 7. Confidence

- `sure`: a clear point proves the direction; the mean width is the wrong number; geometry must come before the tie.
- `likely`: midpoints plus vertex feet find enough points in practice; one reader serves every site; when no clear point exists the tie's order is right (the interior then has to be the narrow sector between the tied germs, as the wide one would hold a clear point).
- `unsure`: the effort on curved charts and spline carriers, and the interval scalar's behaviour. None was prototyped.

## 8. For the orchestrator

- **Could not check:** curved lanes, as above. The slow test set was cut off by my time limit, so its counts are partial. The tie and slit arms ran only in that set; no ring run in the ordinary topo and sweep runs reached them.
- **Brief and facts file:** `face_extent` is in `crates/geom-brep/src/props/quad/run.rs`, not topo. My case 2 gives 90% nonzero against the brief's 82%, from a different way of drawing the segments; the conclusion is the same.
- **Defects off the question, not filed** (I was told to push nothing):
  - `boolean::fate::ring_winding` builds its polygon from the run's vertices only, so an arc in the ring is read as its chord. I have no failing case; it belongs in `work/scalar/`.
  - Check 6 passes over a zero or in-band winding, though `[topology.tiers]` says that what tier 3 cannot read it refuses as undecided. Decision 2 settles it.
- Nothing was pushed or posted. My checkout at `/home/user/cad` is on a detached HEAD at `origin/main`.
