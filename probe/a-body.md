A split no longer cuts a corner by a direction of its own. A corner of half a turn or more is read whole, from its own two edges.

This is the first part of step 3 of the design in PR 11819. It builds on PR 11877, which is merged.

## What was wrong

A face has a corner at a vertex: the directions between two of its edges. The split cut each corner of half a turn or more in two, along a bisector that is no edge of the solid, and asked which side of the plane that bisector is on. The answer stood on the record, so where the cut was put decided whether a pose refused or a box parted from its members.

## What changes

**What a corner passes between its two edges is read off the two** (`corner_pass::sides_passed`). The plane crosses the face's tangent plane in a line. Which of its two rays lie in the corner is the meeting table's question (`link::arc::ends_by`), read off the edges' own sides; how far the corner turns is asked only where they do not say. A side of the plane that neither edge is on is an entry of the vertex's cycle by itself (`Entry::Between`), and holds no direction.

- **An edge that leaves along the plane** is taken by its bend, and the corner beside it by which way the face goes past that edge (`SplitRuleRead::Sweep`).
- **An edge that lies in the plane only because it is short** says nothing of its corner's farther points: a side 0.1 long is in the plane at any bearing while its face reaches 20 and stands off. So a corner under half a turn between such an edge and one off the plane passes nothing, and only its turn is asked. In a wider corner the edge is along the plane's line where its end is on that line, in the face (`Aside`), and otherwise on the side that its direction is on at the face's reach (`Bearing`). `EdgeSide` says in its type which of the two an edge is, `Off` or `Held`.
- **A curved wall** is its tangent plane to first order alone, so where the plane is not told from that at an edge held in it, the vertex refuses.
- **Where both edges leave along the plane**, rule (a)'s reading of the face over its reach says whether the plane crosses the face there or lies along it.
- **At a cone's apex** the corner is a fan of rulings. The rulings where the plane's side is extreme are witnesses of the one answer, and no entry.
- **The join** asks whether a plane face is crossed at all as rule (a) does, over the face, and not over how far apart its crossings stand.

**`vertex_section` reads whole corners too, where neither edge lies in the plane.** A plane tangent to a wall that bends both ways, a ring on its inner side, enters it along two lines. That is `link::forms::off_plane`: how a wall stands off its own tangent plane, which is all that it reads. How two bent walls part comes with the pierce, which needs it. The split never asks it, since it refuses a sphere's and a torus's corners by type, as before. A corner with an edge in the plane is still taken to hold the section along that edge alone, as on main. A Boolean loses by that: a notched ball against a face in band of the notch's floor, a new P2 row.

**A cut's line is read at the face's reach** (`star::germ_line`), where rule (a) read the face clear, and not at the edges' own.

**A join that fails beside a side like that names its vertex.** Which of a short side's two ends the plane goes by is in the band, so a crossing can stay without a partner. That was `UnpairedCrossings` or `DegenerateSection`, which read as the kernel's fault. Asked only once the join has failed, the split looks for such a side, or for an edge that bends back to the plane within the band, and refuses as `SliverSector`.

**There are two readings of a corner in the tree until the next part.** The pierce and vertex against vertex still take divided corners. `Star::undivided` with `corner_pass` is the design, and `Star::walk`, `Star::refine` and `star::place()` go with the last of their readers. The module docs and step 3's row say so, and DESIGN's *Not yet* now names the Boolean alone.

## What answers now, and what refuses otherwise

- **A slab hinged on the plane along one of its sides** (2 along the side, 100 deep, tilted by half the band per unit) refused `ConsecutiveOnSectors`, and answers: whole below the plane, or a wedge cut off, by the sign of the tilt. Of 112 drawn poses of that depth 90 answer, with the right volumes, where main answers 64.
- **Slabs with a short side beside long ones, and thin or low bodies cut beside an edge**: the two reviews' generators, below. Most of what is gained is a corner that main refused on consecutive edges.
- **A long cylinder grazed about its seam, a cone grazed along a ruling, and the strip 1 deep** still refuse, now at the vertex as a sliver (`SliverSector`), where they had ended in the join's invariant or on consecutive edges. Three rows pinned those outcomes and are re-pinned.
- **Two rows at ε 1e-6**, a plane through the apex of a cone of 30° or 45°, holding the seam and turned a milliradian: `ConsecutiveOnSectors` on main, and `SliverSector` at the seam's foot here. The apex was never the cause. The base circle rises off the plane at the foot and bends back within the band; the vertex takes the rise for its side, and the crossings take none. The row in `splitdoor` has the trace and is P1, and the cure has a row of its own in `pointlink`.

