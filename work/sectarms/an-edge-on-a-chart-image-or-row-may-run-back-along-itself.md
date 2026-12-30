---
id: an-edge-on-a-chart-image-or-row-may-run-back-along-itself
kind: issue
title: An edge described on its pair, its image, a line or a row may run back along itself, and certifies
status: open
opened: 2026-12-24
priority: P0
cost: M
---

Limb 3 reads whether a carrier runs its section's arc once
(`crates/geom-brep/src/ssi/onward.rs`), against the section's own
direction. An edge that is described without a tube has no section to be
read against, and nothing reads how its carrier runs. So its certificate
proves that the carrier lies where it is described, and not that it runs
there once.

**The descriptions** that `EdgeCurve::certify`
(`crates/geom-brep/src/certify.rs`) takes with no tube:

- on a pair (`OnPair`), with a spline wall;
- a stated image in a spline wall's chart, a general one or a line;
- a wall's own row, and a row that two walls share;
- an arc's rim on its spline wall.

**Driven on main at 76b0517c7**, at 1e-6, 1e-9 and 1e-12: a lofted
prism's rim, described on its cap and its wall (`OnPair`), on a carrier
that backs up by 2 ε, 1 mm and 5 cm in hairpins 0.8 ε wide. The door
accepts it, and with its images minted anew `topo::finish` finishes the
body. Its volume is right to within the tolerance.

**Who can lay one:** `Construct::set_edge_curve` and the certify doors. By
reading, not driven: STEP import builds its own carrier
(`crates/step-import/src/adopt.rs`), and a profile's edge cannot fold.

**What is owed:** the carrier read along the description's own tangent,
which each of these has: the image's, the line's or the row's, carried
through the chart; and on a pair the cross product of the two normals,
where they cross. It needs no search of the carrier against itself.

**What a reading must keep**, from what a first one refused or passed:

- a spiral of 8 turns 1 mm apart, and one of 3 turns 4 ε and 30 ε apart,
  come near themselves and run back nowhere: they certify, at about the
  time that they take now;
- an overrun or a fall of up to ε certifies;
- a row whose surface folds (0 to 0.8 and back to 0.3) runs back with its
  own tangent, so a reading along that tangent does not see it
  (`work/sectarms/a-spline-patch-whose-row-folds-is-taken-and-its-edge-certifies.md`).
