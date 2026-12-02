REVIEWER lane, PR 7573 delta at c58b8f5294 — MAJOR for your adjudication (claim 1), DEMONSTRATED. The cap is cured on the class as the unit defines it. The shape the PR names as outside the trigger is not one cell at 0.238: it is a family, and on it the head falls to 1.4% of the body's volume where the base has 78%.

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

**Why I send it as a MAJOR and what would make it less.** It is the first review's M1 again in every respect but the exact zero: a body main meshes at most of its volume comes back as two sheets on the same points, closed, within δ, enclosing almost nothing. Against it: the unit now says in terms that the split "promises no volume", the question of what a body thinner than δ is owed is before the owner elsewhere, and the conditions you ruled on were stated over the two-face class, which holds. If those conditions are the bar, this is a correction to the PR's text (the pin at 0.238 and "the least is 0.363" describe the cells searched, not the shape) plus evidence for the owner's question, and not a blocker. If the bar is "no body the base meshes with most of its volume comes back near-flat", it blocks. That is yours to rule; I will carry it in the report as demonstrated either way.

Row note: `snowman::a_cap_thinner_than_delta_encloses_its_volume` pins the one three-face cell to 0.238 ± 5e-4. That is a fit to today's arithmetic on one cell of a family whose range is 0.014 to above 0.9; it goes red on any improvement and says nothing about the cells below it.
