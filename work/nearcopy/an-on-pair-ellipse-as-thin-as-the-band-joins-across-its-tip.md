---
id: an-on-pair-ellipse-as-thin-as-the-band-joins-across-its-tip
kind: issue
title: An OnPair ellipse as thin as the band could join across its tip
status: open
opened: 2026-12-25
priority: P3
---

Two pieces of one stated ellipse join by the statement they share
(`carried_far`, `crates/topo/src/boolean/edge_join.rs`), and nothing asks
whether their parameters at the vertex name one place, since a conic passes a
point once in a turn. `Body::join_vertices_onto` moves a vertex by up to the
band and keeps its edges' parameters, though, so two places that near one
vertex can stand on either side of the tip of an ellipse whose radius of
curvature there, `b²/a`, is under about an eighth of the band. The join would
then carry across the tip, and the edge would lose the spike between the two.

An edge described as an `Intersection` is certified transverse, at a margin
that is that radius at the tip, so none there is so thin: the review of PR
11065 cut three such needles from a cylinder and each refused `NotTransverse`.
An `OnPair` edge is not asked for transversality. Two edges on two records of
one cylinder can be described so, and joined on their carrier. Read, not run:
no input is known that builds such a needle, and every ellipse the kernel
sections is described first as its wall's own cut.

What closes it is a fact that excludes the needle for an `OnPair` ellipse too,
or the question a spline is asked (`EdgeJoinRead::OnePlace`) asked of it.
