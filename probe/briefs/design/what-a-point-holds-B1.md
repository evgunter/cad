# What an operation reads about two solids at one point: designer B

## Recommendation

**A solid at a point is held as its link: the directions that leave the point into each of its faces. Each face's part is a set of arcs. An arc runs from an edge by which the face's boundary leaves the point, counterclockwise, to the first edge by which any part of that boundary comes back. It has no other ends and no cuts.** One question is asked of two links: how does each arc of one meet each arc of the other? Only that answer goes on the record, under the two cells it is about.

- **Dividers go.** They are not placed better; nothing needs them (the lemma below).
- **Corners are read by the point and "in turn"**, not one vertex at a time.
- **The two faults are one question with two halves.** Both come from holding a *vertex's walk, cut for a reader's convenience* where the operation needs the *solid's directions at the point*. The halves can be built separately.

Confidence: **sure** that dividers are unnecessary for sides and crossings. **Likely** on the whole, including curved ties. **Unsure** on one minting step, marked below.

## Corrections to the premise

1. **The false corner of evidence 2 is a state the tree already forbids at rest, and the reduction creates it** (likely; by reading and by hand on the least document).
   - `loop_crossing.rs` says that at a pinch on one point key a loop "can always take its corners in turn about the point, and a loop through an edge's interior has no such choice". `pinch_corner_errors` refuses a corner that holds another side of its loop there (`PinchCornerCrossed`).
   - In `a`, face x = 1 has its 297° corner at P, and its own edge passes P uncut. That is legal at rest, because the two *voids* lie apart.
   - The reduction then cuts that edge at P and does not take the corners in turn. From then on, "a face holds what its corner spans" is false.
   - The true parts are 180°–206.6° and 270°–360°. Each lies between an edge of one vertex and an edge of the other.
2. **Gathering by point is not enough.** `vtxfac::cone_classes` already gathers every partner and the touched face, and still reads 138 edges wrong, because each corner enters whole. The *in turn* step is what counts.
3. **The check does only half of it.** `FaceSector::of_face` (planar) ends each pass at the first incoming ray of any pass. `census::tangent_sectors` (curved) cuts an edge pass only against one other edge pass, and pushes a *corner's* fan whole. (By reading; not run.)
4. **The check has dividers too.** `link::corner_fan` draws rays at a quarter, a half and three quarters of a turn, and `link::turned` draws them at eighths. The closed row `the-lune-reading-depends-on-the-corner-fans-quarter-turn-split` was this fault there. A cure in `star` alone leaves it.
5. **"The answer, not the route" already exists for the record.** `sector_overlap` asks through `k_stats::asked_bare`. It still parts because the question is put to *pieces*.

## Why no divider is needed

An arc lies on a circle of directions: a great circle for a tangent plane, a smaller one for the rulings at a cone's apex. Another face's plane or cone meets that circle in no ray, in one (tangent), in two, or in all of it. **Where it meets it in two, it is crossed upward at one and downward at the other.** So, going counterclockwise along an arc:

