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

**Why.** Likely the unscreened across half-space the PR body discloses (`crates/sweep/src/blend/reach.rs`, `straight_reach`). A contact's support runs up to the touch line, so its replaced region takes the half-space across the line unscreened. For the rod side, that half-space reaches into the rod's own interior, where its inner bore lies, and the bore's cells read inside the replaced region.

**What it would take.** Bound the across half-space to the support's own strip, the region between the touch line and the trimline, as an edge's band is bounded, or screen the support's other faces against it.
