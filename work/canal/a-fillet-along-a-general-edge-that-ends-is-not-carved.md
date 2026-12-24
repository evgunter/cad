---
id: a-fillet-along-a-general-edge-that-ends-is-not-carved
kind: issue
title: A fillet along a general edge that ends at a corner or an end face refuses as not built
status: open
opened: 2026-12-24
---


A fitted band is carved only for a run of edges that closes on itself
(`crates/sweep/src/blend/fitted.rs`). A run that ends, as the rim of a
hole that breaks out through the end of its shaft does, is judged by its
growth and then refuses `SpineUnsupported`. The fit already takes an open
stretch (`geom_brep::StretchEnd`), so what is missing is the band's end:
its cut by the end face, its corner with another band, and its runout.

So are two shapes of a closed run, each refused as not built: one with a
vertex where neither support has a seam, and one where a cut that is no
seam of a support meets it.

## Done when

A rim that an end face cuts fillets, or each end that stays unbuilt has its
own reason.
