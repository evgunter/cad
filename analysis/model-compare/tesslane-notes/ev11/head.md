**One thing to decide, in the diff: two additions to `[mesh.sizing]` in `crates/mesh/README.md`, one under each of two bullets you approved ("Rim chords use the face's grid step", your S29 review; "The lattice keeps clear of the boundary", your PR 6966). Two designers weighed it over eleven rounds and sign the same text, word for word. Nothing here merges until you answer.**

**This replaces the text this PR opened with.** Measurements that arrived after it opened showed three of its sentences wrong ("What the measurements changed", below). If you read the earlier version, this is the one to answer.

This is the cure PR 8752 said would come separately: the fold that has to be mended before N can come down.

**The defect.** The mesh draws a boundary circle (a rim) as straight chords. The sliver of a face between a chord and its arc is that chord's *lens*: the face's chart counts it inside the face, and the mesh's outline leaves it outside. A point in a lens, joined to its chord, makes a triangle wound into the face, which `[mesh.winding]` refuses. Nothing in the mesher knows the lens today. It shows when a chord's sag reaches across the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ. At its worst it is silent: a disc with a small hole inside an outer chord's lens comes back with the hole filled and nothing refuses (measured; `work/tesslane/a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses.md`, P1).

**Is this the right cure?** Recommended: yes, both additions.

1. **A lattice node (a point of the mesher's own grid) that a fold joins to two boundary points is taken out for good,** and the face is triangulated again; no point is added. Today's cure adds the folded triangle's centre, which lies in the same lens nearer the rim, so it cannot succeed at any budget (measured: 18 and 31 rounds walking onto the rim). A face that meshes today is untouched, because the rule acts only on a fold.
2. **On a plane, cylinder or cone face, a boundary point in the lens of one of that face's chords gives that chord one more point,** at the point of its arc nearest the offender. The step that picks every edge's points, before any face is meshed, makes the cut, so both faces on the edge share it. It is stated for those three surfaces because they unroll flat: there a boundary point in a lens means the chorded outline crosses itself or a hole has landed outside its loop, and no mesh of that outline is the face.
3. **Every other fold keeps today's cure and today's refusal.**

**What the measurements changed** since this PR opened:
- *Rule 1 was "a point joined to a chord it stands past".* On the thin torus that leaves four folds whose node shares no chord with them, and no mesh (measured). The rule that meshes it is the one above: any fold with two boundary corners.
- *Rule 1 said "a point the mesher placed".* Taking out points the fold cure or the δ correction added brings them straight back, and the two cycle: 21 of 48 sphere-pole cells that mesh today then refuse (measured). Confined to lattice nodes, no outcome changes on those cells or on the `mesh` ci set, 495 of 495 (measured).
- *"A fold of boundary points alone refuses at once" is withdrawn.* On the faces that take cure rounds today, 70 of 102 folds are of that kind and today's cure mends them (measured). They keep it.
- *Rule 2's test was "past a chord, with its foot inside the chord".* Read on the straight chord it fires across a plain cylinder at an odd chord count; read on the chord's whole curve it fires on a dovetail slot's corner, a face with nothing wrong (computed by a designer; the second since measured). The lens test above fires on the frustum, the flat ring and the filled hole, and not on plain cylinders, plates with holes or a dovetail slot (measured, next paragraph).

**Counted** (trace 7i: a throwaway hook after the chord pass, no cut built). Read in space, the lens test fires on no plane, cylinder or cone face that meshes right today, at eight pieces a turn and at five. Over the `mesh` ci set (2,018 meshings, 20.85 million pairs of a chord and a boundary point at eight) it fires on 4 pairs, all in one body its own test holds to a refusal (a thin D prism). It fires on the frustum (3 pairs), the flat ring (3) and the filled hole (16), and on none where the same disc meshes right. The nearest-point test it replaced fires 157 times in that set, on bodies that mesh right among them (a notched pipe), and on a dovetail slot's sides, plain and with a curved bottom, so that counter-example is measured. With their chords cut by hand where the test names, the flat ring and the filled hole mesh clean, the hole present. On torus faces the same test fires on right meshes, which is why the rule does not name the torus. Not read: the slow set and `sweep`.

**One sentence is with the designers again; the rule is not.** On the frustum at one height (0.0231, radii 0.95 and 1) main refuses with a strict fold and the test fires, but the unrolled chords do not cross (they cross only below 0.0228, computed). The test is right there and the cut is needed; the first addition's reason ("such a face unrolls flat, so … the chorded boundary crosses itself, or its loops no longer nest") says a little more than is true of that face. I have asked both designers for the sentence they sign in its place and will put it here and in the diff. If you answer before then, your answer is taken for the rule, and the reason sentence follows.

**What you would see.** Rims change only where a point stands in a lens. On the measured frustum at δ 0.0728 the large rim goes from 9 chords to 12, uneven (15° to 40°), and the small rim keeps its 8. PR 8752's clause is unchanged (the walked cylinder's quarter turn still binds), and so are the clearance box and its planned move to 1/2, which would not reach a lens.

