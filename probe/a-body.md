A split no longer cuts a corner by a direction of its own. A corner of half a turn or more is read whole, from its own two edges.

This is the first part of step 3 of the design in PR 11819. It builds on PR 11877, which is merged.

**No pose that main builds right is refused or answered otherwise here**, over every family that was drawn at ε 1e-9, 1e-6 and 1.37e-12: both reviews' slabs and bodies, slabs under slanted planes, corners between two edges held in the plane, the hinged slabs, and a third generator of slabs; and, at ε 1e-9, both reviews' splits of drawn bodies and 1,047 splits through a body's own vertices. All counts are against main at a0908562bb8 and on one head (Measured, below).

## What was wrong

A face has a corner at a vertex: the directions between two of its edges. The split cut each corner of half a turn or more in two, along a bisector that is no edge of the solid, and asked which side of the plane that bisector is on. The answer stood on the record, so where the cut was put decided whether a pose refused or a box parted from its members.

## What changes

**What a corner passes between its two edges is read off the two** (`corner_pass::sides_passed`). The plane crosses the face's tangent plane in a line. Which of its two rays lie in the corner is the meeting table's question (`link::arc::ends_by`), read off the edges' own sides; how far the corner turns is asked only where they do not say. A side of the plane that neither edge is on is an entry of the vertex's cycle by itself (`Entry::Between`), and holds no direction.

- **An edge that leaves along the plane** is taken by its bend, and the corner beside it by which way the face goes past that edge (`SplitRuleRead::Sweep`).
- **An edge that the plane holds over its own length** (`EdgeSide::Held`) may say nothing of its corner's farther points: a side 0.1 long is in the plane at any bearing while its face reaches 20 and stands off. What the vertex needs of it is less: both its ends are on the plane, so the section may go along it, and what lies past its far end is that end's own corner's to read.
  - Beside an edge off the plane and under half a turn, the corner passes nothing, and only its turn is asked.
  - At half a turn or more the edge is taken along the plane's line, and nothing is asked of it.
  - Two such edges under half a turn apart are the one place where a side is asked at the face's reach (`Bearing`). It has a draw of its own, below.
- **A curved wall** is its tangent plane to first order alone, so where the plane is not told from that at an edge held in it, the vertex refuses.
- **Where both edges leave along the plane**, rule (a)'s reading of the face over its reach says whether the plane crosses the face there or lies along it.
- **At a cone's apex** the corner is a fan of rulings. The rulings where the plane's side is extreme are witnesses of the one answer, and no entry.
- **The join** asks whether a plane face is crossed at all as rule (a) does, over the face, and not over how far apart its crossings stand.

**`vertex_section` reads whole corners too, where neither edge lies in the plane.** A plane tangent to a wall that bends both ways, a ring on its inner side, enters it along two lines. That is `link::forms::off_plane`: how a wall stands off its own tangent plane, which is all that it reads. How two bent walls part comes with the pierce, which needs it. The split never asks it, since it refuses a sphere's and a torus's corners by type, as before. A corner with an edge in the plane is still taken to hold the section along that edge alone, as on main. A Boolean loses by that: a notched ball against a face in band of the notch's floor, a new P2 row.

**A cut's line is read at the face's reach** (`star::germ_line`), where rule (a) read the face clear, and not at the edges' own.

**A join that fails beside a side like that names its vertex.** Which of a short side's two ends the plane goes by is in the band, so a crossing can stay without a partner. That was `UnpairedCrossings` or `DegenerateSection`, which read as the kernel's fault. Asked only once the join has failed, the split looks for such a side, or for an edge that bends back to the plane within the band, and refuses as `SliverSector`.

**There are two readings of a corner in the tree until the next part.** The pierce and vertex against vertex still take divided corners. `Star::undivided` with `corner_pass` is the design, and `Star::walk`, `Star::refine` and `star::place()` go with the last of their readers. The module docs and step 3's row say so, and DESIGN's *Not yet* now names the Boolean alone. The rule for an edge that the plane holds is a section of `link/README.md`, and is written into POINTLINK's plan for the pierce.