| The arc's ends, against the other face | Rays it holds |
|---|---|
| on opposite sides | one: the ray of that sense. The arc's width is not asked |
| on one side, under half a turn | none |
| on one side, over half a turn (a slit's tip included) | both |
| both on the plane, half a turn | none inside; its side is which way the face opens off its own edge |
| rulings, ends on one side | both or neither, told by either ray against the real ends |
| no ends (the point inside the face; a splitting plane; a whole nappe) | both |

Two arcs cross where they hold one ray in common. For two planes that compares two signs along `n_a × n_b`, and measures nothing new unless an end lies on the plane.

I checked the table against direct geometry in a throwaway script: 200,000 random pairs of planar arcs (straight and whole-turn ones included) and 200,000 ruling fans against a plane, with no disagreement. Cone against cone rests on the same argument and was not run.

`star/walk.rs` and `geom_brep::sector_shape` cut corners because *the positive cone of two bounds* describes only a corner under half a turn. That is a limit of the formula. `star::corner::corner_holds` already reads a direction against an uncut corner of any width.

**Worked example**, the plate and triangular post that PR 11794 refuses. At (0.346, 0, 0) the real readings are the plate's edge against the post's two walls, the post's edge against the plate's two faces, and which way each wall opens off its edge. At three values of `w` across the box the signs were constant and none was in band (script, not a build). The 0.9–2.7e-9 reading is between two dividers, and is not asked.

## What the answer says

**What is held, and where it is read.** One `Link`, built in one place, from all of a solid's holds at the point: its corners, edges passing through, and faces holding it inside.
- Which cells are at the point comes from topology and the records, never from a new comparison.
- One point must hold every vertex gathered within ε, or the site refuses and names the worst (`[verdicts.closeness]`).
- Each arc keeps its two half-edges, which may be at two vertices.

**What is asked of two links.** For each pair of cells:
- an edge against a face: along it, inside its arc, or off it, and on which side;
- an edge against an edge: along each other or not;
- a face against a face: apart; crossing at one ray or two; or lying along each other over named stretches, facing alike or opposed.

Material (in or out) is the parity of those meetings. A split is the same question with a plane for the second solid; a pierce is the same with an arc that has no ends.

**What goes on the record.**
- That answer, once per pair of cells. The signs beneath it are its route (E6's rule that a reader owns its attempts).
- The rule: *a direction the kernel chose may be a witness inside one question, and another may be tried where it is in band. It is never what a question is about, never orders anything, and never names a piece.*
- So a parity probe is allowed and a divider is not.

**Wide corners.**
- *Planar*: the table. The turn's class is asked only where the ends read alike, so a corner in band of half a turn whose ends read opposite now answers.
- *Curved*: first order is the same. A tie is read one order down along the real edge or the tangency's own line, as `parting` and the crescent do now, never along a section minted for a divider.
- *Apex*: the ruling row. The halving, quartering and cuts at extremal rulings go.
- *A slit's tip*: a whole turn from its edge back to itself, told by structure.
- *Two faces along each other*: overlap is read from the real ends in order. Two half-turn arcs with the same bounds may be the same half or opposite halves. A divider tells them apart today; the order of the ends together with the faces' senses must tell them apart after.

## Whether each kind of evidence can occur again

| Evidence | After |
|---|---|
| A box parts from its nominal over where a cut stands; a tie of two gaps; `f64` members differing by it | Impossible: nothing is placed |
| The divider-section readings (`EndRunRead::At`, `PlaneRun`, `EndChord`, `DividerSection`) | Not asked of a divider; still asked of real edges |
| A partner's edge in band of a divider (the P0 row) | Impossible. Its `PierceCurvature` refusal at the least ε is another cause and stays |
| `a-partner-cones-trace-…` | Void |
| `a-reflex-corners-turned-rays-…` | Void for reflex corners. What is left is one lever, for a half-turn face opening off its own edge: how far the face runs that way |
| A face believed where it is not | Impossible for a reader that takes arcs from the link |
| A substitution naming a kept face the dropped one does not meet | Impossible: a fate belongs to a common stretch of two arcs |
| A real edge in band of a real face | Still refuses, rightly |
| `a − b` refusing `LineWedges` `Overlap` | Stays: it is the join's re-pairing |

## What becomes of the readers

- **Deleted**: `star/place.rs`, `Around`, `Leaves::Divider`, `BoundSupport::Bisector`, `section_span`, `Star::refine`, `BisectorSide`, and `recl`'s twin and grazing-bisector arms.
- **Boolean**: `pair_search`, `recl`, `vtxfac` and `cone_classes` read one overlay per point. `VertexReadTwice` has no cause left where the pierce and the pair are one site. `fate::inside` names a piece by the arc's events (an edge or a crossing), not by a direction.
- **Split**: the same call. Two crossings in one corner make the strut that a run holding no real edge makes now.
- **Check**: `gather` and `of_face`'s rule become the shared builder, and `tangent_sectors` and `corner_fan` take it. The link's metric readings (`offset`, `lowest_on`) keep their real points.
- **`star`** keeps what is about surgery: departures, runs, germ order, sites and the mint.
- **Minting (unsure)**: a run may start at one vertex and end at another, as in seed 1. There the plan first takes the corners in turn: a null edge across the face between the two vertices, then its contraction, giving one vertex per cone, as tier 3 asks. The Euler count closes in both cases (one loop or two). I did not try it. Do it only where a run needs it, so untouched bodies keep their bytes. In the least document this makes one face two, because its two parts meet only at P; that shows in names.

## Alternatives, each as a final state

1. **Keep dividers, off the record** (each cut an attempt, the corner's answer recorded). It fits E6 and is the smallest change. It loses because pieces leak into germ order, runs and fates, so no single question can own them, and an in-band cut can still refuse a clean pose.
2. **A better placement rule.** Three were tried and all part. Any rule choosing by value has a tie, and nobody asks that tie again.
3. **Store it so a corner is always true**: at rest, cut a passing edge at the point and take the corners in turn. Attractive, since every per-vertex reader becomes right. It loses because two cones tip to tip still need gathering by point; vertices up to ε apart would have to be moved to become one; and it puts a vertex on a body that no operation touched. It is the natural fallback if the minting step fails.
4. **The trial patch** (a coincident pair asks the whole solid). It helps most operations and no bodies changed, but it mends one reader of four and leaves the crossing pairs.

I lean clearly to the recommendation. Against 3 the margin is smaller.

## Ratified text to change

- **DESIGN, Canonical places**, "A vertex's neighbourhood cut by a surface | `topo::star`" (PR 6359, an `[ev]` PR; agent-written, and I did not read its comments). It should become: what a solid is at a point, and how two things stand there: its link; `topo::star` for the mint.
- **ERROR-DESIGN E6**: add the witness rule above. It follows from `[intrinsic.contingent]`: what does not matter to the answer decides nothing, and so picks nothing that a decision is then read against.
- **`star.rs`, "Every sector is convex in its own geometry"**: retire it. It is a module doc, and `place()` came with PR 10478, which is not an `[ev]` PR.

## Order of building

1. **The arc and its one meeting**, with the table as an oracle row. Stands alone.
2. **Undivided corners** in the pair search, split and pierce. Stands alone: it answers evidence 1, the P0 row's divider and the two red rows. Test with PR 11794's hunts and the 171 tie poses, whole record, box against member.
3. **The shared builder**: gathered by point, corners in turn, given to the Boolean's *readers*. Independent of step 2, and what most refused documents need, so it can go first or alongside.
4. **Minting across two vertices.** Needs step 3.
5. **The check** onto the same arcs.
6. **Record one answer per pair of cells.** Last: until then the real readings are logged singly, which is sound but can still part over a face's plane where the face is not.

## For the orchestrator

- **Not checked**: nothing was compiled and no document was run. The claim for PR 11794's document is a hand model. I did not trace the leaning post, the 171 poses, or the issue's 28 untraced refusals (16 `Escalated`, 12 others), and promise nothing for them.
- **A lapse**: a broad search over `docs/*.md` printed part of one entry of `docs/DESIGN-FORK-LOG.md` (on PR 4057, ring fusion). I opened nothing further there and used nothing from it.
- **Defects seen off the question, not filed**:
  - `PairStars::of` joins vertices into a point by chains of pairs and never checks that one point holds them all (`[verdicts.closeness]`). By reading; no pose.
  - `census::tangent_sectors` leaves a corner's fan uncut beside another pass of its face (correction 3). Its doc says that pieces which do not close refuse, so I expect a refusal and not a wrong answer.
- **For Ev**: whether a result may turn one stored face into two where its parts meet only at a point. Tier 3's "one region per face" seems to want it, and names will show it.
- The script is `/root/.local/share/cad-work/dsg-b-scratch/arcs.py`.
