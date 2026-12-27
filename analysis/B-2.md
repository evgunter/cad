# Round 2, designer B

## 1. Minting where an arc's two ends are at two vertices

**My plan is right (likely), needed in more places than I said, and nearly enough. The kernel already has it, in the split.** Three corrections to my first report:

- **I said I had found no such operator. There is one:** `fuse::fuse` with `Joint::Chord` (`mef`) or `Joint::Loops` (`mekr`), then `kev`. `splitting::section_cones` runs it for this same fault: "each of the section's corners at the point runs from a germ of one cone to a germ of another". It chooses corners by my rule: from `i`'s leaving side to the arriving side of the `j` whose wedge holds no other side.
- **The least document needs no null edge at P (sure, by hand).** So it does not test this step. Seed 1 does.
- **"Only where a run needs it" is wrong.** `a − b` needs the step at P although no run is there.

**Stored state of `a` at P**, rays by angle in the face F (x = 1), from +y:

| | Walk | F's corner |
|---|---|---|
| V1, the wedge's tip | 206.6°, pinch line, 270° | 270° → 206.6° (297°) |
| V2, cut into the passing edge | 0°, 180° | 180° → 0° (180°) |
| In turn | one cycle: 206.6°, line, 270°, 0°, 180° | 270° → 0° (90°) and 180° → 206.6° (26.6°) |

`b`'s corner lies in `a`'s material and touches `a`'s boundary only along the 0° ray. Read truly, nothing crosses at P.

**`a ∪ b`**
- Five null-edge pairs, at (1, 1.25, .8), (1, 1.25, 1), (1, 1.5, 1), (.75, 1.5, 1) and (.75, 1.25, .8). The section is one pentagon.
- `a`'s faces at P are kept and `b`'s are dropped. V2 has two edges on one line, so the edge join removes it.
- **F stays one face, its edge running through P. No fuse is wanted.**

**`a − b`**
- Six pairs, at (1, 1.25, .8), (1, 1.5, 1), (1, 1.5, .75), (.75, 1.5, .75), (.75, 1.25, .75) and (.75, 1.25, .8). None at P.
- `b`'s corner is kept, reversed. Its edge from P to (1, 1.5, .75) lies on `a`'s 0° edge: four sheets on a line.
- Material pairs them box-bottom with `b`'s x = 1, and F with `b`'s z = .75. The kernel does not build that, so it refuses `LineWedges` `Overlap`.
- Once it does, V2 and `b`'s corner are one vertex that no join removes. V1's 297° corner then crosses it, which tier 3 refuses (`PinchCornerCrossed`).
- Taking the corners in turn gives **one vertex with eight edges and eight faces at P, F being two of them**. That is the finished body.

**Seed 1, where the operation keeps `a`'s copy**
- The run goes from the 270° edge (V1) to the 0° edge (V2).
- No null edge at V1 or V2 alone will do. `join::locus_end` requires a germ's edge to end at its own site, and refuses `JoinDesync` otherwise.
- Tying V1 to V2 with a null edge and not contracting it fails too: the joint would lie between the strut and the 0° edge, so the join's adjacency skip would miss that edge.
- After the fuse it is an ordinary strut in the 90° corner.

**What the code needs**
- **Insertion**: only a different orbit. `plan_null_pairs` reads a list of sectors, so give it the cycle in turn. Plan one pair per *cone of `a`* and *cone of `b`*; two closed curves cross evenly, which mends "each pair holds one crossing".
- **Order**: fuse after every plan is read and before `mint_plans`. The fuse keeps every real half-edge's key, and germ loci are recorded on the undivided face, so they still match.
- **The join's pairing**: no change (likely). `partners` compares loci, senses and facing, never the vertex pair. The issue says otherwise.
- **The output stage**: the same step once more, after the line re-pairing and the edge join, at any point whose corners still cross.

**What is not settled; a builder tries these first, on seed 1**
1. `fuse`'s `mef` re-homes no rings, and by then F may hold pierce rings. It needs `rehome_rings`' reading.
2. The rows: the dead vertex, and F's division, which `fate` follows through `FaceDivisions`. The split writes both.
3. Two corners of *one* vertex crossing in a second face need the inverse (split the vertex, as `zip::split_side` does). I know of no pose.
4. On a torus, two loops made from one may bound a single band, which `mef` would get wrong. Unsure.

**Everything else stands without this step.** The arcs, the readers and the end of dividers do not use it. Until it lands, a run between two vertices must refuse with a typed limit; today it would be "odd number of surviving crossing records", an invariant.

A1 called this open and was right. It says a run is an arc of the orbit between two cuts, which holds only once the orbit is the cycle in turn.

## 2. A face's arcs at a pinch

**One rule where rays are distinct, but A's wording lacks a fact: "alternate gaps" does not say which ones.** Sense does. Stated once:

> From each ray by which the face's boundary leaves the point, an arc runs counterclockwise about the outward normal to the first ray by which it returns, whichever vertex either is at. A returning ray along the leaving one ends the arc a full turn on, never at its start. Leaving and returning rays must alternate; where they do not, the face covers something twice and the site refuses.

A's alternation is the check in the last sentence. `link::face_piece` already has the first two.

- **Slit or seam** (one edge, the face on both sides): it returns and then leaves there. It is a node on the arcs and changes no material.
- **Tip**: one whole turn.
- **Two edges along one ray**: a slit, or a spur that holds nothing. Direction cannot tell them apart; the record or the loop's turning does (`fate::tip_wraps`).
- **Cusp**: ordered by bend, then by the tied vertex's kept fact.
- **In band with neither**: refuses, naming two real edges.
- **Curved face**: the same, in the tangent plane.
- **Apex**: the same about the axis, one nappe at a time. A whole nappe has no ends.

