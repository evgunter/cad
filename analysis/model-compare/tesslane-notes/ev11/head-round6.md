**One thing to decide, in the diff: two additions to `[mesh.sizing]` in `crates/mesh/README.md`, one under each of two bullets you approved ("Rim chords use the face's grid step", your S29 review; "The lattice keeps clear of the boundary", your PR 6966). Two designers weighed it over six rounds and recommend the same text. Nothing here merges until you answer.**

This is the cure PR 8752 said would come separately: the fold that has to be mended before N can come down.

**The defect.** The mesh draws a boundary circle (a rim) as straight chords. The sliver of a face between a chord and its arc is that chord's *lens*: the face's chart counts it inside the face, and the mesh's boundary leaves it outside. A point in a lens, joined to its chord, makes a triangle wound into the face, which `[mesh.winding]` refuses. Nothing in the mesher knows the lens today. It shows when a chord's sag reaches across the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ.

**Is this the right cure?** Recommended: yes, both additions.

1. **A point the mesher placed stands in a lens** (a thin torus less a box). It is taken out for good and the face is triangulated again; no point is added. Today's cure adds the folded triangle's centre, which lies in the same lens nearer the rim, so it cannot succeed at any budget (measured: 18 and 31 rounds walking onto the rim). A face that meshes today is untouched, because the rule acts only on a fold.
2. **Another boundary point of the same face stands in a lens** (a shallow frustum: its rims are chorded separately, in 9 and 8 pieces, and cross). No lane can mesh a boundary that crosses itself. The step that picks every edge's points, before any face is meshed, cuts that chord at the offending point. This is stated for plane, cylinder and cone faces, whichever lane meshes them: those unroll flat, so there "a boundary point past a chord" means exactly that the boundary crosses itself.
3. **A triangle of boundary points alone that is still wound into its face** (a tube thinner than its rim's sag) refuses at once under its own name, saying the chords are the cause and δ is the lever. The centre cure stays only for folds beside a sphere's pole.

**What you would see.** Rims change only where a point stands past a chord. On the measured frustum at δ 0.0728 the large rim goes from 9 chords to 12, uneven (15° to 40°), and the small rim keeps its 8; a rim with no point past a chord is left as it is. PR 8752's clause is unchanged (the walked cylinder's quarter turn still binds), and so are the clearance box and its planned move to 1/2, which would not reach a lens.

**Measured** (the traces are in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`):
- The frustum folds at three chords, as computed. A flat shoulder ring of the same radii refuses on the planar lane at the same δ, under a crossing-boundary error that calls a valid body corrupt. So the defect is not the cone's alone, and it is narrow: 3 δ of 42 on that ring.
- On the torus face that refuses at N = 5, two nodes stand past a chord.

**Still being measured**, none of it able to change the text: the frustum with its large rim split by hand at the three points (expected to mesh closed); the torus faces with the nodes that stand past a chord left out (expected to mesh; PR 8752's "5 is expected" waits on the N = 5 one); and one read of the fold test across a thick tube. I will add what they find here.

**Not chosen**, each by both designers:
- *Keep such points from being laid in the first place*, the way the clearance works. One designer began here. The test it needs also flags points across a thick tube, and it moves meshes that are fine today.
- *Cut on every surface.* One designer began here. On a torus a far rim's point reads past a chord at any tube thickness, which is no crossing.
- *One chord count for both rims of a face.* It chords a taper's small end as its large end, and removes the width PR 8752 rests on.
- *A finer even count.* 71 chords for a face a thousandth of its radius wide, where a cut adds one to three points.
- *Refuse only.* True, but an everyday chamfer still refuses at some δ.

**After your answer.** The unit that builds it stacks on this branch and the two merge together, so the README does not say what the code does not yet do. What is left to the code: the new refusal's name, the budget of the removal rounds, and how a point a hair from a chord's end is decided. The rows are `work/tesslane/a-shallow-frustum-walks-into-a-fold.md` (P1) and `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2).

