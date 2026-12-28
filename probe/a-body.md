A split no longer cuts a corner by a direction of its own. A corner of half a turn or more is read whole, from its own two edges.

This is the first part of step 3 of the design in PR 11819. It builds on PR 11877, which is merged.

## What was wrong

A face has a corner at a vertex: the directions between two of its edges. The split cut each corner of half a turn or more in two, along a bisector that is no edge of the solid, and asked which side of the plane that bisector is on. The answer stood on the record, so where the cut was put decided whether a pose refused or a box parted from its members.

## What changes

**What a corner passes between its two edges is read off the two** (`corner_pass::sides_passed`). The plane crosses the face's tangent plane in a line. Which of its two rays lie in the corner is the meeting table's question (`link::arc::ends_by`), read off the edges' own sides; how far the corner turns is asked only where they do not say. A side of the plane that neither edge is on is an entry of the vertex's cycle by itself (`Entry::Between`), and holds no direction.

- **An edge that leaves along the plane** is taken by its bend, and the corner beside it by which way the face goes past that edge (`SplitRuleRead::Sweep`).
- **Where both edges leave along the plane**, rule (a)'s reading of the face over its reach says whether the plane crosses the face there or lies along it.
- **At a cone's apex** the corner is a fan of rulings. The rulings where the plane's side is extreme are witnesses of the one answer, and no entry.
- **The join** asks whether a plane face is crossed at all as rule (a) does, over the face, and not over how far apart its crossings stand.

**`vertex_section` reads whole corners too.** A plane tangent to a wall that bends both ways, a ring on its inner side, enters it along two lines. That is `link::forms::parting`, the difference of two walls' second forms: which side the one leaves the other to, or the lines where they cross. The split itself never asks it, since it refuses a sphere's and a torus's corners by type, as before.

**There are two readings of a corner in the tree until the next part.** The pierce and vertex against vertex still take divided corners. `Star::undivided` with `corner_pass` is the design, and `Star::walk`, `Star::refine` and `star::place()` go with the last of their readers. The module docs and step 3's row say so, and DESIGN's *Not yet* now names the Boolean alone.

## What answers now, and what refuses otherwise

- **A slab hinged on the plane along one of its sides** (2 along the side, 100 deep, tilted by half the band per unit) refused `ConsecutiveOnSectors`, and answers: whole below the plane, or a wedge cut off, by the sign of the tilt. All 112 drawn poses of that depth answer with the right volumes under both signs. Of 112 poses 1 deep, 64 refuse, alike under both: there the band is the face's own.
- **A long cylinder grazed about its seam, a cone grazed along a ruling, and the strip 1 deep** still refuse, now at the vertex as a sliver (`SliverSector`), where they had ended in the join's invariant or on consecutive edges. Three rows pinned those outcomes and are re-pinned.

## Measured

Against PR 11877 before its last fixes, 5c43756ba3b. The splits were counted on 065c7aef3f0, before main was merged for the last time; the other two on the code one step before that.

| | Drawn | Differ |
|---|---|---|
| Splits of prisms and turned bodies through their own vertices: the answer, and both volumes | 1,047 | none |
| Booleans of a plate and a post whose sides tie (PR 11794's families): whole records, at `f64` and over a box | 1,200 | none |
| PR 11877's documents, 194 with a face that touches itself, in six operations | 3,782 | none |

The last two are flat, and read nothing that this PR changes but the code that the Boolean shares with it.

Each of the 1,047 splits was also read over boxes that move the plane by 0, 1e-13 and 1e-10, against three members. Before, 167 were open at all three. Of those, 33 now close at all three and 10 at the first two. One that parted from its members closes. 733 close at all three as they did.

**What rule (b) did with a direction of the kernel's.** It sent a cut that lay in the plane between two like sides to that side. That came up in 3 of the 1,047 splits, and all 3 have the same answer without the cut.

**One box goes from open to parting**: a turned body cut by a plane through a vertex, one of the 1,047. It stood open on main at every width, zero among them, at a direction that the kernel drew. It now closes, and its record then differs from its members' in the order of two crossings on a conic, one of which stands on the conic's branch cut. Three other poses part there on main. No box that certified is lost. It has a P2 row with the four poses.

## Rows

- `corner_pass`: a corner of every width from every start, against its own directions walked one by one; a face along the plane; a straight corner; what is left between two edges.
- `splitting::neighborhood`: a wall tangent to the plane inside a corner.
- `vertex_section`: a tangent plane against a wall that bends both ways, a ball and a rod; a corner beside an edge along the plane.
- `link::forms`: how two walls part, against the drawn walls.
- `a_split_along_a_reflex_corners_side_ties_at_the_bands_edge`: an L split along a side of its inner corner. A box within the band's zero closes with its members' whole records, and one astride either edge of the band, or in it, does not (slow set, 1.2 s).

Mutants, each red: a reflex corner read as under half a turn; a straight corner's side not asked; the arcs in the turn's order; the split's sweep, and the section's, the other way; a wall tangent to the plane passes nothing; an apex's extremal rulings not asked; an apex's germ on the other ruling; a wall's two bends read as one.

**One refusal has no row**: the join's, of a plane face that lies along the plane and is crossed all the same (`line_pairs`, `SectionInvariant`). No document that reaches it is known. Rule (a) asked the same question of that face from the same vertex, and gave both edges of such a corner one side, which leaves no crossing of the face. It is no proof to the last digit, since the reach is read again after the null edges are in. The 1,047 splits do not reach it.

## Runs

Hosted, fast sets, on this head, main with PR 11877 in it:
- `geom-core` + `geom-brep` + `topo`, 13,955 tests: no red at the default ε and at the least.
- `sweep`, `editor-core`, `mesh`, `pncad`, `step-export`, `step-import`, `stl`, `verbs`, 8,661 tests: no red at the default.
- `viewer` + `pncad-py`, 1,833 tests: no red at the default.

At 1e-6 the first group ran green on 89f5c83be4e and the second on 065c7aef3f0. At the least ε the second ran on 89f5c83be4e with one red, `large_turned_balls_are_read_at_their_own_radius`, which is red alone on main too and has its row. `viewer` and `pncad-py` ran at the default alone.

Here: the 15 new and edited rows at the default ε on this head, and at 1e-6 and 1.37e-12 before the last merges; clippy on `geom-brep`, `topo` and `sweep`; the gates. The workspace doc pass ran on 065c7aef3f0.

**The slow sets have not run.** `sweep`'s, and `topo`'s split, section, star and cone rows, are queued on 89f5c83be4e.

## Tracker and design pages

- Closes `splitdoor/a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors`.
- Opens `boxfinish/a-conics-crossings-are-ordered-from-its-branch-cut-so-one-on-the-cut-parts-a-box` (P2).
- `boxfinish/three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box` gets a least pose and one cause, and is P1 now: a plane that passes an inner edge into the solid on both sides leaves `GermOrderRead::Side` open, at `f64` too, on main as here. So no split there certifies over a box yet.
- Step 3's row says what is done: the split and `vertex_section` no longer need a corner under half a turn. Of its table of readers of a corner's span at a face that touches itself, none goes with this PR, as all of them are the Boolean's.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
