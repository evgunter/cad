---
id: a-loft-creases-at-a-smooth-joint-whose-tangent-turns-between-its-sections
kind: issue
title: Where a line runs smoothly into an arc in every section, the loft's two walls crease between the sections, because the sides' speeds are in a different ratio in each
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
refs: [a-lofts-refined-arc-sub-walls-crease-between-their-sections]
---

Found by both designers of LATHE's loft fork, each in a numpy model and not
in the kernel: 6.7° through two sections, 7.8° through three.

An author draws a line that meets an arc smoothly in every section, with
the tangent there pointing a different way from section to section. A
wall interpolates corresponding points, so its derivative around the
section at the joint is the interpolation of the sections' derivatives. On
the line's side those are scaled by the line's speed and on the arc's side
by the arc's, and the ratio of the two differs from section to section. So
the two interpolated directions agree at the sections and part between
them.

It is not the crease inside one arc
(`a-lofts-refined-arc-sub-walls-crease-between-their-sections`): there the
speeds agree at every joint. How fast each side is walked is part of which
point corresponds to which, so this is a question about the match.

**The open question** is whether a match makes the speeds agree at a joint
that is smooth in every section, or the loft keeps the crease and says so.

**First** build one in the kernel, and read the dihedral and the verdict.