## Measured

**The two reviews' generators**, main against this head, by volume and by outcome, at ε 1e-9, 1e-6 and 1.37e-12. The first has tilts of a few bands on every pose, so it counts alike at all three.

| | Poses | Right on main | Right here | Lost | Wrong |
|---|---|---|---|---|---|
| Report A's slabs, 5,388 seeds | 32,274 | 9,607 | 15,963 | 2 | 0 |
| Report B's bricks, wedges, notches and L's, ε 1e-9 | 214,272 | 137,297 | 138,496 | 0 | 0 |
| the same, ε 1e-6 | 199,392 | 128,685 | 129,562 | 0 | 0 |
| the same, ε 1.37e-12 | 214,272 | 137,961 | 139,268 | 0 | 0 |

Report B's volumes are checked by their sum and against main's, report A's against a count of their own.

**The two that are lost** are seeds 434.5 and 1600.1. Each has both edges of a corner in the plane over their own length, and one of them 1.4 and 1.3 of the band's zeros off it at the face's reach, which is neither on it nor off. The vertex refuses by name. Main answers them because it does not read that far out.

**A third generator, of mine** (7,486 slab splits): 4,763 right on main, 5,514 here, none lost, none wrong. The head that was reviewed had 5,565 right with 105 lost. The 51 are the price of the rule: an edge that is in the plane by its shortness alone does not say which way the corner goes.

**Both reports' splits of drawn bodies**, some of them again through the cut's own vertices, at ε 1e-9 against main at ee765e78084: 6,888 of prisms, turned bodies, lofts, Booleans and touching boxes, and 9,130 of prisms and turned bodies. Every line is alike, the outcome, both volumes, and in the first the names. None is wrong against a count by membership, which the lofts do not have.

**1,047 splits of prisms and turned bodies through their own vertices**, against main at ee765e78084: no answer and no volume differs. Each was also read over boxes that move the plane by 0, 1e-13 and 1e-10, against three members. No box that certified on main is lost. Of the 211 that are open on main at all three widths 33 close at all three and 10 at the first two, and one parts, as follows.

**One box goes from open to parting**: a turned body cut by a plane through a vertex. It stands open on main at every width, zero among them, at a direction that the kernel draws. Here it closes with a record that differs from its members' in the order of two crossings on a conic, one of which stands on the conic's branch cut. Eight others part on main, and part alike here. The row is `leafrecord/a-conics-crossings-are-ordered-from-its-branch-cut-so-one-on-the-cut-parts-a-box`, P1.

**What rule (b) did with a direction of the kernel's.** It sent a cut that lay in the plane between two like sides to that side. That came up in 3 of the 1,047 splits, and all 3 have the same answer without the cut.

**Booleans of a plate and a post whose sides tie** (1,200 poses, whole records, at `f64` and over a box) and **PR 11877's 194 documents in six operations** (3,782) are as on 5c43756ba3b, counted before the review's fixes. They read nothing that this PR changes but the code that the Boolean shares with it.

**The slabs of report A as Booleans** against a half-space block, 399 of them, and each again with a pocket that makes its top touch itself at the corner: 1,596 operations, alike on main and here. 223 answer, all right. **The notched ball** against 8 heights of face, 64 poses in three operations: alike.

## Rows

- `corner_pass`: a corner of every width from every start, against its own directions walked one by one, its expected list written by hand; a short edge in the plane; a face along the plane or crossing it along two lines; a horn; a straight corner.
- `splitting::neighborhood`: a wall tangent to the plane inside a corner.
- `vertex_section`: a tangent plane against a wall that bends both ways, a ball and a rod; a corner beside an edge along the plane; a crossing line in band of an edge, which counts as inside.
- `link::forms`: how a wall stands off its tangent plane, against the drawn wall.
- `a_short_side_in_the_plane_says_nothing_of_its_corner`: four poses by volume under both normals, two of them also as the first and the second cut of a chain, a side along the plane's own line, and a box.
- `a_short_side_whose_far_corner_is_on_the_plane_is_no_line_of_it`: the first review's red row, as it was.
- `a_plane_grazing_a_pit_between_its_seams_is_a_knife_edge_at_the_apex`: the refusal is at the apex, by a ruling with no edge.
- `a_split_along_a_reflex_corners_side_ties_at_the_bands_edge`: an L split along a side of its inner corner. A box within the band's zero closes with its members' whole records, and one astride either edge of the band, or in it, does not (slow set, 1.2 s).

