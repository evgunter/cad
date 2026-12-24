---
id: a-crossings-cube-ends-an-arc-at-a-zero-it-does-not-measure-against-the-listed-node
kind: issue
title: "`ssi::crossing_cube` ends a crossing's arcs at a zero found anywhere in the march's cube, and does not measure it against the listed node"
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by the reviewer of PR 10120, 2026-12-23.

`crossing_cube` (`crates/geom-brep/src/ssi.rs`) ends the arcs of a
tangential crossing at the zero that it finds in the march's cube round
the listed node, of half width 16·√(tol·extent), about 5e-4 m at ε 1e-9.
The vertex stands at the listed point (`crates/topo/src/boolean/node.rs`,
`listed_node` and `node_at`). Nothing here compares the two with ε.

**No body can hold the difference.** The edge door pins each vertex to
its carrier's end within ε (`crates/geom-brep/src/certify.rs`,
`run_checks`, `carrier_endpoint_start` and `carrier_endpoint_end`): run,
0.9 ε certifies, 1.1 ε escalates and 1,000 ε refuses as a residual. No
door takes a listed node from a caller. In eight carried sections of a
45° cone and a rod, at ε 1e-9, the farthest arc end stood 6.1e-7 ε from
its listed point.

So this is a node identified by a named length, against the rule that an
end is at a node only where a distance was measured and is within ε. It
is guarded twice downstream.

## Done when

The cube's zero is held to ε from the listed node, or refuses there. The
rows follow: `a_crossings_cube_is_about_its_zero` lists its node 1,000 ε
off, and `crossings_carried` (`cone_pair_section.rs`) allows 1e-6 m
between an end and its listed point where ε would do.