## What answers now, and what refuses otherwise

Main's PR 12122 answers a body that is nowhere past the plane before any vertex is read, so what follows is of bodies on both sides of it.

- **A slab hinged on the plane along one of its sides** (2 along the side, 100 deep, tilted into the plane by half the band per unit) refused `ConsecutiveOnSectors`, and answers: a wedge cut off. Of 112 slabs 100 deep, main builds 88 and this head 108, every volume right; of 112 that are 1 deep, 76 and 80.
- **Slabs with a short side beside long ones, and thin or low bodies cut beside an edge**: the two reviews' generators, below. Most of what is gained is a corner that main refused on consecutive edges.
- **A long cylinder grazed about its seam**, with a collar past the plane, ended in the join's invariant, and refuses at the vertex as a sliver (`SliverSector`).
- **A cone of 30° or 45° with a flange past the plane**, split through its apex and seam a milliradian off tangency at ε 1e-6, refuses `ConsecutiveOnSectors` on main (read on the first of its poses) and `SliverSector` at the seam's foot here. The base circle rises off the plane at the foot and bends back within the band; the vertex takes the rise for its side, and the crossings take none. The cure has a P1 row in `pointlink`.

## Measured

**One head, and main.** Every count here ran on 3c25accadfc against main at a0908562bb8, which is merged into it, at ε 1e-9, 1e-6 and 1.37e-12 where not said otherwise.

| Family | ε | Poses | Right on main | Right here | Lost | Wrong here |
|---|---|---|---|---|---|---|
| Slabs under planes that slant along a side, missing its end by 0 to 1 of the band's zero | 1e-9 | 13,440 | 9,279 | 9,279 | 0 | 0 |
| the same | 1e-6 | 13,440 | 9,334 | 9,334 | 0 | 0 |
| the same | 1.37e-12 | 13,440 | 9,279 | 9,279 | 0 | 0 |
| Report A's slabs, 5,388 seeds | each of the three | 32,274 | 15,253 | 26,901 | 0 | 0 |
| Report B's bricks, wedges, notches and L's | 1e-9 | 214,272 | 160,193 | 161,509 | 0 | 0 |
| the same | 1e-6 | 199,392 | 150,113 | 151,059 | 0 | 0 |
| the same | 1.37e-12 | 214,272 | 162,077 | 163,453 | 0 | 0 |
| Two held edges under half a turn apart | 1e-9 | 27,560 | 16,893 | 21,575 | 0 | 0 |
| the same | 1e-6 | 23,965 | 14,280 | 18,454 | 0 | 0 |
| the same | 1.37e-12 | 29,650 | 18,317 | 23,415 | 0 | 0 |
| Hinged slabs, 100 deep | 1e-9 | 112 | 88 | 108 | 0 | 0 |
| the same, 1 deep | 1e-9 | 112 | 76 | 80 | 0 | 0 |
| The third generator of slabs | 1e-9 | 7,486 | 6,275 | 6,868 | 0 | 0 |

