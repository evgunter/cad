---
id: a-plane-that-touches-a-cone-says-nothing-of-the-side-each-nappe-is-on
kind: issue
title: A plane tangent to a cone has each nappe on one side of it, and the ruling they share is read as a touch that says nothing of sides
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found by `importgate/coaxial-blends`, in giving the closed-form curves that
two walls share one home (`crates/geom-brep/src/shared_curves.rs`).

## What

`geom_brep::shared_curves` lists the ruling that a cone and a plane are
tangent along with the tag `SharedCurveTag::Touching`, which says nothing of sides,
as it does for a cone against a cylinder or another cone
(`crates/geom-brep/src/shared_ruling.rs`, module docs). Of those three pairs
the plane's says more: each nappe lies on one closed side of the plane, the
two nappes on opposite sides, and each nappe meets the plane on the ruling
alone.

So the pair is not `SharedCurveTag::Sided`, whose promise is of the whole walls and
is what the Boolean glues on: the other nappe is on the other side. On one
nappe it holds, as `SharedCurveTag::SidedBeside` does for a cone against a ball or a
ring. A face stays on one nappe.

## What it costs

The Boolean's glue door reads no locus for a plane against a cone off a
shared rim (`geom_brep::tangent_locus` is a plane against a cylinder and two
cylinders). As `verify_distinct` in `crates/topo/src/boolean/mod.rs` reads, a
cone lying on a flat face is then `TangencyFailure::Unsupported`, where a
cylinder lying on one has its line; no body was built to show it. Import is not affected: it builds the edge as a row of both walls'
charts.

## What would close it

A decision whether the promise a glue rests on may be of one nappe, which its
readers then have to confirm the faces stay on, and if so the plane against a
cone given it, with the Boolean's doors reading it.

Done when a plane and a cone tangent along a ruling either glue, or the
module docs say why they do not.
