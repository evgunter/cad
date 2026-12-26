---
id: a-revolved-drawn-fillet-refuses-its-tangent-circle-over-any-box
kind: issue
title: A revolved profile whose fillet radius has a tolerance refuses at its tangent circle, so the wide contact read is not reached
status: open
priority: P2
cost: M
opened: 2026-12-24
---

Found by `embedsmooth/wide-touch`, looking for a whole part whose fillet meets a cone over a wide box.

**The part.** A tapered bush: the profile `(0.2, 0)`, along `+x`, a drawn corner fillet (`ProgramStep::Fillet`) of radius `r = 0.1`, up the slant `(-0.75, 1)` to `(0.5, 1.2)`, back to `(0.2, 1.2)`, closed; revolved a full turn about `y`. `r` is a free length. Evaluated at `Sym<Interval>` over ±w, default ε.

| ±w | the revolve |
|---|---|
| 0 | builds |
| 1e-9 | refuses `DescriptionUncertified`, `TangentHull`, `[-1.2e-8, 1.2e-8]` |
| 1e-5 | refuses `SliverJoin` at the fillet's end, `WedgeRead::Wedge`, `[0, 3.8e-9]` |
| 1e-4 | the same, `[0, 3.8e-7]` |

With the slant upright, so that the fillet meets a cylinder, it refuses alike. The same corner drawn on an extruded plate builds up to ±1e-2.

**What it hides.** The edge's contact read (`crates/geom-brep/src/contact.rs`) proves this touch over a box of any width, and no body asks it: the revolve refuses first, the lantern's blend at its surgery, and a filleted box at its finish (`a-filleted-box-does-not-finish-over-a-box-of-width`).

Not diagnosed. The enclosures grow as `w²` past 1e-5, as an identity's remainder does, so the first question is whether the joint and the tangent hull ask one.