**How a build is judged right.** Report A's family gains 11,648 builds at each ε, 9,254 of them from `ConsecutiveOnSectors` and 2,394 from `SliverSector`. None is judged by "it validates" alone. Each has its cut-off volume compared with the integral of the plane's height over the polygon, computed apart from the kernel, and each validates as well. What that comparison is worth depends on how much is cut off, against the volume that the band itself may hide (3ε times the slab's area, "the slack"):

- 3,405 cut off more than ten slacks (3,408 at the least ε), and agree with the integral to a part in a thousand;
- 5,758 cut off one to ten slacks (5,761), and agree within the slack;
- 2,485 cut off less than one slack (2,479). There the volume says only that the cut-off part is no more than a sliver, and not that it is the right one.

Report B's are judged by less: the two volumes add up to the whole, and where main answers too they are main's. Its 1,316, 946 and 1,376 new builds have the sum alone. The slanted family and the third generator are judged by volume against a count of their own.

**Two held edges under half a turn apart** are the one place left where a side is asked at the face's reach, so they have a draw of their own: the bearing of the corner swept from 0.001 to half a turn, each edge's far end up to 0.96 of the band's zero off the plane, under level planes and slanted ones. None that main builds right is lost (the table). Judged by the same integral, or by the sum of the two volumes where the floor or the slant leaves no closed form (3,314, 1,791 and 4,312 of the builds). Two of the gained builds at ε 1e-6, of slabs whose corner is 0.001 and 0.0017 wide, have the right volume and a check at rest that stays undecided (`CensusEscalated`). Main refuses both.

**Both reports' splits of drawn bodies** at ε 1e-9, some of them again through the cut's own vertices: 6,907 of report A's (prisms, turned bodies, lofts, Booleans, touching boxes) and 9,130 of report B's (prisms and turned bodies). Every line is alike on main and here: the outcome, both volumes, and in the first the names.

**1,047 splits of prisms and turned bodies through their own vertices**, each also over boxes that move the plane by 0, 1e-13 and 1e-10, against three members: no answer and no volume of a split differs. No box that closes on main is lost. Of the 134 that are open on main at all three widths, 16 close at all three and 13 at the first two, and one parts, as follows.

**One box goes from open to parting**: a turned body cut by a plane through a vertex. It stands open on main at every width, zero among them, at a direction that the kernel draws. Here it closes with a record that differs from its members' in the order of two crossings on a conic, one of which stands on the conic's branch cut. The row is `leafrecord/a-conics-crossings-are-ordered-from-its-branch-cut-so-one-on-the-cut-parts-a-box`, P1.

**The slabs of report A as Booleans** against a half-space block, each again with a pocket that makes its top touch itself at the corner, and **the notched ball** against 8 heights of face: 1,596 and 64 lines at ε 1e-9, alike on main and here.

**BORDERS' `cut_apart` and `one_cycle`** (PR 12180) run in the Boolean's output stage. No split passes there, and neither takes a pose from these families.



## Rows

- `corner_pass`: a corner of every width from every start, against its own directions walked one by one, its expected list written by hand; a short edge in the plane; a face along the plane or crossing it along two lines; a horn; a straight corner.
- `splitting::neighborhood`: a wall tangent to the plane inside a corner.
- `vertex_section`: a tangent plane against a wall that bends both ways, a ball and a rod; a corner beside an edge along the plane; a crossing line in band of an edge, which counts as inside.
- `link::forms`: how a wall stands off its tangent plane, against the drawn wall.
- `a_short_side_in_the_plane_says_nothing_of_its_corner`: five poses by volume under both normals, two of them also as the first and the second cut of a chain, a side along the plane's own line, and a box.
- `a_side_that_a_slanted_plane_all_but_holds_builds_as_one_that_it_holds`, in the same file: a slanted plane that misses a side's end by 0.3 to 0.95 of the band's zero. Red on 9077329c3e5, whose rule asked a distance there.
- `a_flanged_cone_grazed_within_the_band_refuses_at_the_seams_foot`, and the collared cylinder's row re-pinned.
- `a_short_side_whose_far_corner_is_on_the_plane_is_no_line_of_it`: the first review's red row, as it was.
- `a_plane_grazing_a_pit_between_its_seams_is_a_knife_edge_at_the_apex`: the refusal is at the apex, by a ruling with no edge.
- `a_split_along_a_reflex_corners_side_ties_at_the_bands_edge`: an L split along a side of its inner corner. A box within the band's zero closes with its members' whole records, and one astride either edge of the band, or in it, does not (slow set, 1.2 s).

Mutants, 13, each alone, each red by a row's name, on 3c25accadfc:

| What is broken | Red |
|---|---|
| a horn passes a side | `a_horn_passes_no_side` |
| a crossing line in band of an edge counts as outside | `a_crossing_line_in_band_of_an_edge_counts_as_inside` |
| an apex's extremal ruling in the plane is not handed to rule (a) | the pit's row, by the site of its refusal |
| a corner under half a turn beside a held edge is not let off by its turn | three rows, the first review's among them |
| two held edges under half a turn apart are taken along the line | the short side's, and two more |
| every held edge is asked its bearing | the slanted plane's row, and three of the short side's |
| a cut's line is read at the edges' own reach | `a_cut_between_two_arcs_is_read_at_the_faces_reach` |
| a failed join does not name the short side | the short side's |
| nor the edge that bends back | the flanged cone, at ε 1e-6 |
| a wall that crosses its tangent plane passes one side | three rows |
| the sweep the other way, for every reader | four rows |
| the next edge's own side stays in the list | `m3_pr2_reduce`'s two, and two of `corner_pass` |
| a curved wall is not asked at an edge held in the plane | the collared cylinder |

**Two departures from what the reviews asked.** `left_between` keeps its trim. No split turns on it, but `classify_neighborhood` is public, and `m3_pr2_reduce`'s two rows read that no such entry is there; neither review ran them. And there is no row for a box over which a corner passes half a turn. A corner is read off half a turn only where its vertex moves by ten of the band's zeros, and a body with a vertex that wide does not build.

**One refusal has no row**: the join's, of a plane face that lies along the plane and is crossed all the same (`line_pairs`, `SectionInvariant`). No document that reaches it is known. Rule (a) asked the same question of that face from the same vertex, and gave both edges of such a corner one side, which leaves no crossing of the face. It is no proof to the last digit, since the reach is read again after the null edges are in. The 1,047 splits do not reach it.

## Runs

**The head is 6d03ca24288**: 3c25accadfc, which every count and mutant above ran on, with main at 4687c92b08d merged without conflict. Of what main brought, a split reads `bound_side` and `geom_brep::conic_bend` alone, and their change is to a reading over a slack, which a split's has none of (`Reading::plain`).

On 6d03ca24288, in my own box: the 87 gates, none red. Still running there: clippy over every target of `geom-brep`, `topo` and `sweep`, `topo`'s fast set at the three ε, and `sweep`'s rows named here at the three ε.

On 3c25accadfc, hosted, all green:

| | ε 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| `geom-core`, `geom-brep`, `topo`, fast | 53336051079 | not run hosted | 53336161211 |
| `sweep`, `editor-core`, `mesh`, `pncad`, `step-export`, `step-import`, `stl`, `verbs`, fast | 53336073920 | 53336139795 | 53336182415 |
| `viewer`, `pncad-py`, fast | 53336204415 | | |

**Still out: the slow set of `topo` and `sweep`** at ε 1e-9 (53336096170, running). Three of its tests are red on main: `every_withdrawn_tolerance_stays_withdrawn`, `production_reads_an_edges_curve_only_through_the_view` (on `read_loop`), and `the_square_wall_arm_agrees_…` (its sweep's cap).

## Tracker and design pages

- Closes `splitdoor/a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors`.
- Opens `leafrecord/a-conics-crossings-are-ordered-from-its-branch-cut-so-one-on-the-cut-parts-a-box` (P1), and `nearcopy/a-ball-notched-to-three-quarters-loses-a-face-that-is-in-band-of-its-notchs-floor` (P2), `leafrecord/a-chart-placement-reads-one-sign-over-a-box-and-the-other-at-its-members` (P2), and `pointlink/an-edge-whose-crossing-is-joined-to-its-end-is-on-one-side-for-its-vertex-and-another-for-the-join` (P1).
- `link/README.md` has two new sections, an edge that a plane holds and a face beside its tangent plane. POINTLINK's plan takes the first in place of the sentence that asked for a distance.
- The audit page has F110, the one search that `off_plane` drops.
- Step 3's row says what is done: the split and `vertex_section` no longer need a corner under half a turn. Of its table of readers of a corner's span at a face that touches itself, none goes with this PR, as all of them are the Boolean's.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
