---
id: a-hollow-rod-in-a-bore-refuses-at-its-own-inner-bore
kind: issue
title: a hollow rod resting in a bore refuses FaceClearance at its own inner bore
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Found by the third review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`). Probe `p10_caps_with_rings` ("bore+hollowrod", "hollowrod+bore") on `band/line-contact-rereview3-9d2d7d`, `crates/sweep/tests/rr3_probes.rs`.

**What refuses.** A hollow rod (radius ½, bore 0.2, so a wall of 0.3) resting in a unit bore, filleted at r = 0.05, refuses `BlendError::FaceClearance` at its own inner bore face, margin −0.085, in either union order. The same rod solid builds to the closed form in either order (`a_rod_in_a_bore_builds_in_either_operand_order`). The hollow rod's inner bore is 0.3 from the touch line, well clear of a ball of 0.05.

**Why.** Not yet known. What the data shows: the refusing face is a ring of the inner piece at an internal tangency (the hollow rod's bore, inside the rod that rests in the block's bore). Small lumens far from the touch build: the pinned rod with three lumens on a pocketed plate (`several_rings_on_both_caps_all_cross_the_fusion`) and the hollow pipes kissing or on a plate (`hollow_pipes_build_their_contacts`) all build. So it is not every ring on a support's piece. A first suspect was the reach's unscreened across half-space (`crates/sweep/src/blend/reach.rs`, `straight_reach`). But that would read the pipes' bores too, and they build, so the reading at an internal tangency, where the support's normal points into the inner piece's interior, is the place to look.

**What it would take.** Find which bound of the reach reads the bore inside the band at an internal tangency, then bound it to the support's own strip, the region between the touch line and the trimline, as an edge's band is bounded.
