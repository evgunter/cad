# Designer A: what an operation reads about two solids at one point

## Recommendation (likely)

**Hold one thing about a solid at a point: its link there, by point and without dividers. Ask of two solids only how their two links overlay. Record only those answers.** No rule for where a cut stands is right, because no cut should stand.

Terms:
- **Link**: the solid's trace on a small sphere about the point. Its *nodes* are the rays its edges leave along. Its *arcs* are each face's true part between two consecutive boundary rays of that face. It is gathered from every vertex of the solid at the point, every edge through it and every face holding it inside.
- **Arc**: a face, a start ray, an end ray, and a *turn class* (under half a turn, straight, over half a turn, whole). Both rays are real edges. An arc is never cut to make it convex.
- **Overlay**: which node of one link lies in which cell (material, void, arc, node) of the other; which arcs cross, along which ray; and the cyclic order of what lies in one plane.

**The rule for the record:** a recorded reading at a point names only cells of the two solids, and its answer changes only when the overlay changes. A reading against a direction that the kernel chose fails this wherever the direction stands, and whether or not it is logged, because the answers still name the pieces the cut made.

**Why no cut is needed (sure for plane faces; checked numerically, 200,000 random corners and planes, 0 misses).** For a corner in a plane and a partner plane through the point, the rays of their common line inside the corner follow from the two real bounds' side codes and the turn class:

| Bounds' codes against the partner plane | Under half a turn | Over half a turn |
|---|---|---|
| opposite | one ray, named by which bound is on the positive side | the same one ray, by the same rule |
| the same | none | both rays |

- The existing `within` triple `(start × dir)·n` at `dir = n_a × n_b` equals `start·n_b`, the bound's code, so nothing new is read.
- The turn class is asked only where the codes agree, and there its answer changes the count of crossings, so it is an overlay fact.
- Membership of any ray in a wide corner is the same two readings against the real bounds, joined by "or" where a convex corner joins them by "and".
- Two coplanar arcs overlap by the cyclic order of their four real bounds.

So everything at a point reduces to two readings that exist already: a ray's side of a face (`bound_side`, with its descent) and the cyclic order of rays in one plane or about one axis (`star::order`).

## Premise check

1. **The kernel holds two things about a solid at a point, not one.** `star::Star` is by vertex, with convex sectors and dividers, and the Boolean and the split read it. `link::Link` / `Cone` is by point, "no convexity assumed", gathered over all holds, and the check reads it. Evidence 2 is the two disagreeing. Evidence 1 is the star's convexity. **Both faults are one question** (sure): the unit read is a pair of vertices times a pair of convex pieces, where it should be a point and two links.
2. **"Which rule places the cut" is the wrong thing to want.** The brief's three rules, and the old fixed bisector, all keep the premise from `boolean/sectors.rs` ("the cone argument needs < 180°"). The table above shows that the argument does not need it.
3. **The check is not clean of this.** `link::Sector` also holds wedges "each under half a turn", and `Sector::place` reads `LinkRead::{Wedge, Ahead}` against interior rays, refusing in band unless another wedge answers. Its gathering is right; its placing has the same shape of fault.
4. `Cone::gathered`'s doc already states the principle for a whole plane: "which no ray of a construction's own choosing bounds or divides". The answer extends that sentence to every corner.
5. Not checked one by one: that each reading the brief lists (`SpanRead::EndChord`, `EdgeFacePose::PlaneRun`, `EndRunRead::At`, and the rest) is in fact written against a divider. I took the list as given.

## Ratified text

- **DESIGN `[one-way.places]`, "A vertex's neighbourhood cut by a surface | `topo::star`"** was ratified by an `[ev]` PR (4c612810f85, 2026-11-02): one home. I would change the row to name the thing held, the solid's link at a point, with the star as the orbit's walk and mint beneath it. This is a design choice and waits for Ev.
- **"Every sector is convex in its own geometry"** (`star.rs` module doc, 8bf0b57c68e) and **"It is a choice, and no body hangs on it"** (`place.rs`, 1b196efa9a2) are implementers' doc text. I found no sign that Ev ruled on either; I looked only at the commits that wrote them. Both go.
- **ERROR-DESIGN E6 needs no change.** It already calls a record that differs with none the other way a kernel defect. The proposal is what makes that sentence true at a point.
- `[verdicts]` already says an instrument is "posed so that the choice does not arise", and `[intrinsic.contingent]` forbids deciding on rounding. A tie of two widest gaps is exactly that.

## The final state

**What a solid is at a point, read once.** One gathering, the one `census::gather` and `FaceSector::of_face` do today, builds the link for every reader. A face that passes the point twice has its boundary rays from both vertices sorted round its plane, and its arcs are the alternate gaps. On the issue's document that gives 117° in two parts, where the two corners claimed 297° and 180°.

**What is asked of two solids, and what is recorded.**
- An edge of one against a face of the other: its side, and if on the face, its cyclic place among that face's real bounds.
- An edge of one against the other's material: crossing parity over true arcs.
- Two arcs: their crossing rays by the table, or their overlap if coplanar.
- The order of several crossing rays in one corner: it names three real faces.
- Nothing else. A turn class is recorded only where it is asked.

