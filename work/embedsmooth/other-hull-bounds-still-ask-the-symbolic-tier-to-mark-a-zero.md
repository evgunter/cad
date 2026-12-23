---
id: other-hull-bounds-still-ask-the-symbolic-tier-to-mark-a-zero
kind: issue
title: Other hull bounds still ask the symbolic tier about a Zero their numbers already read
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Filed by PR 10178, from its sweep for siblings.

A margin that bounds a form over a stretch is a maximum over many coefficients, and its expression can cost the symbolic tier minutes. Where the numbers already read it Zero, the tier is asked only to mark the Zero proven. The contact reader's bounds no longer ask (`Margin::hull_bound`). Two things remain.

**The other hull bounds are decided as values.** `ssi_hull_sup` is one (`crates/geom-brep/src/edge_nurbs.rs`, `crates/geom-brep/src/ssi/certify.rs`). They were left because some of their readers use the mark: `Recorded::of` (`crates/geom-brep/src/recorded.rs`) counts a proven residual as nothing, and `edge_nurbs.rs`'s tests hold a proven `ssi_hull_sup`. Each has to be read before it moves. None was measured as dear.

**A touch over a wide box still asks the tier piece by piece**, because there the numbers straddle the band and only the tier can prove the touch. That is needed for the verdict. No row was measured where it is dear.

Closes when a dear one is measured and repaired, or when each hull bound is read and its site says why it asks.
