# B — a loft that ends at a single point

**Terms.** An *outline* is a loft section as today: a profile, with its loops. A *tip* is the point a loft ends at. The *station* of a section is the list of slides and spins that carries the first outline's plane to it. A *slab* is the stretch between two neighbouring sections. A *strut* is a seam of the loft, through one point of each section; the *match* is the stored rule that gives the struts. *v-degree* is the interpolation degree along the loft.

## Recommendation

**Each end of a loft is an outline, closed by a flat cap, or a point, closed by nothing. Between its ends a loft runs through outlines only.** (sure of what it means, 1 to 6 below; likely on the type in 1, whose close rival is the first alternative)

1. **The point is an end of the loft, and not a kind of profile, a tiny outline, or a new operation.** The document holds the loft's outlines, one or more, and optionally a tip before the first and a tip after the last:

       Loft { start: Option<Tip>, first: Read, first_id, then: Vec<LoftSection>, end: Option<Tip>, matching, v_degree }
       Tip  { station: Vec<StationMove>, id }

   A point between two outlines, and a loft of points alone, cannot be written. One outline and one tip is a pyramid or a cone. One outline and two tips is a spindle.
2. **The point stands at a station, as every section but the first outline does**: the origin of the frame that the station reaches, in the first outline's axes. So its numbers are ordinary lengths and angles, moved by a dimension or a formula. No geometry is read, and no mate moves it.
3. **The wall is the one the loft already means.** "What a loft's wall is" gives `Σ L_k(v)·P_k(u)`. At a tip `P_k(u)` is one point for every `u`. Nothing else is stated, at any v-degree.
4. **A tip has nothing to match.** Every strut that reaches it ends there. The match speaks of outlines only.
5. **The tip is one vertex, named as the loft's tip at that section.** That end has no cap and no rims.
6. **An outline with a hole refuses beside a tip**, as valid and not built.

**Why it is right.** A loft is a family of closed curves joined point to point. Its body is what the walls enclose once the two ends are closed. A flat cap closes an end curve that bounds an area. A curve that has shrunk to a point is closed already. So "outline or point" is a property of an *end*, and the type says so.

## Premise check

- **The gap is real**, and the row is right that a tip is not today's "a wall that comes to a corner" with all struts together. The reason matters for the build. A section whose struts all meet at one vertex of a *loop* still has the loop to go round, between two of them, and which two is undecided (`Orders::search`, `goes_round_anywhere`). A point has no loop. The two must be different values, and a tip must not be coded as a loop with one place. Taken out of the search, a tip leaves the order to the outlines, and one outline always gives one order. (sure)
- **Correction: three sections at v-degree 2 do not give a smooth nose.** At the tip the walls leave along `Σ L_k'(1)·P_k(u)`, which differs from `u` to `u`, so the end is still a cone point, with curved flanks. A rounded nose needs a condition on that derivative. That is another feature, and its natural home is the end's slot (see "Reversible").
- **Correction: a higher degree waits only in part.** `CornerRimDegree` refuses because the kernel interpolates weighted control points and a point has no weights. Where every outline gives a wall the same weights (all polygons; circles cut in the same arcs), giving the tip that row of weights is exact now, and the probe below builds both. Only unlike arcs wait for `work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`. (likely)
- **The point need not be placeable by a mate.** A mate relates bodies, and the tip is inside one body's definition. No section of a loft can read a pose today, because a loft computes in its first section's coordinates and reads no frame. If sections are ever to follow geometry, that is one feature of the station, for outlines and tips alike.
- `docs/KERNEL-VERBS.md` already lists "Loft to a point" as missing and offers "revolve; planes". Those do not give a tip off the axis of a circle, or a tip that follows a drawn outline. The row retires with the work.

## The details, each following from the rule

**The first slab from a tip is always sound at v-degree 1.** Projection from the tip carries the outline's plane one to one onto the directions of the walls. So a simple outline of any shape, convex or not, gives walls that meet only at their struts and the tip, wherever the tip stands off that plane. No such slab twists, folds or has a seam that turns, since along a line through the tip each wall has one tangent plane. Its volume is a third of area times height. (sure) What can still collide is another slab, or a tilted outline further on, as today.

