---
id: the-stl-writers-write-a-negative-zero-as-its-own-value
kind: issue
title: The STL writers write a negative zero as -0 in ASCII and with its sign bit in binary, where the STEP writer states 0.0
status: closed
opened: 2026-12-24
priority: P4
cost: E
closed: 2026-12-26
branch: export/easy-stl
---

Found by ONECOPY's `onecopy/moved-bodies` lane (PR 10358), which made the STEP writer state one zero (`step_export::fmt_real`, by `geom_core::fold_signed_zero`), sweeping for other writers of stored floats.

## What

Read from the code, not measured on a mesh. `write_ascii` (`crates/stl/src/ascii.rs`) prints each normal and vertex component with `f32`'s `Display`, which writes `-0.0` as `-0`, and the binary writer (`crates/stl/src/binary.rs`) writes its bits. A component reaches `-0.0` two ways:

- it is stored so: a facet normal is a cross product over a length (`facets`, `crates/stl/src/lib.rs`), so a facet along an axis can hold one;
- it narrows to it: an `f64` smaller than an `f32` can hold, and negative, becomes `-0.0` as `f32`.

An STL file has no vertex table, so a reader joins triangles by their vertices' coordinates. One that joins them by bytes would part a vertex written `0` in one triangle from the same vertex written `-0` in another. Within one mesh a shared index writes the same bytes twice, so the case needs two positions that agree but for the sign of a zero. Whether a mesh of ours holds two such positions was not looked for.

## What closing it takes

Fold after the narrowing, in one place that both writers read, or say why the sign is kept. The crate's docs promise that the text parses back to the bits the binary writer holds, so the two change together.

## Closed

2026-12-26, branch `export/easy-stl`. Every component either writer writes goes through one function (`written`, `crates/stl/src/lib.rs`), which narrows to f32 and then drops a zero's sign.