**Measured** (the traces are in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`, 7a to 7h):
- The frustum folds at three chords, as computed. With its large rim split by hand at the three points rule 2 names, it meshes closed at both δ that refuse today.
- A flat shoulder ring of the same radii refuses on the planar lane at the same δ, under a crossing-boundary error whose comment calls a valid body corrupt. So the defect is not the cone's alone, and it is narrow: 3 δ of 42 on that ring.
- With rule 1 (hacked in, not committed), the thin torus meshes closed and outward at 8 pieces a turn (14 nodes out, 2 rounds), and the torus face that refuses at 5 pieces a turn meshes (2 nodes, 1 round).
- On a torus, a far rim's point reads past a chord at any tube thickness (0.25, 0.1, 0.01 alike), so the torus and the sphere are left out of rule 2.

**Not built, not run:** rule 2's cut (its test is counted, above); the slow set and a release build under rule 1.

**Sooner, and not waiting on you.** The filled hole is being stopped by a typed refusal where the mesher decides what is filled (`crates/mesh/src/region.rs`). Both designers: it can only refuse a mesh that would be wrong, so it is not this decision. Rule 2 then mends those faces and the refusal stays as a backstop.

**Not chosen**, each by both designers:
- *Keep such points from being laid in the first place*, the way the clearance works. The test it needs also flags points across a thick tube, and it moves meshes that are fine today.
- *Take out every point the mesher placed.* Measured to cycle.
- *Cut on every surface.* On a torus a far rim's point reads past a chord with nothing wrong.
- *One chord count for both rims of a face.* It chords a taper's small end as its large end, and removes the width PR 8752 rests on.
- *A finer even count.* 71 chords for a face a thousandth of its radius wide, where a cut adds one to three points.
- *Refuse only.* True, but an everyday chamfer still refuses at some δ.

**Not covered.** Sphere faces beside a pole at the tightest tolerance still refuse; that has its own row. A fold on a point the cure or the correction added still refuses when the rounds run out; none has been seen.

**After your answer.** The unit that builds it stacks on this branch and the two merge together, so the README does not say what the code does not yet do. Left to the code: where "nearest" and "the face's side of the arc" are measured on a cone or cylinder (the designers read it as in the unrolling), the cut's round budget and its typed refusal, and rule 1's rounds. The rows are `work/tesslane/a-shallow-frustum-walks-into-a-fold.md` (P1) and `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2).

**One citation I could not confirm.** Designer A's section gives "no lane reads its neighbour" as your ruling in PR 7485. PR 7485 is your decision that a side two faces both make is split at one shared point; I did not find that sentence in it or in the README. Rule 2 does not rest on it: the cut is in the chord pass because both faces on the edge must share the new point.

**The designers' own words** follow: each one's final section whole, then its first report from before either had seen the other's. The replies of the rounds between are superseded by the final sections; I can post any of them here if you want one.
