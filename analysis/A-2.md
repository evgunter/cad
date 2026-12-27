## Round 2, designer A

**Limits of this round.** I read the module docs of `insert.rs`, `fate.rs`, `join.rs`, `star.rs` ("Sites") and `loop_crossing.rs`, and the readers named below. I did **not** read those files in full, and `star/run.rs` only at its head. The traces are by hand, with nothing compiled or run.

### 1. Minting where an arc's two ends are at two vertices

**The least document needs no such mint. Seed 1 does. B's plan is right and needed there, in a narrower form than "one vertex per cone", and is not shown to be enough beyond it.**

Rays at P are in the plane x = 1, seen from +x, angles from +y towards +z.
- `a` holds the half-ball x < 1 (the wide wedge), the box (x > 1, z > 0.75) and the narrow wedge (x > 1, 206.6° to 270°).
- Its true void is two cones that touch along +x: T1 with rays 180°, 206.6°, +x, and T2 with rays 270°, 0°, +x.
- Its stored vertices are v1 {206.6°, +x, +x, 270°} and v2 {180°, 0°}, the one the reduction puts on the box's bottom edge.
- `b`'s corner is the octant x < 1, y > 1.25, z > 0.75, with edges −x, +y, +z.

**`a ∪ b`, read with true arcs** (sure of the geometry, likely of the body):
- No arc of `b` crosses an arc of `a` at P.
- `b`'s three faces lie in `a`'s material, its −x and +z edges are In, and its +y edge lies along `a`'s 0° edge.
- **No null edge at P.** `b`'s faces and vertex there are dropped. The result holds v1 and v2 as they stand, and face x = 1 stays one face touching itself.

**`a − b`** (likely):
- Again no crossing and **no null edge at P**. All of `a`'s faces are kept, and `b`'s three are kept reversed.
- The only shared thing is the segment from P along +y, where four sheets meet.
- The material pairs them: one edge takes `a`'s box bottom with `b`'s x = 1 reversed, the other takes `a`'s face x = 1 with `b`'s z = 0.75 reversed.
- That re-pairing joins `b`'s vertex to v2, giving {180°, +y, −x, +z, +y}. v1 is untouched and face x = 1 stays one face.
- This is the `LineWedges` row's work, as the issue says, and no mint across vertices.

**Seed 1, `a ∩ b`** (likely):
- `b` at P is the quarter x < 1, y > 1.25, with P inside its vertical edge.
- The result's one cone has rays −z, +y, +z. Its face from −z to +y is `a`'s arc 270°–360°, whose ends are at v1 and v2.
- A loop's corner is at one vertex, so −z and +y must come to one vertex. No pair of mints at v1 and v2 alone gives that.

**What B's plan is, exactly.** A null edge across the face between the two vertices, inside the arc the run passes through (`mef`, or `mekr` where the two passes are on two loops), then contracted. That makes the arc's two half-edges consecutive at one vertex. The run is then an ordinary fan there, and `plan_null_pairs` needs no change.

- **Right**: yes, for this shape.
- **Needed**: only for a run that passes, inside one arc, from a half-edge at one vertex to a half-edge at another. Not as a normalisation of the whole point, which would split faces that no run touches.
- **Enough**: not shown. If a run passes between vertices in two arcs (seed 1 keeping all of T2: face x = 1 and the box bottom), the second passage is between half-edges of what is by then one vertex. That needs the orbit split in two, which no contraction does. I could not settle the operator sequence by hand.

**What a builder tries first:**
1. Seed 1 `a ∩ b` as a row: bridge, contract, plan as now, then `validate`.
2. A pose that keeps a whole cone lying across two vertices.

**Everything else stands without it.** The readers and the record do not depend on it. Until it is built, such a run refuses typed by name rather than as `UnpairedLooseEnds`.

### 2. A face's arcs at a pinch

**One rule, B's form, with the tie clause that neither report stated:**