**Off the plane.** The one question of a tip's place is its signed distance from the plane of the outline beside it, a length read against the band. Zero is flat and refuses (`DegenerateStacking`), the wrong side refuses (`ReversedStacking`), and in band it refuses undecided. The wrong-side message has to say "put the point before the outline", since today's says to reorder the sections. A point has no plane of its own, so the check that the far section faces forward is not asked. These depend on values, so evaluation judges them and no edit door does ([recipe.doors]).

**Match.** `in_order` needs equal vertex counts among the outlines, and `wrap` needs them convex and parallel. The tip is left out of both. With a single outline there is no pair to match, so every match gives the same body, and `wrap` has no reason there to refuse a concave outline. A `struts` list has one end per outline and none for a tip. The tool writes `in_order` and does not show the row until there are two outlines.

**Walls at v-degree 1.** A side gives a flat triangle. An arc gives a piece of a cone, circular where the tip is on the arc's axis and oblique otherwise. A spline gives the exact rational cone over it. DESIGN [surfaces] and Ev on PR 10347 already settle that a loft's flat wall is a plane and its circular cone a cone (`work/sectarms/a-lofts-flat-wall-is-stored-as-a-spline.md`, PR 11433 open; `a-lofts-cylinder-or-cone-wall-is-stored-as-a-spline.md`). A tip is the strongest case for both. A triangle is a plane by construction, with no margin to read, so a pyramid should be a body of plane faces, the same as one cut by planes. Through more outlines each slab is ruled at degree 1, and at degree 2 or more one wall per side runs through every section to the tip.

**Names.** The tip has the id a section has, minted the same way. The vertex is a new role, `LoftTip(section id)`. A wall and a seam that reach the tip name it as their place on that section. An edit from outline to point drops the cap, its rims and its vertices, and renames the walls and seams of the slab beside it. Selections of those refuse and are not re-pointed. The other cap and, at degree 1, the other slabs keep their names. **`SetLoftSections` lets a section keep its id when it changes from outline to point and back**, so going back with the same profile brings every old name back, and the selections with them.

**Holes.** The rule has a meaning there: every loop runs to the tip, and the inner and outer walls touch at that one point. DESIGN [topology] represents that as two vertices at one point with a record. So the refusal is `Refusal::Unbuilt`, not a fault of the input. It says what to do instead: loft the outline without its hole, and cut it with a loft of the hole to a point of its own. The kernel does not choose a second point for the hole ([intrinsic.no-guess]).

**An hourglass** is two lofts that share a point. Each is one solid with one meaning, and the union or assemble that joins them records the touch. Inside one loft it would make a verb that sweeps one piece of material return a pinched one.

**The viewer.** With one or more outlines picked, the Loft tool offers *End at a point*, for either end, and the end's row switches between outline and point. The point starts one step above the outline beside it, over the middle of its box, as slides the author edits. That is a proposal of numbers, like the step today. The panel's station draft is kept across a switch. **Python**: `Node.loft(first, then, matching, v_degree, start=None, end=None)`, each a list of station moves.

**The kernel's door** takes the same shape. `Lofted` says for each end `Cap(face)` or `Tip(vertex)`, in place of `top` and `bottom` faces that always exist.

## Alternatives

