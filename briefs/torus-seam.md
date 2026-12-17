# Brief: two torus faces across a seam in the seamed fat torus (P2)

Row: work/embedchart/two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam.md. Read it in full. It refs the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64, which may be a sibling.

Branch: embedchart/torus-seam, from origin/main. Measurement goes on embedchart/torus-seam-measure (never merges). Open a PR titled "embedchart: <what it makes true>". Close or re-scope the row in it, with a log line in work/embedchart/log.md.

## Goal
In germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body, the census door refuses 12 solids at a torus/torus pair across a Seam edge: 2v5/5v3 on 3v1 (8 solids), and 8v5/17v3 on 30v3 (4). Both faces are Structural(Edge) in `present`, and the carrier arm is barred because the edge is a seam. Make that pair certify soundly, or show why it can't and re-scope.

## Steps
1. Trace first (the row's "not traced"). Find which edge kind the seam is on the torus chart (a parallel, a meridian, or a wall image), why no presentation reads it there, and why the carrier arm bars seams. Is the bar a soundness guard, or a missing arm? Re-measure the fat bar on current main (it was 253 / 12 at PR 9443). Check whether the sibling row has the same cause.
2. If the fix is a sound reading within ratified design (for example, a seam of one periodic surface read as the same carrier on both sides, so the pair is one face's self-adjacency), implement it, with a unit witness and mutants that go red.
3. If it needs a design choice (anything touching DESIGN.md decisions, or how seams are presented), STOP and report the fork with options. Don't decide it.

## Constraints
- injective.rs is shared ground; clearance.rs is EMBEDWALK's, so measure-only edits there.
- Census: keep the pins honest, and re-pin with a reason if reads move.
- Run: topo lib nextest --profile ci, the fat bar witness, clippy -D warnings (topo, geom-core), fmt, work.py lint, certified_endpoint_census.
- Report to @parent: the trace, the choice, measurements (fat bar before and after, topo lib door ask-by-ask diff, sweep conic witnesses if touched), mutants, and gate ok on your head.