**Corners of half a turn or more.**
- *Plane or tangent-plane corner*: the table. A tie along a real bound descends to the bend as now. A divider's synthesised reach and bend go, since a crossing ray is read at the bound's reach as `within_reaching` does.
- *Straight corner*: the two bounds are one line and the two readings are one. A corner in band of straight needs no class, since the "and" and "or" rules differ only for rays in band of a real bound.
- *Slit tip, wrap edge*: one arc of a whole turn less its one ray. Every ray off the edge is in, and both rays of a crossing line are cuts.
- *Cone apex*: an arc is a window of rulings about the axis, of any width. A ruling is placed by its order about the axis against the real bounds. A datum's section rulings (0, 1 or 2 for a plane) are computed and placed the same way. `Star::refine`'s cuts at extrema are then not needed either: a section that exists or not is a real tangency question (likely).
- *Cusp corner*: horn or whole turn less a horn, by the curvature reading in `link/README.md`.

**Worked example (the P0 row).** The rod's wall is half a turn at a point of its seam, and the hole's edge leaves square to the seam. Today the divider stands square to the seam too, and the edge reads 1.4e-12 from it. Under the proposal the rod's arc is bounded by `+z` and `−z`, the edge is read against those two alone, clear by a quarter turn, and the pose builds.

**What it makes impossible.**
- *Evidence 1*: no reading names a chosen direction, so a box cannot part from its member over one. M1 (a divider in doubt through another divider), the tie of widest gaps, and the in-band refusal at `f64` have nothing to occur on (sure, given the table).
- *Evidence 2*: no reader holds a corner at one vertex. The false lump in `recl`, the false `On` in `cone_classes` and the crossing where the face is not all read arcs that do not exist in the link (likely).
- *Left possible*: a record that differs because a value is read differently at a member and over a box (finding m2's flat test). That belongs to scalar reading, not to this.

**The readers.**
- *Boolean*: `PairStars` becomes the two links at a point. `pair_search`, `recl`, `vtxfac::cone_classes` and `fate` read arcs and the overlay's cells. A run is the arc of the orbit between two cuts, holding whatever real half-edges lie in it; the sites in `star.rs` already cover an arc with no real half-edge. The join pairs ends by point. `reconcile_shared`'s premise is restated of points.
- *Split*: the plane is a link of one great circle, read through the same table. `splitting/neighborhood.rs` loses its call to `place`.
- *Check*: keeps its gathering. `Sector::place` reads real bounds. `face_piece` stays for distances at scale.
- *Deleted*: `star/place.rs`, `Around`, `BoundSupport::Bisector`, `Member::real`, the quartering in `corner_shape`, and the divider arms of `EntersRead`, `SectorOrder2` and their kin.

**Reversal.** Dividers could be put back under the link without changing the record, since the record would no longer name them. The reverse is not true.

## Alternatives, and why each loses

| Answer | Final state | Why it loses |
|---|---|---|
| A rule for the cut (main's, 11794's, widest gap) | a chosen direction, moved on the value channel | each parts a box from its members; the choice is a verdict no reader asks again |
| A fixed bisector, never moved | deterministic and equivariant | refuses poses that nothing in the operands is in band of (the P0 row before PR 10478), and reports `FlipCrossing` where no topology changes |
| Dividers kept, their readings as unlogged attempts (E6's attempt rule) | record holds answers only | the answers still name pieces of the cut, so either they part or they are re-posed as overlay facts, which is the recommendation with a mechanism left over |
| Site by point, sectors still convex | cures Evidence 2 alone | leaves Evidence 1 whole, and the true arcs of a pinched face are cut again |
| No two vertices of one face at one point | upstream ban or merge | contradicts ratified `[topology]` ("two vertices at one point" is a typed success); one vertex with two cycles has the same link |

## Order of building

1. **The arc and its two readers** (membership by real bounds; the cut table), as the link's own, with rows for each turn class. Stands by itself and changes no body.
2. **The Boolean gathers by point.** This is Evidence 2, which refuses the most documents. The issue's trial (3,588 documents byte for byte the same) shows the coincident readers stand alone. The join's pairing by point follows.
3. **Dividers out, verb by verb**: the split (one plane datum), then the pierce, then vertex–vertex. This is Evidence 1; the P0 row and the two red rows close here. `place.rs` goes with the last.
4. **The check's `Sector::place`.**

Steps 2 and 3 are independent after 1. Until 3 lands I would leave main's rule in place and merge neither of the other two: they exchange one set of parted boxes for another.

## Confidence

- One question, not two: sure.
- The table, for plane faces: sure. For tangent-plane corners at first order: likely. With second-order ties in a wide corner: unsure, not worked.
- A cone apex needs no refinement cuts: likely, by reading `star.rs`'s refinement list only.
- Insertion needs no divider (runs as arcs between cuts): likely, from the sites' doc; I did not read `run.rs` or `insert.rs` through.
- A run whose two ends lie at two vertices of one solid (the issue's seed 1): **unsure, and not designed.** The link says where the crossings are. How a null edge is hung where a true arc lies inside two vertices' corners is the open part of step 2, and may be a design question of its own.

## What the orchestrator needs

- I compiled nothing. The only thing run is a numeric check of the table: `/root/.local/share/cad-work/dsg-a-scratch/chk.py`.
- I read `sectors.rs`, `link.rs` and `census.rs` by their docs and key functions, not whole. `vtxfac.rs`, `recl.rs`, `fate.rs`, `insert.rs` and `star/{run,walk,corner}.rs` I did not open; claims about them rest on the brief, the issue and `star.rs`'s module doc.
- Off the question: `link/README.md` repeats the sentence "The other sectors by themselves have to bound one material." twice under "A ring of horns". Not filed.
