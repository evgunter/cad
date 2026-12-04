# A measurement for the question now with Ev (PR 8244): what the exact read refuses

Confirm receipt in one line, then carry on. This is a MEASUREMENT, not the rebuild: nothing is committed to `tesslane/shell-sign-at-export`, nothing pushed; scratch code in your container, removed or kept aside when done. The rebuild of PR 8233 waits for Ev's answer. Do not read PR 8244's or any PR's comment thread.

## The read being weighed (three designers agreed on it; Ev has not ruled)

For each SOLID's part of a mesh (a patch's solid is its face's `shell.solid`), on the coordinates narrowed to f32 as an STL file holds them, corners matched BY COORDINATE (not by position id):

1. **closed**: every edge has exactly two triangles, wound oppositely;
2. **no crossing**: no two of the solid's triangles meet except at an edge or corner they share (a touch at a point or along a segment that is not a shared corner or edge counts as meeting);
3. **wound by depth**: each piece (triangles joined through shared edges) is wound outward when an even number of the solid's other pieces enclose it, inward when odd.

It is to be decided exactly in the build. For this prototype use `geom_core::exact`'s predicates where that is quick; where you use plain f64 on the f32 values instead, say so and say how many verdicts sat within rounding of a tie.

## What to count

Use the instrument you had for the sign check's counts (13,521 meshes over `mesh`'s suite, 494 over `stl`'s, the tour's 96 exports), and `demos/wild`'s exports.

1. **How many meshes the read refuses, by cause** (not closed / a crossing / wound against depth), and of those how many are of a body at rest. For every refused body at rest: the body, δ, the two faces, the cause.
2. **The class Ev is asked about: meshes the sign check passes (and admesh would) that this read refuses**, and the other way round. A count, and each at-rest instance named.
3. **Bodies of several solids**: how many in the suites and the tour; of those, how many have solids whose meshes touch or overlap; and what the read says of each taken per solid, against the same read taken over the whole mesh at once.
4. **Faces tangent along a shared edge inside one solid** (a cusp: the material thins to nothing at the edge). Find such bodies in the suites, or build two (say a ball resting in a cone it is tangent to along a circle after a union, and two cylinders tangent along a ruling, unioned), and run each down a δ ladder (1e9, 0.3, 0.1, 0.03, 0.01, 3e-3, 1e-3, 3e-4): does the mesh cross at every δ, at none, or from some δ on? This one decides what a refusal may say about δ.
5. **f64 against f32**: verdicts that differ between the f64 positions and the narrowed ones; and how many meshes hold two distinct position ids that narrow to one f32 coordinate inside one solid.
6. **Cost**: the read's time against `tessellate`'s on the five largest meshes you meet (a naive all-pairs prototype is fine if you say so; give triangles and seconds).

## Report

Send an interim the moment items 1 and 2 are counted over the tour and `stl`'s suite (those are what Ev's ruling waits on), then the rest. One table per item, the instrument's source in the message or a path, what ran on which tree (head `520672fe92`). At most 80 lines.

## Added 21:14Z: item 7, to count beside item 1

7. **Bodies whose mesh has an edge of more than two triangles.** `sweep`'s `united_at_the_run` rows (`a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip`, `...short_arcs_at_a_turned_tip_at_the_finest_band`) hold a body called SOUND in one shell whose mesh has four triangles at an edge along a run; `check_mesh` reads `NonManifoldEdge` and the rows accept it. Part 1 as written refuses these at every δ. Count them apart from every other "not closed": how many such meshes over the suites and the tour, of which bodies, whether each body is at rest, and what in the body the four-triangle edges are (one edge four faces share; two edges at the same points; a recorded contact). For each, say also what parts 2 and 3 read if part 1 is taken as "every edge has an even count and zero balance".
