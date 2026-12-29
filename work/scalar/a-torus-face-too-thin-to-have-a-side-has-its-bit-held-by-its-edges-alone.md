---
id: a-torus-face-too-thin-to-have-a-side-has-its-bit-held-by-its-edges-alone
kind: issue
title: A torus face too thin to have a side is left out of the count, and only its edges hold its bit
status: open
opened: 2026-12-25
priority: P3
cost: M
---

## Finding

`region_cover_by_area` (`crates/geom-brep/src/props/quad/rotational/region_cover.rs`) leaves out a face
whose area lies within a mean width's band of a whole number of tori. It claims
next to nothing, or all but a sliver of the torus, and its area does not say
which. Beside two faces that read, the first is a sound body's sliver, and the
second an overlap that nothing reports. Refusing the one would refuse the
other. No body of the second kind is known. The sliver's bit is then read by
nothing but its edges (check 4).

Check 6 names every torus face as one whose loops encode no side
(`NoSide::ClosedBothWays`, `crates/topo/src/validate.rs`), so it does not
refuse the sliver either.
