Shell-sign lane, INTERIM on the exact read: items 1 and 2 over the tour and stl's suite. Tree 520672fe92 plus scratch (uncommitted, unpushed): the read in a scratch module `crates/mesh/src/signprobe.rs`, called from a logging hook in `tessellate`. Default ε. The mesh suite and the rest are running.

THE PROTOTYPE, as built. Per solid, positions narrowed to f32 and welded by coordinate bits. (1) closed: no triangle with two corners at one coordinate, every welded edge used twice, oppositely. (2) crossing: every pair whose boxes overlap (a sweep on x); two triangles cross when an edge of one meets the other anywhere but at a corner or edge they share, touches included; coplanar cases in 2-D. Every orientation sign is `geom_core::exact::triple_product` on exact differences wherever the f64 determinant is under 1e-13 of its operands' norms, so these verdicts are exact, not f64. (3) depth: pieces by shared edges; each piece's volume sign exact (an `Expansion` sum); how many other pieces enclose it by a solid-angle winding number IN PLAIN F64 (no verdict within 0.1 of a half-integer anywhere so far). The same read is also run over the whole mesh at once and over the f64 positions.

ITEM 1: what the read refuses
| instrument | meshes | not closed | a crossing | against depth | of those at rest |
| stl's suite | 500 | 0 | 4 | 0 | 4 |
| the tour | 96 (85 exported) | 0 | 0 | 0 | 0 |
The 4 are one body, the thin-walled rod of MAJOR-1 (rod r 1 less the 16-gon prism at 0.99; my own row put it in the suite; the suite had 494 meshes before it and none of those is refused): δ 1e9, 0.3, 0.1: 76 crossing pairs each; δ 0.03: 156 crossing pairs. The first pair named each time is a triangle of the outer CYLINDER face against one of a cavity PLANE face (a prism wall). At δ 0.01 the same body passes.

ITEM 2: the class Ev is asked about
| instrument | sign check passes, read refuses | read passes, sign check refuses |
| stl's suite | 1 | 0 |
| the tour | 0 | 0 |
The one: the thin-walled rod at δ 0.03, at rest. Sign check Ok (whole +0.0967); the read finds 156 crossing pairs (the cavity's 16-gon through the outer 14-gon, worst 0.0151 as in the ladder I sent). Nothing else in either instrument separates the two checks: 499 of 500 and 96 of 96 get the same verdict from both.
admesh on that cell: not run yet; it reads the whole volume's sign, which is positive, so I expect it to pass it. I will run it and say.

TWO THINGS ALREADY VISIBLE FOR THE LATER ITEMS
- Item 3 (several solids): taken over the WHOLE mesh at once the read refuses 4 meshes that pass per solid, all at rest: `m3_pr6_exports::tangent_edge_assembly_exports` in stl (2 solids, not closed: the solids share an edge, four triangles on it once welded) and three tour exports of a 4-solid body at δ 4e-3 (48 triangles; a crossing between solids, i.e. they touch). Per solid, all four pass. Names and the touching pairs in the full report.
- Item 5 (f64 against f32): no mesh in the tour or stl has two position ids that narrow to one f32 coordinate inside a solid, no triangle goes flat in f32, and the f64 and f32 verdicts agree on all 596. In the mesh suite so far, about 20 at-rest meshes read CROSSING on the f64 positions and OK on the f32 ones (the collapsed-side lofts of `trimmed::collapsed_rows` and one `issue555_subfloor_cap` cell); I have not looked at why yet.

Cost so far, release build, the tour's largest: 79,234 triangles: tessellate 3.9 s, the read 1.2 s (per-solid f32 + whole + per-solid f64, three passes); 61,242: 2.2 s / 0.84 s; 43,640: 0.03 s (a memo-cheap body) / 1.1 s. Box sweep, not all-pairs.

Still to come: the mesh suite (running, ~1,100 of 13.5k meshes in: 13 DEPTH and 2 NOT-CLOSED so far, all the reverted and hand-built bodies the sign check also refuses, none at rest), demos/wild, items 3 to 6 in full, the cusp ladder of item 4.
