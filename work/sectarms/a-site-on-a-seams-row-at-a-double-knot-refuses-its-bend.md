---
id: a-site-on-a-seams-row-at-a-double-knot-refuses-its-bend
kind: issue
title: A site on a section along a spline wall's side refuses its bend where the side's row has a knot of full multiplicity
status: open
opened: 2026-12-26
priority: P1
---

A brick's corner refuses where it stands on the seam at the end of one of
the arcs the wall's profile is made of. On a circle of eight arcs that is
every 45 degrees, where a designer is likely to put a corner. Found by the
review of PR 11613.

A section along a side of the wall is carried by the side's own row of the
net. Where that row has an interior knot of multiplicity equal to its degree,
as any circle of parabolas or of rational arcs has, its knots allow a corner,
and the curvature bound over a window that holds the knot is infinite. A site
there refuses `SiteFootBend` with the radius of curvature at zero
(`foot_read_at`, `crates/geom-brep/src/pair_section.rs`), though the row is
smooth across the knot. A marched branch is fitted with simple knots and does
not meet it.

Repro: `a_seams_circle_reads_inside_each_span`
(`crates/geom-brep/src/pair_section/spline_implicit/seam_rows.rs`): a torus
of parabolas against the plane through its axis. The circle along the `u`
seam reads at the middle of each span and refuses at the seven knots between
them, at ε 1e-9, 1e-6 and 1.37e-12.

A solid meets it where a corner of the partner lands on the seam at such a
knot; one that crosses anywhere else on the row reads. A profile made of arcs
has such a knot at each of their ends. On the row's torus, whose circle is
eight arcs, a brick's corner carried round the circle by whole degrees lands
on a knot at 7 of the 360, every 45°, and at the start, which reads. Those
are the angles a drawing uses.

## Done when

The row's knots read where the row is smooth across them: the turn at the
knot read as the wall's own is at a crease line, or the bound taken on either
side of it.
