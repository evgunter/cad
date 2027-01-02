---
id: a-loop-whose-vertex-is-nearly-eps-along-keeps-a-short-span-beside-a-knot
kind: issue
title: An imported loop whose vertex stands just within ε along it, beside a knot, keeps a knot span a few 1e-12 m long
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Left by PR 11743 (the fifth round of its review, n13). Not met in any file: it
is read off the rule.

Where a file's edge is a whole loop, the import cuts the loop it built at the
foot of the printed curve's start, or at the nearest knot where that is within
a sixteenth of the run's ε (`opened`, `crates/step-import/src/build.rs`). A cut
beside a knot leaves a knot span between the two, and at ε 1e-9 one of up to
about 3e-12 m made an edge that ends at the vertex unreadable against the loop
(`PairWalkRead::OneStretch`).

The knot is not taken where it stands past ε from the printed vertex and the
foot does not, since the edge's own end would then refuse. So a vertex within
about 3e-12 m of ε from the foot, on the side away from the knot, with the knot
that near the foot, keeps the short span, and the body can refuse at rest.

**What would close it**: the import placing the vertex before it cuts the loop,
or the reading of two edges bounding a knot span whose derivatives are rounding
alone by its length.

**Done when** such a file comes back, or refuses in words that say the vertex
stands at the limit of ε.
