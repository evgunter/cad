---
id: tier-3-reads-no-crease-in-an-approx-faces-fit-net
kind: issue
title: tier 3's crease check reads no crease in an Approx face's fit net
status: open
opened: 2026-12-09
priority: P4
cost: E
refs: [tier-3-refuses-a-carrier-with-an-interior-c0-knot]
---

Check 1's crease reading (`crates/topo/src/validate.rs`, `surface_crease_errors`, PR 8861) reads a `Surface::Nurbs` face chart's knots and a `Curve3::Nurbs` edge carrier's. It does not read a `Surface::Approx` face's fit net (`geom::ApproxSurface`'s `fit`, `crates/geom/src/surfaces/approx.rs`), which is that face's chart. DESIGN `[topology]` says every face chart is C¹ by its knot structure strictly inside its cell.

The fit is minted by the offset-fit door and re-certified at check 1 against its description. A base that is itself a face chart is read by the crease check. Whether a fit can carry a multiple knot of its own is not established either way. Decide whether the fit's knots are read too (one more `surface_crease_errors` call on the fit), or say why a fit cannot hold one.
