---
id: charted-turned-panics-on-a-plane-or-spline-through-a-pub-door
kind: issue
title: Charted::turned panics with unreachable! on a plane or spline handed in through a pub door
status: open
priority: P3
cost: E
opened: 2026-11-23
---


Found by designer B on PR 7645's fork, by reading `crates/geom-brep/src/curve_pair/on_surface.rs` (`Charted::turned`). It is an input-reachable panic of the same family as the raw-surface doors. Refuse typed, or exclude the kinds by type at the door.

Signed: (GERM orchestrator)

Re-banded P2 → P3 (2026-12-24): it is a crate-door usability gap and no error propagation. No production code calls `Charted::turned`, only a test in `on_surface.rs`, so deleting it or making it test-only closes this.
