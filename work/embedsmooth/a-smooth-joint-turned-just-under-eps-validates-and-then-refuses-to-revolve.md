---
id: a-smooth-joint-turned-just-under-eps-validates-and-then-refuses-to-revolve
kind: issue
title: A smooth joint turned by just under ε validates and then refuses to revolve, for the reads its contact cover runs out of
status: open
opened: 2026-12-26
priority: P2
cost: M
---


A smooth joint between two arcs, drawn turned by between about 0.97 ε and ε,
is tangent to the profile (within ε, `Gate::PathJunctionTurn`) and refuses
when revolved (`ContactRead::Touch`). No ellipse is needed.

**Demonstrated**: two arcs of radius 1 that bend apart, revolved about an
axis 3 from the first one's centre, refuse at a turn of 0.985, 0.99 and 0.999 ε, reading 1.032865,
1.032865 and 1.032864 times the turn. At 0.975 ε they build.

**Why.** The cover (`crates/geom-brep/src/contact.rs`) bounds the sine's
numerator and the two normals' lengths apart over each piece. Along a circle,
for two tori, the numerator goes as `(1 + s²)⁷`, `s` the tangent of half the
angle from the first piece's middle, though the sine itself is constant. The
eight first pieces (`CONIC_PIECES`) are each halved until the next round would
pass 513 reads (`READS`), which is after five rounds where every piece stays
undecided. The outermost piece then leaves a factor of
`((1 + τ²)/(1 + (15τ/16)²))⁷ = 1.0328651`, `τ = tan(π/16)`, which is what is
read. So the 3 % is the budget's, and not the edge's: a larger bound turns the
refusal into an answer, which `docs/DESIGN.md` `[failure]` rules out ("A cap
decides whether there is an answer, never which"). The same cap is in
`a-body-stands-whose-edge-check-4-ran-out-of-work-on`.

**A way to look at.** The powers of `1 + s²` in the numerator and in the norms
are one factor of the sine, and cancel in it. Divided out before the two are
bounded apart, nothing varies along a circle, and the first cut decides.

The profile keeps a sixteenth back for this where it stores a nearly round
ellipse leg as a circle's arc (`turn_in_metres`,
`crates/profile/src/round_leg.rs`), and says there what the figure is from.
Whoever changes the cover changes that text.