> A face's boundary at a point is its half-edges there, each leaving or arriving. Its arcs run from each leaving ray, counterclockwise about the outward normal, to the next arriving ray in the cyclic order of all of them. The order of two rays that lie along each other is never read at first order.

My "alternate gaps" is the same rule only where the rays alternate and none coincide. B's is better because the orientation says which gaps are face. B's reading moved me here.

The tie clause, by case:
- **A slit, a seam, a wrap edge** (the two sides of one edge): the arc is the whole turn. This is structure.
- **Two edges on one segment** (`a`'s two +x edges in the box bottom): the line's own wedge reading orders them ("the material says what the edges are").
- **A cusp** (two edges tangent along one ray): horn or whole turn less a horn, by the curvature reading in `link/README.md`.
- **Two rays in band of each other and not decided Zero**: refuses. It is a real question about the solid.
- **Curved face**: the rays are departure tangents in the tangent plane, under the same rule.
- **Apex**: the rays are rulings ordered about the axis. With no edge, or with one seam edge, the arc is the whole nappe.
- Leaving and arriving rays that do not alternate are a link that does not close, and refuse.

### 3. What stands on the record

**B's: one answer per pair of cells, the signs its route.** I concede. My own rule ("an answer changes only when the overlay changes") requires it, and my "every reading against real cells" broke it.

- **A face's plane where the face is not.** Logged singly, an edge's side of that plane is on the record and can flip over a box with no change of overlay, which is a false `FlipCrossing`. As a route, the reader that finds the sign in band places the ray in the plane against the face's real ends. If it is clear of the arc, the sheet does not reach it (`link/README.md` already says this), and the answer is decided.
- **A turn's class asked by one build and not another.** Logged singly it cannot part: it is asked only after two recorded codes agree, so the set of questions is a function of earlier answers. As a route it is never on the record. Both are sound, and B's is simpler.
- **One tightening of B's list.** "Off it, and on which side" is a plane's side again. The answers are: an edge against a face is on its arc, on its end, or off it; an edge against the solid is the material cell it lies in.
- Logging singly is a sound intermediate state. It over-refuses and never mis-certifies.

### 4. A witness that the kernel chose

**Needed as a statement, and not a new rule for ERROR-DESIGN.**

- A witness is needed. Material is read by crossing parity, which needs a path, and the check's metric readings use real far points.
- The check's corner fans may stay as witnesses. They may not stay as what `Sector::place` reports against.
- E6's attempts clause already covers the mechanism: an attempt leaves no step, and answers only from readings definite over the leaf.
- That a question is never *about* a chosen direction follows from `[intrinsic.contingent]`.
- That a second witness is tried where the first is in band follows from `[verdicts]` ("posed so that the choice does not arise").
- So I would write B's sentence on the link's design page, citing those clauses, and leave E6 as it is. I disagree with B only on where it goes.

### 5. Second order, three worked cases

**(a) A wide corner whose two ends both tie with a curved partner.**
- `a`'s face is z = 0, with a corner from +x counterclockwise to −y (270°). The partner's face is tangent there, with gap `q = c·x·y·s²` to second order.
- The zero set of `q` is the partner pair's own: rays +x, +y, −x, −y.
- +x and −y are the corner's ends, so those two edges run along the section. That is a real coincidence, read as a cut along a bound.
- +y and −x are placed against the real ends and are inside. `q` changes sign at each, so there are two crossings.
- The one sign needed is that of `c`, an eigenvalue of the difference of the two second forms, read as `λ·l²/2` at the arm.
- **Rule:** at a tie of tangent planes the first-order table holds with "the zero rays of the difference of the second forms" (up to four) in place of "the line of two planes" (two).
- The Bernstein form over a wedge in `link/README.md` needs a wedge under half a turn. The eigen form does not.
- A parabolic difference (a cylinder lying on the plane) has one double line: a touch along it, and no crossing.
- Confidence: likely. It is not run.

**(b) A corner in band of half a turn.**
- Ends +x and (−1, 3e-9, 0), reach 1, ε = 1e-9. The partner plane has normal (−0.5, 0.866, 0).
- The codes are −0.5 and +0.5: opposite, so one ray (30°), named by the positive end. The class is never asked, and the pose builds.
- The codes can agree only if both are within about 3e-9 of zero. Then the partner's plane holds both edges to the band, which is a real near-coincidence and refuses rightly.
- With both read Zero, the arc's side is which way the face opens off its edge, `n × e₀`. That needs no class either.

**(c) Two half-turn arcs with the same ends.**
- Both lie in z = 0 with ends ±x. Each arc is oriented: counterclockwise about its own outward normal from its leaving ray.
- **They are the same half exactly when (the normals agree) equals (the leaving rays lie along each other).** Otherwise they are opposite halves and only touch at the two rays.
- The readings are the existing pairing of unit normals and one real ray ahead or behind along another.
- B's sentence said that the ends and senses "must tell them apart"; this is how.

### 6. Who decides what

- **Alters a ratified decision** (waits for Ev): the Canonical places row for `topo::star`, re-stated as the link at a point with `star` for the walk and mint. Nothing else.
- **The present design met by other code** (agents merge):
  - dividers out — `[verdicts]`' instrument rule and `[intrinsic.contingent]`; the convexity sentence is a module doc;
  - arcs by point — `[intrinsic.meaning]`: read the face, not a corner standing for it;
  - answers on the record — E6's attempts clause;
  - the witness sentence — as in point 4.
- **One face or two.** The result may keep one face that touches itself wherever no run passes between its vertices at the point. Both least-document traces keep it, and so does tier 3 (a loop that only touches itself goes to the gate with its record).
- Where a run does pass, and both parts survive and meet at the point alone, the parts then have separate cycles. Tier 3's "its cycles do not meet" makes them two faces, which the lineage's *divided* already says.
- So that is the present design applied, not a question for Ev. It does show in names, and the PR should say so. I disagree with B that it needs a ruling.
- B's correction 1 overstates one thing: at rest a crossed corner is refused only on one point key. On two keys, or at a vertex inside an edge, voids lying apart are a legal touch.

### 7. Order

Every building step can start now. Only the row's re-wording waits, and it can go as an `[ev]` PR alongside.

1. **The arc, its meeting table and the tie clause**, with oracle rows. It changes no body.
2. **True arcs by point to the Boolean's readers** (`recl`'s coincidence, `cone_classes`, `pair_search`). **This cures the most refused documents soonest.**
   - The issue's trial, which did the coincident readers alone, took `b ∪ a` from 39 to 124 right answers, `a ∩ b` from 43 to 124 and `b ∩ a` from 47 to 130, of 194.
   - The other 3,588 documents came out byte for byte the same.
   - My traces say the least document needs nothing more at P for `∪`, and the `LineWedges` row for `−`.
3. **Undivided corners**: the split, the pierce, then vertex–vertex. This closes the P0 row's divider and the two red rows. It is independent of step 2.
4. **The bridge for a run across two vertices** (point 1). It needs step 2.
5. **The check's placing** onto the same arcs.
6. **One answer per pair of cells** on the record.

### The recommendation as I would now state it

A solid at a point is its link, gathered once from all its holds there. Each face's arcs run from a leaving ray counterclockwise to the next arriving ray, and ties of rays are settled by structure, by the line's wedges or by curvature, never by order at first order. Two links are asked how they overlay, and the record holds one answer for each pair of cells. The signs beneath, the turn's class and any direction the kernel chose are the route, under E6's attempts clause as it stands. No divider stands anywhere: the meeting table needs none at first order, and at a tie of tangent planes it reads the zero rays of the difference of the second forms. Minting stays by pair of vertices. Where a run passes inside one arc between two vertices, the reduction first bridges and contracts there, and that one step is unproven beyond seed 1's shape; nothing else depends on it. Only the Canonical places row waits for Ev. Build the arc first, then true arcs for the Boolean's readers, which answers the most refused documents.
