---
id: an-offset-fit-keeps-every-knot-it-refined-to
kind: issue
title: An offset fit keeps every knot that its refinement added
status: open
opened: 2026-12-23
priority: P4
cost: H
---

## What

Disclosed at `crates/geom-brep/README.md:889`. The fit refines until
every cell certifies and removes nothing afterwards: `offset_fit.rs`'s
module doc (`crates/geom-brep/src/offset_fit.rs:59`) says that the
compression half of the algorithm is not built. What the extra knots
cost whoever reads the fit has not been measured.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

Knots that the certificate does not need are removed and the fit
certified again, or a measurement shows that they cost nothing.