- **A section is an outline or a point, in one list** (`LoftSection { shape: Profile | Point, .. }`). This is the close one. For it: one list, one edit to switch a row, section numbers and slots that do not move. Against it: a point in the middle and a loft of points can be written, so the door has to refuse them; a strut needs a placeholder end at a point; and if the first section is a point, the loft loses the outline whose axes and drawing frame it stands in. If the uniform list is preferred, the meaning, walls, names and refusals above all hold unchanged, and "all stations are in the first outline's axes" has to be stated.
- **A profile that is a point.** A `Profile` is a region, and extrude, revolve and sweep would each need a refusal for a value only the loft can use.
- **The point is a datum or a `Point` variable.** A `Point` is only ever read off geometry, or built from poses that were ([variables.poses]), so an author would need a body with a vertex at the tip before drawing the tip. A loft also has no space to read one in.
- **A verb of its own (pyramid, cone, "extrude to a point").** It would repeat a loft's walls, names and matches, and could not go through two outlines and then to a tip. [one-way]
- **A tiny outline is collapsed to a point.** It guesses, and ε would choose the topology.
- **Leave it: revolve, or planes.** Coherent, and it loses because an oblique cone and a spike from a drawn outline have no exact form then, and the tiny flat that authors draw is a feature nobody meant.

**Reversible.** Moving between the two type shapes later is a rename of fields. The ends shape is also where an end's tangency would go (a rounded nose, or a loft that leaves its cap square), since that too is a fact about an end.

## Ratified text

Nothing in `docs/DESIGN.md` changes. `crates/sweep/README.md` gains, first under the loft: "**Each end of a loft is an outline, closed by a cap, or a point.** A point is one place for every strut, so it takes no part in the match and has no cap. Between the ends a loft runs through outlines only." Two sentences there are re-worded, with no change to what they decide: "a seam through one point of every section" (every outline, and the tip where there is one), and in "A wall that comes to a corner", "no section holds them all at one" (no outline does). `geom-brep`'s and `names`' pages gain the tip as a place on a section. The explicit match is Ev's own (PR 9154: "multiple explicit ways to indicate correspondence", with no implicit pairing), and this keeps it: a tip is the one place where no pairing exists to be implicit about. The page on corners is agent-written (commit 9f0b37e5728), and I found no ruling behind it.

## What a tip is to the finished body today

I ran a throwaway change to `loft_body` that replaces the last section by a point (f64, ε 1e-9; uncommitted, in `/root/.local/share/cad-work/lm-pt-b`, as `probe.patch` here, output in `probe.log` and `probe2.log`). The only new topology is that the face the sweep would leave as the top cap is the last wall.

| Body | Finish | Volume | Mesh, δ 1e-1 and 1e-2 | Cut at z = 0.5, keeping the base | Cut, keeping the tip |
|---|---|---|---|---|---|
| square, triangle, L; tip over it and far outside it | passes | exact, area × height / 3 | watertight | **refuses** `ChartSingularityUndecided` | builds, right volume |
| circle, on and off the axis | passes | exact | watertight | **refuses**, the same | builds, right volume |
| two squares then a tip, v-degree 1 | passes | exact | watertight | builds (the cut misses the tip's slab) | builds |
| two squares, and two circles, then a tip, v-degree 2 | passes | squares match my own integral, 4.608069; circles not checked | watertight | **refuses**, the same | builds |

A point in the outline's plane refuses `DegenerateStacking`, and one under it `ReversedStacking`.

**So a tip needs nothing new from tier 3, the volume or the mesher.** Two things around it do matter:

- **Cutting the tip off refuses**, for the known cause in `work/restfront/a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest.md` (P1). Truncating a pyramid is an obvious second step, so a tip raises that row's worth.
- **The coming embedding gate would refuse most tips while their walls are splines.** `topo::clearance::embedded` refused every v-degree 1 body above, on its pair budget, a `BandGap` or `Departure`, after 15 to 170 s. Both v-degree 2 bodies pass. The square and L pyramids again, on the same four tips but with plane walls (`topo::test_support::meeting::posed_pyramid`) are all `Embedded`, in 0.04 to 0.17 s. So PR 11433 and the cone row should come before that gate, and an oblique cone still needs `work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md`.

**Not checked:** Interval and Dual scalars, STEP export of a tip, other ε, a tilted neighbour, and tips at both ends.

**For the orchestrator, off the question:** in the row, "a smooth nose through three sections" should be corrected as above; and the four done-when bodies (square and circle, on and off axis) already finish and mesh on spline walls.
