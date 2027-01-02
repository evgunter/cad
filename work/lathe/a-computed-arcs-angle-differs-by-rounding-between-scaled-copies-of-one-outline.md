---
id: a-computed-arcs-angle-differs-by-rounding-between-scaled-copies-of-one-outline
kind: issue
title: An arc's angle, computed per section, differs in the last digit between scaled copies of one outline, so a tapered loft's walls take a higher degree than they need
status: open
priority: P2
cost: M
opened: 2026-12-24
---

Found by the designers of PR 10406. An arc's rational weight is the cosine of
half its sub-arc's sweep, and the sweep is computed in each section from that
section's coordinates. Scaled copies of one outline are meant to share it, and
often differ in the last bits. In a model outside the kernel (4000 random
arcs, `f64`), arcs drawn through a point shared one weight in 12 % of
three-station tapers and 0.3 % of 17-station ones; arcs tangent to the last leg
in 32 % and 5 %; stated bulges and full circles always.
`demos/tour/src/skinned.rs` lofts one outline at scales 1, 1.6, 1, and its two
weights come out one bit apart.

Each differing angle adds two to the exact wall's degree, so such a loft is
slower for a reason that nobody drew, and with many sections it passes the
limit and is built as a fit. Up to the limit that is never wrong: taking equal
angles for different ones is always right.

**Past the limit it was wrong until 2026-12-25.** There is no general fit yet,
so a loft past the limit gets another surface. Found by the review of PR 10996:
sections of 60°, 170°, 110° and 60° build the exact wall, and with one more bit
on the last bulge they built the other one, with a volume of 14.7034 for
14.6800 and nothing said. Now such sections share one weight, with a certified
error (`crates/sweep/README.md`, "What a loft's wall is"), so what is left here
is the cost.

**Owed**: count how often it happens in the kernel, on the tour's lofts and a
fuzz of tapers, and find a way of computing the sweep that gives scaled
copies one value. Writing a section over its neighbour's weight is an
approximation, however small, and would need its own certificate.