## 3. What stands on the record

**One answer for each pair of cells.** My argument stands, and A's own rule leads there: a recorded answer "changes only when the overlay changes". A bound's side of a face's *plane* fails that wherever the face is not on that side of the point.

- **Off the face**: under A the code flips and the box parts over nothing. Under mine the answer stays "apart".
- **The turn's class**: under A its presence alone parts two builds. Under mine it is part of the route.
- **Cyclic orders** that germs, runs and struts use are answers too, and are recorded.
- What moved me: A's test, "names only cells of the two solids", is the better statement of principle. Use it for what an answer may say, and mine for how many there are.
- A's form is a sound step on the way. It parts more boxes and certifies nothing false.

## 4. A witness the kernel chose

**Not needed for sides or crossings, and no new rule. I withdraw my change to E6.** A is right that E6 suffices: "a reader that tries several sufficient readings owns its attempts … the reader records its answer once". `[intrinsic.contingent]` forbids the rest.

Parity can run from one real ray to another real node, trying the next node where one is degenerate. The check's corner fans exist only to keep wedges under half a turn, so they go with the arcs. "Never what a question is about, never names a piece" belongs on the link's page, as what a cell is. `fate::inside` breaks it now, naming a piece by a direction; the arc's half-edges should name it.

## 5. Second order

**My one sentence was too weak: the crossing table is first order only.**

- **Both ends of a wide corner tie.** A 270° corner in z = 0, from +x round to −y, on a saddle z = k(x² − y²)/2. The gap's sign is a quadratic form of the direction, zero at 45°, 135°, 225° and 315°. The corner holds **three** crossings (checked numerically). The table, seeing opposite ends, says one; only its parity survives. So at a tangency the rays come from the two faces' own bends (none, one line touched, or two lines crossed), and each is placed among the corner's real ends, like an apex's rulings. On a cylinder instead, the ±y line is touched and nothing crosses.
- **A corner of half a turn plus 2e-9.** Ends alike means the partner's line lies inside the 2e-9 gap, so one end is within 1e-9 of that plane and is itself Zero or in band. Otherwise the ends are opposite and the class is not asked. So an in-band class never decides alone. A says the same.
- **Two half-turn arcs with the same ends.** They are the same half exactly when "both leave along the same ray" and "the normals agree" are both true or both false. With `a` leaving along +x about +z: `b` leaving along +x about +z is the same half; along −x about +z the other; along −x about −z the same half, opposed; along +x about −z the other. The rays are along or opposite, so nothing is near a band.

## 6. Who decides what

- **Ev's**: the Canonical-places row for `topo::star`. We agree. Nothing else, now that E6 stands.
- **Not ratified** (both reports): "every sector is convex", and `place()`.
- **One face or two: the present design settles it, by what the result's vertices are.** Tier 3 allows a cycle to touch itself, so F **may** stay one face where its edge runs unbroken through the point (`a ∪ b`). Where a vertex of the result must stand on both parts, one loop taken in turn becomes two outer loops, and a face bounds one region: F **must** be two (`a − b`). The split does this today and records it. No operation should divide F merely because the other solid touched the point.
- **A separate question for Ev, blocking nothing**: whether tier 3 should ever ask for just one of those two forms.

This replaces my first report's "for Ev" line.

## 7. Order

All of it is code until the last step.

1. **Arcs in turn, given to the coincident readers** (`recl`'s lump and its fates). Soonest and largest cure: the issue's trial of this reader took right answers on the 194 documents from 453 to 698 of 1,164, with 3,588 others unchanged to the byte.
2. **The same arcs to `cone_classes` and `pair_search`**, planned per pair of cones, with a typed limit for runs between two vertices. 37 of the 71 left read as this belief, and 6 more are `VertexReadTwice`.
3. **The fuse before minting**, seed 1 first; then at output, which `a − b` can use only after the line re-pairing (its own row).
4. **Undivided corners**: split, then pierce, then pair search. Independent of 1–3, and what the P0 row needs, so run it alongside.
5. **The check**, then one answer per pair of cells.
6. **The `topo::star` row**, as an `[ev]` PR opened early. Its text stays true until step 4 ends.

## Recommendation as I would now state it

A solid at a point is its link: each face's arcs run from a leaving edge counterclockwise to the first returning edge of any vertex there, with no cuts. Two solids are asked, cell against cell, how their links meet, and that answer alone is recorded, once for each pair. First-order crossings follow from the real ends and, where those agree, the turn; at a tangency the rays come from the two faces' own bends. Surgery sees the same thing the readers do: where a run, or a vertex of the result, stands on corners not taken in turn, the vertices are fused across the face as the split already does. Elsewhere a stored face that touches itself is left as it is.

**Not checked**: nothing was compiled and no document run; the traces are by hand, the walk and the count of three by script (`/root/.local/share/cad-work/dsg-b-scratch/turn.py`). I read `insert.rs` but for `strut_order`'s and `record_germ_dir`'s bodies, `fate.rs` to `piece_holding`, and the join's matching, loose partners and main loop, not its geometry.

**Brief error**: `star/run.rs` is not about null-edge runs. It measures how far a face runs along a direction. Runs are in `star.rs` ("Sites") and `insert.rs`.
