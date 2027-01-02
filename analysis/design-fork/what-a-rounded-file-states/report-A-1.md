# What a rounded file states about its corners and edges — designer A

## Recommendation

**One principle answers all three.** A file states its surfaces by their values, and it states *which surfaces* each edge and vertex lies on. A printed curve or point says only *which piece* of those surfaces' intersection the cell is. So:

1. **(Cases 2 and 3) A printed edge or vertex is held to the surfaces it is stated to lie on, each within ε_in, and not to the intersection built from them.** The built cell is the one piece or corner that the print singles out, however far the small angle puts it from the print. The distance is reported. A print that does not single out one piece refuses as ambiguous. (`likely`; `sure` that distance to the built corner is the wrong question)
2. **(Case 1) That the surfaces around a vertex share a point is a relation the file states, like tangency, so healing makes it exact.** The surfaces that overdetermine their corners are moved jointly, by the least total change that puts each such corner on all its surfaces. No surface moves past ε_in at its faces, each move is reported, and everything is certified at ε as now. (`likely`)
3. **The record order does not choose which plane moves.** The least change does. (`likely`)

These are two decisions under one principle. 1 is how evidence is read and moves no surface. 2 changes the surfaces, so Ev can take one without the other. 3 is part of 2.

**Why.** ε_in is the file's claim about coincidence: this point is on that surface. A distance between a print and something import constructed is a claim nobody made. It is the surface miss divided by the sine of the angle, so a sound file fails it wherever surfaces meet at a small angle. Conversely, "these four planes meet here" *is* a claim of the file, made by its topology, and it is false at ε as printed. Something must make it true or the file must refuse.

## Corrections to the brief