Mutants, 13, each alone, each red by a row's name:

| What is broken | Red |
|---|---|
| a horn passes a side | `a_horn_passes_no_side` |
| a crossing line in band of an edge counts as outside | `a_crossing_line_in_band_of_an_edge_counts_as_inside` |
| an apex's extremal ruling in the plane is not handed to rule (a) | the pit's row, by the site of its refusal |
| a corner under half a turn asks its short edge's bearing | six rows, the first review's among them |
| a short edge is always along the line | two of the short side's |
| a cut's line is read at the edges' own reach | `a_cut_between_two_arcs_is_read_at_the_faces_reach` |
| a failed join does not name the short side | the short side's, and the strip's |
| nor the edge that bends back | the two cones, at 1e-6 |
| a wall that crosses its tangent plane passes one side | three rows |
| the sweep the other way, for every reader | nine rows |
| the next edge's own side stays in the list | `m3_pr2_reduce`'s two, and two of `corner_pass` |
| an edge's end is not asked whether it is on the plane's line | the L with a side along the line |
| a curved wall is not asked at an edge held in the plane | the long cylinder and the convex cone |

**Two departures from what the reviews asked.** `left_between` keeps its trim. No split turns on it, but `classify_neighborhood` is public, and `m3_pr2_reduce`'s two rows read that no such entry is there; neither review ran them. And there is no row for a box over which a corner passes half a turn. A corner is read off half a turn only where its vertex moves by ten of the band's zeros, and a body with a vertex that wide does not build.

**One refusal has no row**: the join's, of a plane face that lies along the plane and is crossed all the same (`line_pairs`, `SectionInvariant`). No document that reaches it is known. Rule (a) asked the same question of that face from the same vertex, and gave both edges of such a corner one side, which leaves no crossing of the face. It is no proof to the last digit, since the reach is read again after the null edges are in. The 1,047 splits do not reach it.

## Runs

**Hosted, on this head** (56843371311, main f477e17e86f in it): queued, not one result yet. The fast sets at the default ε: `geom-core` + `geom-brep` + `topo` (52243424054), `sweep`, `editor-core`, `mesh`, `pncad`, `step-export`, `step-import`, `stl`, `verbs` (52243433501), `viewer` + `pncad-py` (52243441915). The slow sets of `topo` and `sweep` (52243450461).

**Here, on this head**: clippy on `geom-brep`, `topo` and `sweep` with all targets, and the gates. The gates' one red is of files that are not in the tree.

**On dc4fc80a769**, this head before main was merged twice more, for conflicts in the tracker and in one line of DESIGN: the short side's rows, `corner_pass`'s and `insert`'s at ε 1e-9, 1e-6 and 1.37e-12; and hosted at 1e-6, 423 rows of `topo` and `sweep` about the split, the star, the sections and the link, no red.

**The generators and the splits above ran on 154db0a3499**, and the third generator and the hinged slabs on 8beb8a83c59. Between the two the split's reading of a corner is the same; what a failed join asks was written again, by the same readings.

At ε 1e-6 and at the least the whole fast sets ran green on earlier heads (89f5c83be4e, 065c7aef3f0, and `geom-core`, `geom-brep`, `topo` at the least on 28a61885dc5), and not on this one.

## Tracker and design pages

- Closes `splitdoor/a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors`.
- Opens `leafrecord/a-conics-crossings-are-ordered-from-its-branch-cut-so-one-on-the-cut-parts-a-box` (P1), and `nearcopy/a-ball-notched-to-three-quarters-loses-a-face-that-is-in-band-of-its-notchs-floor` (P2), `leafrecord/a-chart-placement-reads-one-sign-over-a-box-and-the-other-at-its-members` (P2), and `pointlink/an-edge-whose-crossing-is-joined-to-its-end-is-on-one-side-for-its-vertex-and-another-for-the-join` (P1).
- `splitdoor/a-plane-a-milliradian-off-a-cones-seam-through-its-apex-refuses-consecutive-ons-at-1e-6` has its trace and is P1.
- `boxfinish/three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box` gets a least pose and one cause, and is P1 now: a plane that passes an inner edge into the solid on both sides leaves `GermOrderRead::Side` open, at `f64` too, on main as here. So no split there certifies over a box yet.
- Step 3's row says what is done: the split and `vertex_section` no longer need a corner under half a turn. Of its table of readers of a corner's span at a face that touches itself, none goes with this PR, as all of them are the Boolean's.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
