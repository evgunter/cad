# PR 7573: a second MAJOR from the delta review of c58b8f5294 (the three-face family), and a measurement

Confirm receipt in one line. Measure before building; nothing here is ruled yet.

## The finding, as the reviewer sent it

The cap is cured on the class as the unit defines it (the reviewer's own 1,520 two-face cells: none refused, flat or non-positive, least head/base 0.552). The shape the PR names as outside the trigger is not one cell at 0.238: it is a family.

**What the PR says.** "The three-face cap (a cap that also meets the box's face) is outside what the trigger reaches: it meshes positive at 0.238 of the body's (the merge-base's 0.656), pinned as measured", and of its 636-cell class "none is flat, negative or refused; the least is 0.363 of the merge-base's volume".

**What I measured**, same probe on both trees (base `401ffb83b5d3`, head `c58b8f5294`). Body: `ball_poled(1, origin, y)` less `brick((bx, 2), (-2, 2), (-2, 2))`, met with the half space `n·p ≥ 1 − h`, `n = dir(lat, az)` as `snowman.rs` spells it; every cell with fewer than three faces dropped. bx 0.5, 0.2, 0.8; h 0.003, 0.01, 0.03, 0.08; lat 40 to 88 by 6, −50, −70; az 0, 20, 90, 300; plus a ball less two boxes; δ 1e9, 1, 0.3, 0.1, 0.03, 0.01, 0.003, 0.001. Reference for "the body's volume": the base's own mesh at δ 0.001. 2,048 cells with a reference, 264 bodies.

head below 0.02 of the body's:   3 cells   (base: 0)
head below 0.05 of the body's:  16 cells   (base: 0)
head below 0.10 of the body's:  22 cells   (base: 0)
head below 0.25 of the body's: 116 cells   (base: 18; the base's least anywhere is 0.162)
head under half of the BASE's volume: 113 cells (99 three-face, 11 four-face, 3 of the two-box bodies)
head non-positive: 0. head refused where base meshes: 0. `check_mesh` Ok on every cell.
least head/base ratio 0.018.

Raw lines, two of the worst (kinds, per-patch triangles, positions, signed volume):

base  c3 box0.8 h0.03 lat-50 az0  δ 1e9, 1, 0.3: ["Sph","Pla","Pla"] tris [20, 8, 2] pos 17 vol +2.157266e-3
head  c3 box0.8 h0.03 lat-50 az0  δ 1e9, 1, 0.3: ["Sph","Pla","Pla"] tris [8, 8, 2]  pos 11 vol +3.859458e-5      (0.018 of the base; 0.014 of the body's 2.7508e-3)
both  the same body at δ 0.1: tris [10, 8, 2] pos 12 vol +1.693871e-3 (identical on both trees)

base  c3 box0.5 h0.01 lat40 az300 δ 1e9, 1, 0.3, 0.1: ["Sph","Pla","Pla"] tris [18, 2, 8] pos 16 vol +2.362168e-4
head  c3 box0.5 h0.01 lat40 az300 δ 1e9, 1, 0.3, 0.1: ["Sph","Pla","Pla"] tris [8, 2, 8]  pos 11 vol +1.140002e-5     (0.048 of the base; 0.038 of the body's 2.9960e-4)

On the head the sphere patch has n − 2 triangles on its boundary points and no other point (11 positions, all boundary), as the snowman's cap had at the frozen head. The mesh is not the plane disc twice only because two of the sphere's boundary points lie on the box's arc, off the cap's plane; that sliver is the 1 to 5%.

**Is "outside the trigger by its definition" true of it?** Yes, and that is the finding. `join::census` pairs a triangle only when all three corners are chord points of edges whose two faces are F and G. One corner on the box's arc (an F–K point) disqualifies the triangle, so a sphere patch that is otherwise all cap-circle points never pairs with the cap's plane. In the worst cells above the sphere face has 8 triangles and takes no split at all. The definition excludes the shape; the shape is not rare (any thin cap or sliver clipped by a third face) and is not bounded at 0.238.

**Is it the only shape outside?** In what I ran, yes: it is the only family that loses volume. My two-face class is clean on both trees (1,520 cells: caps under three pole frames and five cut directions, lenses on and off axis and unequal, cylinder segments, two cylinders, cone tips, a tube wall, a torus sliver, scales 1 and 1e-3; 0 refused, 0 flat, 0 non-positive, least head/base 0.552). Sphere against cone lenses are clean. Sphere against cylinder lenses refuse `UnsupportedCurve` on both trees.

Row note: `snowman::a_cap_thinner_than_delta_encloses_its_volume` pins the one three-face cell to 0.238 ± 5e-4. That is a fit to today's arithmetic on one cell of a family whose range is 0.014 to above 0.9; it goes red on any improvement and says nothing about the cells below it.

## What I make of it

The conditions the pair trigger landed on (no body lost; no cell flat or negative where the base is positive; under 1% of triangles) all still hold: nothing here is flat or negative. But 113 cells under half of the base's volume, down to 1.4% of the body's where the base has 78%, is the first review's MAJOR again in everything but the exact zero, and the family is not rare (any thin cap or sliver clipped by a third face). I am not ruling it a blocker or not a blocker on the wording of a condition; I want the alternative measured first.

When the designers weighed this, two wider triggers were set aside unmeasured, and you were told to drop them from the runs: "own point" (every inside side between two of a face's own boundary points: rejected for doubling every plain band) and **"held by one face"** (a side both of whose ends are chord points the face shares with ONE other face). The second was rejected on two grounds: that it over-fires where the neighbour lays a row, which nobody measured, and that it puts the faces across back into a patch's memo key, which is true of a lane doing it and not of the join doing it (a patch the join splits names no memo entry already). It is also, in effect, what the base did on the trimmed arms, and it contains the pair trigger: every side of a triangle whose three corners are F–G points has both ends on G.

## The measurement

Behind a local switch, on top of your merge of main (or on `c58b8f5294` if the merge is not yet clean: say which), with the foot as the split's point:

- **H1: "held by one face" at the join.** `join::census` also splits an inside side of F whose two ends are both chord points F shares with one face G (ends of chord segments of edges whose two faces are F and G), whatever G's patch holds.
- **H2: the same, where G's patch also has an inside side both of whose ends F shares with it** (the mutual form, as the pair trigger is mutual). Say on which bodies H1 and H2 differ.
- Against: the head (the pair trigger), and the base.

Read, for each: (1) the reviewer's three-face family as constructed above (the ball less a box or two, met with a half space; every cell with three faces or more; δ 1e9 down to 1e-3; volume over the base's own mesh at δ 1e-3): cells under 0.02, 0.05, 0.10, 0.25 of the body's, cells under half of the base's, least ratio, refusals, non-positive; (2) your 636-cell class and the bored ball's table: conditions (a) and (b); (3) the overhead, condition (c): triangles and positions over `mesh` and `sweep`'s meshing modules against the head, per lane and chart, and BY NAME the bodies outside any thin class on which it fires (a dome on a pipe at coarse δ, an ear of a trimmed face beside one neighbour), with what each gains; a cylinder or cone band between two rims must not move (its diagonals join two different faces: confirm); (4) refusals from `held` on the new pieces, by cause; (5) which rows red and why.

Send the table when it is in, before repairing anything else; the ruling follows it. The row `snowman::a_cap_thinner_than_delta_encloses_its_volume` pins one three-face cell at 0.238 ± 5e-4: whatever is ruled, that pin goes (it is a fit to one cell of a family that ranges from 0.014 to above 0.9), and what replaces it follows the ruling.