- **Cause C is not an overdetermined corner in the one file the review kept** (`sound-cones/cross-hole-8-digits.step`). Its solid has three faces: cone, base plane and drill. Each vertex on the hole's mouths is on two surfaces only. (`sure`, read from the file)
  - What I think happens (`likely`; computed from the file's numbers and the code, not run): `opened` in `build.rs` cuts the closed mouth loop at the *printed* vertex #707. The build then places that vertex elsewhere, where the drill's seam line through #7 meets the cone. `params` keeps a closed edge's ends at the cut.
  - The two places are 3.8e-9 m apart: past ε = 1e-9, inside 1e-6. That fits the refusal ("start-endpoint residual at sample 0") and its reading at 1e-6.
  - So a printed value fixes where a built edge ends. `[import]` step 2 already forbids that, so **this is a defect to fix without Ev**: place the vertex, then cut the loop there. It is the row `a-loop-cut-at-a-knot-ends-past-eps-of-a-vertex-its-seam-carries-over`, whose first cure this is, but it needs no knot and no near-limit vertex when the print is coarse. That row looks underrated at its present scope.
  - I cannot say how many of the 102 refusals are this. They should be re-sorted before any count is put to Ev. `a-corner-of-four-faces-…` repeats the claim.
- **The wedges are overdetermined corners** (`sure`): the shared wall, two slanted walls and the middle plane. Three of the four also share a line, which matters below.
- **No ratified sentence says how near a printed vertex must be.** The ε_in test on `VertexBuilt` is the code's own.

## Ratified text, and where it came from

`[import]`'s two tolerances, step 2 and step 3 come from PR 7074 (Ev, 2026-11-18).

- **Healing moves surfaces.** Ev was asked this directly and answered "yes this plan is good". The argument there, that never moving a surface refuses every blended part for good, is the argument for corners too. Recommendation 2 extends the decision and reverses nothing.
- **"The earlier record stays."** Ev answered "sure". It was asked for *symmetric pairs*. I keep it there and do not extend it to corners.
- **"The file's curve lies within ε_in of it" (step 2).** Agent-written, listed in that PR under "no fork": the change was ε to ε_in. Nobody weighed "it". It should be reworded, because the strict reading is natural and wrong.
- **"Healing may move geometry by up to O(ε_in)."** This should say *surfaces*. A corner follows its surfaces and can move by more.

## Proposed text

In step 2, replacing "having verified that the file's curve lies within ε_in of it":

> **A file states which surfaces an edge or a vertex lies on, and its printed curve or point says which piece of their intersection it is.** So a print is held to each of those surfaces, within ε_in, and never to what import builds from them: where surfaces meet at a small angle, a sound print can stand much farther than ε_in from their intersection. The cell built is the one piece that the print singles out, and how far it stands from the print is reported. A print that misses a surface refuses as the file's, and one that singles out no one piece refuses as ambiguous. Where the surfaces leave a vertex free along a curve, the print is all that places it, and it is held to ε_in there. *Today's means* of singling out: a tube about the printed curve that holds one arc of the intersection, and for a vertex a ball about the print that holds one corner.

In step 3, a new bullet:

> **That the surfaces around a vertex share a point is such a relation**, stated by the file's topology. Where they share none at ε, the surfaces are moved, all the corners of a connected class together, by the least change that gives each corner its point and keeps the class's other relations. The least change prefers one answer, so the file's order decides nothing. A class that needs a surface moved past ε_in refuses. *Today's means:* planes. *Not yet:* a corner with a curved surface that must move.

In "Two tolerances": "Healing may move a **surface** by up to O(ε_in)…; an edge or a vertex goes where its surfaces put it."

## Decision 1 as a final state

**What it makes true.** One question is asked of every edge and vertex. `own_piece` already asks it of edges (near both walls, one arc in a proved tube), and the vertex gets the same rule.

**Guards on a vertex**, each needed:
- The print is proved within ε_in of every surface around it.
- The built corner is proved within ε of every one (exists: `Corner::proves`).
- One ball holds both the print and the corner, and the surfaces have at most one corner in it. Three surfaces whose normals stay independent over a ball meet at most once there, provable in intervals. Today a corner found by `rooted` is not asked this.
- No other printed vertex names the same corner. Otherwise an edge would collapse to a point.
- `cover_each_other` still holds the whole edge, ends included, at the allowance its ends were given.

**Which surfaces the print is compared with.** In principle the file's own, since this is one statement of the file against another. The code compares with the surface after promotion or healing, which may itself stand ε_in away. Mark that *Not yet* if it is kept.

**Worked example.** The printed vertex is 0.97e-8, 2.98e-8 and 0.74e-8 m from its wall, plane and cone, with ε_in = 1e-7. The corner is 1.628e-7 m away. Today it refuses; under the rule it builds the corner and reports 1.628e-7. If the print were 1.5e-7 off the cone it would still refuse, naming the cone.

**Can a wrong body get in?** Only by taking the wrong corner or arc, which the guards exclude. A print that is wrong *along* the direction its surfaces barely fix changes nothing built.

**The cap.** The code and the tracker's proposal also cap the move at 10 ε_in. I would not ratify a cap: it stands in for "only one candidate", and refuses sound files below a sine of about 0.1. Keeping it as today's means until the one-corner proof exists is fine, marked *Not yet*. (`likely`)

**Alternatives.**
- *Hold the cell to ε_in of the built intersection (the strict reading).* Coherent and simple, but it refuses sound files by angle. Rejected.
- *Allow ε_in divided by the sine.* This restates the rule through a proxy, and fails near tangency, where the sine varies along the edge. Rejected.
- *A flat 10 ε_in, without the one-corner proof.* It refuses some sound files and accepts a second corner inside the cap. Rejected.

## Decision 2 as a final state

**What it makes true.** A file whose topology can be realised near its printed surfaces imports at any ε, as a body some native construction could reach.

**Why the least change, and not "the earlier record stays".**
- *It is bounded for a sound file.* The true part is itself a solution, so the least change is, in total squares over the class, no larger than the rounding was. Keeping the first three planes has no such bound.
- *Geometry does prefer an answer here*, so the clause that lets file order decide does not apply, and `[intrinsic.contingent]` says it should not.
- *I tried it* on planes only, 20 bodies a row with the record order shuffled (`planes.py`; my own wedges, not the ten of the row). "Keep the earlier" was the plain rule, each plane put through corners that three earlier ones fixed:

| Bodies | Digits (ε_in) | Largest plane move, least change | Largest, earlier stays |
|---|---|---|---|
| stacked wedges | 8 (1e-6) | 2.4e-8 m | 13 m |
| stacked wedges | 7 (1e-5) | 3.3e-7 m | 14 m |
| random, 12 corners of 3 or more faces | 8 (1e-6) | 6.5e-8 m | 5.7e-5 m |
| random, 12 corners of 3 or more faces | 7 (1e-5) | 5.5e-7 m | 3.8e-4 m |

  After the least change every corner was on all its planes to 2e-15 m. The metres come from the wedges: three walls nearly share a line, so as printed they cross far away. An order rule could skip such triples, but would need a threshold for "nearly", and its amplification would remain.
- *Other corners on four planes* (the row's last question) are in the same solve. Planes must be allowed to tilt as well as shift: triangulated bodies can have more such conditions than planes.

**What it costs.** More planes move, each by less, so a plane printed exactly level may tilt by nanometres. Nothing moves in a class already exact at ε. Exact relations in the class (axis normal to a plane, tangency) must be conditions of the solve, or an existing construction could undo it; otherwise such a class refuses as not yet supported. A filleted corner sphere (four surfaces, all tangent) is such a class. Parallelism that no relation in the catalogue states may be lost within ε_in.

**Alternatives.**
- *Never move; refuse and say "run at a coarser ε".* Coherent, and the right ending where no solution lies within ε_in. As the general answer it contradicts PR 7074 and makes ε depend on who printed the file.
- *Split the corner in two, joined by a tiny edge.* Needs no surface move and is a valid native shape, but it states an edge that the file does not. Rejected.
- *Move the planes through the printed vertex.* Simplest, but it makes a printed point the source of the surfaces, against `[one-way]` and PR 7074's first decision, and a face with more than three corners cannot generally pass through all of its prints. Rejected.
- *Let the vertex carry ε_in as its own tolerance.* Forbidden by `[tolerance]`, and only import could reach it. Rejected.
- *Least change for every healing relation.* Attractive, and could close `a-snap-class-whose-solve-moves-a-surface-twice-refuses`. Not needed here; worth its own question later.

**Reversibility.** Both are internal to `step-import`, apart from reported moves and refusal text. Decision 1 is easy to reverse, and so is the solver under decision 2.

## Where import must refuse

- A print proved off one of its stated surfaces by more than ε_in: the file's miss, naming the surface.
- Two candidate pieces, or two printed vertices on one corner: ambiguous, offering a smaller ε_in.
- Corners that need a surface moved past ε_in: the file's topology and surfaces disagree.
- No proof either way, or a class the solver does not handle: a limit of the kernel, never worded as the file's fault.

## For the orchestrator

- **Order of work:** fix the loop cut first and re-sort the 102; then decision 1, whose guards are mostly built; then decision 2.
- **Same principle, needs no ruling:** `a-seam-vertex-is-footed-by-the-files-order`. Two printed ends share one freedom along a seam; choose the line nearest both, and not the lower-numbered end.
- **Dependency:** I read ε_in as the band's zero, as the code does. `is-eps-in-the-file-bands-zero-or-its-escalation` is still open and would rescale every figure here, not the rules.
- **Not checked:** no kernel build or test was run. The row counts (26 of 48; 16 of 17) are the tracker's. The solver test covers planes only, with no holes or blends. The checkout is shallow, so provenance is from PR 7074's page, not `git log -S`.
- **Procedure:** I wrote down my answer's core (surfaces as the evidence, one piece, a healing relation for corners) before opening the two rows. The cap's rejection and the least-change rule came after.
- Scripts are in `/root/.local/share/cad-work/importgate-design/A`: `hole.py` (the loop cut) and `planes.py`.
